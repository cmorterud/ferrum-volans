//! Ways to get bytes to the other copy, and ways to make them worse for trying the game out.

use std::collections::VecDeque;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Something that takes a few bytes to somebody, or doesn't. `now` is the time since the program began.
pub trait Line {
    fn send(&mut self, now: Duration, to: SocketAddr, bytes: &[u8]);
    /// The next that has come in, if there is one: who sent it, and what it is. It never waits.
    fn receive(&mut self, now: Duration) -> Option<(SocketAddr, Vec<u8>)>;
    /// What this computer or the other one has said lately about why nothing gets through, if either did. Most often nobody says
    /// anything.
    fn trouble(&self, _now: Duration) -> Option<Trouble> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The other computer is there, and no game waits on it.
    NobodyWaits,
    /// This computer has no way there, or doesn't let the game take it.
    NoWay,
}

/// For how long that counts. It is said again after every knock.
const LATELY: Duration = Duration::from_secs(2);

impl<L: Line + ?Sized> Line for Box<L> {
    fn send(&mut self, now: Duration, to: SocketAddr, bytes: &[u8]) {
        (**self).send(now, to, bytes);
    }

    fn receive(&mut self, now: Duration) -> Option<(SocketAddr, Vec<u8>)> {
        (**self).receive(now)
    }

    fn trouble(&self, now: Duration) -> Option<Trouble> {
        (**self).trouble(now)
    }
}

/// The real thing.
pub struct Udp {
    socket: UdpSocket,
    /// Of a guest: the only one that it talks to. Systems only pass on that nobody waits there to a socket that is bound to one.
    host: Option<SocketAddr>,
    trouble: Option<(Duration, Trouble)>,
}

impl Udp {
    /// For a host, who has to be found at this port.
    pub fn at(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket, host: None, trouble: None })
    }

    /// For a guest of this host, at any port that is free.
    pub fn towards(host: SocketAddr) -> io::Result<Self> {
        let line = Self::at(0)?;
        // Without a network there is no way there yet. Each knock tries again.
        let there = line.socket.connect(host).is_ok();
        Ok(Self { host: there.then_some(host), ..line })
    }

    fn fails(&mut self, now: Duration, why: &io::Error) {
        use io::ErrorKind::*;
        let trouble = match why.kind() {
            // The second is what Windows calls it.
            ConnectionRefused | ConnectionReset => Trouble::NobodyWaits,
            // A Mac says the first of these where its owner hasn't allowed the game onto the local network.
            HostUnreachable | NetworkUnreachable | NetworkDown | PermissionDenied | AddrNotAvailable => Trouble::NoWay,
            _ => return,
        };
        self.trouble = Some((now, trouble));
    }

    pub fn port(&self) -> io::Result<u16> {
        self.socket.local_addr().map(|at| at.port())
    }
}

impl Line for Udp {
    fn send(&mut self, now: Duration, to: SocketAddr, bytes: &[u8]) {
        // A Mac takes no address for a socket that has one already.
        let sent = if self.host == Some(to) { self.socket.send(bytes) } else { self.socket.send_to(bytes, to) };
        // What can't be sent now is lost like anything else on the way, and is said again.
        if let Err(why) = sent {
            self.fails(now, &why);
        }
    }

    fn receive(&mut self, now: Duration) -> Option<(SocketAddr, Vec<u8>)> {
        // One byte more than anything of ours, so that what is too long isn't taken for one that isn't.
        let mut bytes = [0; crate::wire::LONGEST + 1];
        // Windows says here that somebody couldn't be reached. That is no reason to stop listening, nor to go on for ever.
        for _ in 0..8 {
            match self.socket.recv_from(&mut bytes) {
                Ok((length, from)) => {
                    self.trouble = None;
                    return Some((from, bytes[..length].to_vec()));
                }
                Err(why) if why.kind() == io::ErrorKind::WouldBlock => return None,
                Err(why) => self.fails(now, &why),
            }
        }
        None
    }

