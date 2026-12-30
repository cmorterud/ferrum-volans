//! What web/making.js and web/mixing.js call. They write what they have to say into [`room`] and read answers from where these
//! point, since nothing but numbers can be passed.
//!
//! It is plain and not made with wasm-bindgen because the thread that mixes has next to nothing of what a page has, not even
//! what turns bytes into text.

use mech_sound::music::{Suite, Theme};
use mech_sound::parcel::{Goods, Parcel, Unpacking, Words};
use mech_sound::{Bank, Levels, Mixer, Play};
use std::cell::RefCell;
use std::sync::Arc;

#[derive(Default)]
struct State {
    /// What was written for the next call.
    room: Vec<u32>,
    /// What was worked out last and is on its way out.
    parcel: Option<Parcel>,
    mixer: Option<Mixer>,
    unpacking: Option<Unpacking>,
    /// The music that is there, whether or not the mixer still has it.
    kept: Vec<Arc<Suite>>,
    /// The left ear's samples, then the right one's.
    mixed: Vec<f32>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn with<T>(run: impl FnOnce(&mut State) -> T) -> T {
    STATE.with_borrow_mut(run)
}

impl State {
    fn words(&self, count: usize) -> Vec<f32> {
        self.room.iter().take(count).map(|word| f32::from_bits(*word)).collect()
    }
}

/// Where to write so many words.
#[unsafe(no_mangle)]
pub extern "C" fn room(words: usize) -> *mut u32 {
    with(|state| {
        if state.room.len() < words {
            state.room.resize(words, 0);
        }
        state.room.as_mut_ptr()
    })
}

/// Works out every sound that plays once.
#[unsafe(no_mangle)]
pub extern "C" fn make_bank() {
    let parcel = Parcel::bank(&Bank::new());
    with(|state| state.parcel = Some(parcel));
}

/// Works out all the music of a theme, by its number. False if there is no such theme.
#[unsafe(no_mangle)]
pub extern "C" fn make_suite(theme: u32) -> bool {
    let Some(theme) = Theme::read(&[theme as f32]) else { return false };
    let parcel = Parcel::suite(&Suite::new(theme));
    with(|state| state.parcel = Some(parcel));
    true
}

/// A part of what was worked out, 0 for its head and 1 for its body.
fn part<T>(part: u32, get: impl FnOnce(&[u32]) -> T) -> T {
    with(|state| match (&state.parcel, part) {
        (Some(parcel), 0) => get(&parcel.head),
        (Some(parcel), _) => get(&parcel.body),
        (None, _) => get(&[]),
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn part_at(which: u32) -> *const u32 {
    part(which, <[u32]>::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn part_long(which: u32) -> usize {
    part(which, <[u32]>::len)
}

/// It has been copied.
#[unsafe(no_mangle)]
pub extern "C" fn sent() {
    with(|state| state.parcel = None);
}

/// Begins to mix, at so many samples a second.
#[unsafe(no_mangle)]
pub extern "C" fn start(rate: f32) {
    with(|state| state.mixer = Some(Mixer::new(rate)));
}

/// The head of a parcel is in the room. False if it isn't one.
#[unsafe(no_mangle)]
pub extern "C" fn unpack(words: usize) -> bool {
    with(|state| {
        state.unpacking = state.room.get(..words).and_then(Unpacking::new);
        state.unpacking.is_some()
    })
}

/// More of its body is in the room. Says how much is still to come. With the last of it, the mixer has it.
#[unsafe(no_mangle)]
pub extern "C" fn add(words: usize) -> usize {
    with(|state| {
        let Some(unpacking) = &mut state.unpacking else { return 0 };
        unpacking.add(&state.room[..words.min(state.room.len())]);
        let left = unpacking.left();
        if left == 0
            && let Some(goods) = state.unpacking.take().and_then(Unpacking::open)
            && let Some(mixer) = &mut state.mixer
        {
            match goods {
                Goods::Bank(bank) => mixer.fill(Arc::new(bank)),
                Goods::Suite(suite) => state.kept.push(Arc::new(suite)),
            }
        }
        left
    })
}

/// Hands the mixer the music of a theme that is there.
#[unsafe(no_mangle)]
pub extern "C" fn score(theme: u32) {
    with(|state| {
        let State { mixer: Some(mixer), kept, .. } = state else { return };
        if let Some(suite) = kept.iter().find(|suite| suite.theme as u32 == theme) {
            mixer.score(suite.clone());
        }
    });
}

/// Nobody will ask for this one again.
#[unsafe(no_mangle)]
pub extern "C" fn forget(theme: u32) {
    with(|state| state.kept.retain(|suite| suite.theme as u32 != theme));
}

/// The levels are in the room.
#[unsafe(no_mangle)]
pub extern "C" fn set(words: usize) {
    with(|state| {
        let levels = Levels::read(&state.words(words));
        if let (Some(mixer), Some(levels)) = (&mut state.mixer, levels) {
            mixer.set(levels);
        }
    });
}

/// Something to play is in the room.
#[unsafe(no_mangle)]
pub extern "C" fn play(words: usize) {
    with(|state| {
        let play = Play::read(&state.words(words));
        if let (Some(mixer), Some(play)) = (&mut state.mixer, play) {
            mixer.play(play);
        }
    });
}

/// The next so many samples for each ear, the left one's first.
#[unsafe(no_mangle)]
pub extern "C" fn mix(samples: usize) -> *const f32 {
    with(|state| {
        let State { mixer, mixed, .. } = state;
        mixed.resize(samples * 2, 0.0);
        if let Some(mixer) = mixer {
            for at in 0..samples {
                [mixed[at], mixed[samples + at]] = mixer.next_frame();
            }
        }
        mixed.as_ptr()
    })
}