    fn trouble(&self, now: Duration) -> Option<Trouble> {
        self.trouble.filter(|(at, _)| now.saturating_sub(*at) < LATELY).map(|(_, trouble)| trouble)
    }
}

/// Where somebody typed that the host is: a name or four numbers, with a port behind a colon or without. It may ask the
/// network for a name, which takes a moment.
pub fn address(typed: &str) -> Result<SocketAddr, String> {
    let typed = typed.trim();
    // Windows takes nothing for this computer.
    if typed.is_empty() || typed.starts_with(':') {
        return Err("there is no address in that".into());
    }
    let whole = if typed.contains(':') { typed.to_owned() } else { format!("{typed}:{}", crate::wire::PORT) };
    let found = whole.to_socket_addrs().map_err(|why| format!("{typed}: {why}"))?;
    found.into_iter().find(SocketAddr::is_ipv4).ok_or_else(|| format!("{typed} has no address with four numbers"))
}

/// How bad a line is, each way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bad {
    pub delay: Duration,
    /// Up to this much more, anew for everything. So things overtake each other.
    pub jitter: Duration,
    /// Of a hundred, how many never arrive.
    pub loss: u32,
}

/// A line that is worse than it was, both ways.
pub struct Worse<L> {
    line: L,
    bad: Bad,
    dice: u64,
    out: Vec<(Duration, SocketAddr, Vec<u8>)>,
    into: Vec<(Duration, SocketAddr, Vec<u8>)>,
}

impl<L: Line> Worse<L> {
    pub fn new(line: L, bad: Bad, seed: u64) -> Self {
        Self { line, bad, dice: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, out: Vec::new(), into: Vec::new() }
    }

    fn roll(&mut self) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        self.dice >> 11
    }

    /// When something that sets off now is there, if ever.
    fn arrives(&mut self, now: Duration) -> Option<Duration> {
        if self.roll() % 100 < u64::from(self.bad.loss) {
            return None;
        }
        let more = self.roll() % (self.bad.jitter.as_micros() as u64 + 1);
        Some(now + self.bad.delay + Duration::from_micros(more))
    }
}

/// What is due by now, the earliest first.
fn due(way: &mut Vec<(Duration, SocketAddr, Vec<u8>)>, now: Duration) -> Option<(SocketAddr, Vec<u8>)> {
    let next = (0..way.len()).min_by_key(|index| way[*index].0).filter(|index| way[*index].0 <= now)?;
    let (_, who, bytes) = way.remove(next);
    Some((who, bytes))
}

impl<L: Line> Line for Worse<L> {
    fn send(&mut self, now: Duration, to: SocketAddr, bytes: &[u8]) {
        if let Some(at) = self.arrives(now) {
            self.out.push((at, to, bytes.to_vec()));
        }
        while let Some((to, bytes)) = due(&mut self.out, now) {
            self.line.send(now, to, &bytes);
        }
    }

    fn receive(&mut self, now: Duration) -> Option<(SocketAddr, Vec<u8>)> {
        while let Some((to, bytes)) = due(&mut self.out, now) {
            self.line.send(now, to, &bytes);
        }
        while let Some((from, bytes)) = self.line.receive(now) {
            if let Some(at) = self.arrives(now) {
                self.into.push((at, from, bytes));
            }
        }
        due(&mut self.into, now)
    }

    fn trouble(&self, now: Duration) -> Option<Trouble> {
        self.line.trouble(now)
    }
}

type Post = Arc<Mutex<VecDeque<(SocketAddr, Vec<u8>)>>>;

/// Two copies in one program, for tests.
pub struct Local {
    pub own: SocketAddr,
    into: Post,
    out: Post,
}

impl Local {
    pub fn pair() -> [Self; 2] {
        let [one, other] = [Post::default(), Post::default()];
        let at = |port: u16| SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        [Self { own: at(1), into: one.clone(), out: other.clone() }, Self { own: at(2), into: other, out: one }]
    }
}

impl Line for Local {
    fn send(&mut self, _: Duration, _: SocketAddr, bytes: &[u8]) {
        self.out.lock().expect("nobody panics with it").push_back((self.own, bytes.to_vec()));
    }

    fn receive(&mut self, _: Duration) -> Option<(SocketAddr, Vec<u8>)> {
        self.into.lock().expect("nobody panics with it").pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_line_is_late_and_loses_some() {
        let ms = Duration::from_millis;
        let [one, mut other] = Local::pair();
        let to = other.own;
        let mut one = Worse::new(one, Bad { delay: ms(40), jitter: ms(10), loss: 10 }, 3);
        for number in 0..1_000_u32 {
            one.send(Duration::ZERO, to, &number.to_le_bytes());
        }
        assert!(one.receive(ms(39)).is_none() && other.receive(ms(39)).is_none());
        one.receive(ms(51));
        let got: Vec<_> = std::iter::from_fn(|| other.receive(ms(51))).map(|(_, bytes)| bytes).collect();
        assert!((850..950).contains(&got.len()), "{}", got.len());
        let mut in_order = got.clone();
        in_order.sort_by_key(|bytes| u32::from_le_bytes(bytes[..].try_into().unwrap()));
        assert_ne!(got, in_order, "some overtake others");
    }

    #[test]
    fn an_address_needs_no_port() {
        assert_eq!(address(" 127.0.0.1 ").unwrap().to_string(), "127.0.0.1:41150");
        assert_eq!(address("10.0.0.7:99").unwrap().port(), 99);
        assert!(address(" ").is_err() && address(":5000").is_err() && address("").is_err() && address("127.0.0.1:x").is_err());
    }

    #[test]
    fn what_goes_out_of_one_socket_comes_in_at_another() {
        let (mut one, mut other) = (Udp::at(0).unwrap(), Udp::at(0).unwrap());
        let to = SocketAddr::from((Ipv4Addr::LOCALHOST, other.port().unwrap()));
        assert!(other.receive(Duration::ZERO).is_none(), "it doesn't wait");
        one.send(Duration::ZERO, to, b"hello");
        let got = (0..200).find_map(|_| {
            std::thread::sleep(Duration::from_millis(5));
            other.receive(Duration::ZERO)
        });
        assert_eq!(got.unwrap().1, b"hello");
    }
    /// Without this a guest who types the right address too early would only see that nothing happens.
    #[test]
    fn a_guest_is_told_that_nobody_waits_there_and_gets_through_once_somebody_does() {
        let mut host = Udp::at(0).unwrap();
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, host.port().unwrap()));
        let mut guest = Udp::towards(at).unwrap();
        let mut hears = |host: &mut Option<&mut Udp>, second: u64| {
            let now = Duration::from_secs(second);
            guest.send(now, at, b"knock");
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(5));
                if let Some((from, bytes)) = host.as_mut().and_then(|host| host.receive(now)) {
                    host.as_mut().unwrap().send(now, from, &bytes);
                }
                if let Some((from, bytes)) = guest.receive(now) {
                    assert_eq!((from, &bytes[..]), (at, &b"knock"[..]));
                    return Ok(guest.trouble(now));
                }
                if let Some(trouble) = guest.trouble(now) {
                    assert_eq!(guest.trouble(now + LATELY), None, "it doesn't count for ever");
                    return Err(trouble);
                }
            }
            panic!("neither an answer nor a word about why there is none");
        };
        assert_eq!(hears(&mut Some(&mut host), 1), Ok(None));
        drop(host);
        assert_eq!(hears(&mut None, 10), Err(Trouble::NobodyWaits));
        let mut host = Udp::at(at.port()).unwrap();
        assert_eq!(hears(&mut Some(&mut host), 20), Ok(None));
    }
}
