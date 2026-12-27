//! The rows of cards and plates that have more in them than fits on the screen, and all that moves them along: the arrows
//! bring the chosen card to the middle, the wheel or a swipe pushes the row, and so does the mouse at a side of the screen.

use super::screen::{Shown, come_in};
use super::{Menu, Press, RIVALS};
use crate::campaign;
use crate::letters::{BONE, DARK, ORANGE};
use crate::sim::Fight;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{UiGlobalTransform, UiTransform};
use mech_sim::{MissionKind, Place};

/// A place's card, and the gap between two.
pub(super) const CARD: f32 = 252.0;
pub(super) const GAP: f32 = 16.0;
/// The plate of a rival, and the gap between two. So wide that the last one in sight is cut off, and tells that there are
/// more.
pub(super) const ACE: f32 = 157.0;
pub(super) const NARROW: f32 = 10.0;

/// How soon a row is where it is going, per second. It starts and stops gently.
const ROLLS: f32 = 14.0;
/// How soon it is as fast as the mouse at a side of the screen wants it, per second.
const GATHERS: f32 = 6.0;
/// How soon it is at its end once it slows down for that, per second.
const BRAKES: f32 = 8.0;
/// How fast that is where the side begins, and at the very edge of the screen, per second.
const SLOWEST: f32 = 260.0;
const FASTEST: f32 = 1500.0;
/// Seconds the mouse rests at a side before the row moves, and on a card that is cut off before that comes into sight.
const RESTS: f32 = 0.12;
const RESTS_ON_CARD: f32 = 0.25;
/// How far the mouse has to go before it counts again, after a page came up under it or something else moved the row.
const WAKES: f32 = 24.0;
/// A notch of a wheel moves a row by a card. The least and most notches that count at a time: a Mac makes a tenth of one
/// out of a slow turn, and a great many out of a quick one.
const NOTCHES: [f32; 2] = [0.35, 3.0];
/// How wide the shadow is that a row goes into where it goes on.
const SHADOW: f32 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Long {
    Missions,
    Places,
    Rivals,
}

/// How many there are in a row, how wide each is, and the gap between two.
#[derive(Clone, Copy, Debug)]
struct Cards {
    many: usize,
    wide: f32,
    gap: f32,
}

/// What a row is seen through.
#[derive(Component)]
pub(super) struct Window(Long);

/// All that is in the row. This is what moves.
#[derive(Component)]
pub(super) struct Strip(Long);

/// Tells that there is more on this side: 0 is the left, and 1 the right.
#[derive(Component, Clone, Copy)]
pub(super) struct More(Long, usize);

/// Where a row is on the screen, and how wide that is, in the units of the page.
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    row: Rect,
    screen: f32,
}

/// What the mouse does to a row by being where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Push {
    None,
    /// Moves it along, from -1 to the left at full speed to 1.
    Along(f32),
    /// Brings this card into sight.
    Card(usize),
}

impl Long {
    const COUNT: usize = 3;
    const ALL: [Self; Self::COUNT] = [Self::Missions, Self::Places, Self::Rivals];

    fn cards(self) -> Cards {
        match self {
            Self::Missions => Cards { many: MissionKind::ALL.len(), wide: CARD, gap: GAP },
            Self::Places => Cards { many: Place::ALL.len(), wide: CARD, gap: GAP },
            Self::Rivals => Cards { many: RIVALS.len(), wide: ACE, gap: NARROW },
        }
    }

    fn chosen(self, menu: &Menu) -> usize {
        let chosen = match self {
            Self::Missions => match menu.fight {
                Fight::Mission(kind) => Some(campaign::number(kind)),
                _ => None,
            },
            Self::Places => Some(menu.place.index()),
            Self::Rivals => RIVALS.iter().position(|rival| *rival == menu.rival),
        };
        chosen.unwrap_or(0)
    }

    /// Puts such a row on a page: `outside` says how it lies there, and `fill` puts the cards in.
    pub fn spawn(self, page: &mut ChildSpawnerCommands, outside: Node, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
        page.spawn(outside).with_children(|outside| {
            let window = Node { width: percent(100), overflow: Overflow::clip_x(), ..default() };
            outside.spawn((Window(self), window)).with_children(|window| {
                let line = Node { column_gap: px(self.cards().gap), align_items: AlignItems::Stretch, ..default() };
                window.spawn((Strip(self), line, UiTransform::default())).with_children(fill);
            });
            for side in [0, 1] {
                let at = |out: f32, width: f32| {
                    let (left, right) = if side == 0 { (px(out), auto()) } else { (auto(), px(out)) };
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(0),
                        bottom: px(0),
                        width: px(width),
                        left,
                        right,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    }
                };
                outside.spawn((More(self, side), at(0.0, SHADOW), BackgroundGradient::default()));
                outside.spawn(at(-36.0, 28.0)).with_children(|beside| {
                    let edge = UiRect { top: px(4), right: px(4), ..default() };
                    let corner = Node { width: px(17), height: px(17), border: edge, ..default() };
                    beside.spawn((More(self, side), corner, BorderColor::all(Color::NONE), UiTransform::default()));
                });
            }
        });
    }
}

impl Cards {
    /// How far the row can move when there is so much room for it.
    fn most(self, room: f32) -> f32 {
        (self.many as f32 * (self.wide + self.gap) - self.gap - room).max(0.0)
    }

    fn left_of(self, card: usize) -> f32 {
        card as f32 * (self.wide + self.gap)
    }

    /// How far it moves to the left for this card to be in the middle, as far as there are any for that.
    fn centered(self, card: usize, room: f32) -> f32 {
        (self.left_of(card) + (self.wide - room) / 2.0).min(self.most(room)).max(0.0)
    }

    /// The shortest way from here to where all of this card is in sight.
    fn revealed(self, card: usize, at: f32, room: f32) -> f32 {
        let left = self.left_of(card);
        at.max(left + self.wide - room).min(left).clamp(0.0, self.most(room))
    }

    /// What the mouse does here to a row that has moved so far.
    fn pushed(self, at: f32, spot: &Spot, mouse: Vec2) -> Push {
        let Spot { row, screen } = *spot;
        let level = (row.min.y..=row.max.y).contains(&mouse.y);
        // Beside the row, or anywhere up and down the side of the screen.
        let sides = [row.min.x, if level { row.max.x } else { row.max.x.max(screen - row.min.x) }];
        if mouse.x < sides[0] {
            return Push::Along(-((row.min.x - mouse.x) / row.min.x).clamp(0.0, 1.0));
        }
        if mouse.x > sides[1] {
            return Push::Along(((mouse.x - row.max.x) / row.min.x).clamp(0.0, 1.0));
        }
        if !level {
            return Push::None;
        }
        let card = ((mouse.x - row.min.x + at) / (self.wide + self.gap)).max(0.0) as usize;
        let to = self.revealed(card.min(self.many - 1), at, row.width());
        if card < self.many && (to - at).abs() > 1.0 { Push::Card(card) } else { Push::None }
    }
}

/// Where a row is on its way.
#[derive(Clone, Copy, Debug, Default)]
struct Rolling {
    /// How far it has moved to the left. Nothing before it is known how much room there is.
    at: Option<f32>,
    to: f32,
    speed: f32,
    chosen: usize,
    spot: Spot,
    /// What the mouse has been doing to it, and for how many seconds.
    push: Option<Push>,
    rested: f32,
    /// How much the sign on each side leans to where the row is going.
    leans: [f32; 2],
}

impl Rolling {
    /// Goes by itself to where it is going.
    fn settle(&mut self, seconds: f32) {
        let Some(at) = &mut self.at else { return };
        let away = *at - self.to;
        let (turn, left) = ((self.speed + ROLLS * away) * seconds, (-ROLLS * seconds).exp());
        *at = self.to + (away + turn) * left;
        self.speed = (self.speed - ROLLS * turn) * left;
    }

    /// Is moved along, `push` as in [`Push::Along`]. What it has left of that it uses up by itself.
    fn along(&mut self, push: f32, most: f32, seconds: f32) {
        let Some(at) = &mut self.at else { return };
        let wanted = push.signum() * (SLOWEST + (FASTEST - SLOWEST) * push * push);
        self.speed += (wanted - self.speed) * (1.0 - (-GATHERS * seconds).exp());
        // The nearer to an end the slower, so that it stops there without a bump.
        self.speed = self.speed.clamp(-*at * BRAKES, (most - *at).max(0.0) * BRAKES);
        *at = (*at + self.speed * seconds).clamp(0.0, most);
        self.to = (*at + self.speed / ROLLS).clamp(0.0, most);
    }

    /// A push only counts after the mouse has rested there for a moment.
    fn rests(&mut self, push: Push, seconds: f32) -> Push {
        let same = match (self.push, push) {
            (Some(Push::Along(last)), Push::Along(now)) => (last < 0.0) == (now < 0.0),
            (last, now) => last == Some(now),
        };
        self.rested = if same { self.rested + seconds } else { 0.0 };
        self.push = Some(push);
        let long = if matches!(push, Push::Card(_)) { RESTS_ON_CARD } else { RESTS };
        if self.rested >= long { push } else { Push::None }
    }
}

/// How far the wheel or a swipe moves a row to the left, and whether that is at once, as under a finger.
fn wheeled(wheel: &AccumulatedMouseScroll, cards: Cards, unit: f32) -> (f32, bool) {
    let Vec2 { x, y } = wheel.delta;
    // A wheel only has the one way, and a swipe is never quite straight.
    let far = -if x.abs() > y.abs() { x } else { y };
    match wheel.unit {
        MouseScrollUnit::Pixel => (far * unit, true),
        MouseScrollUnit::Line if far == 0.0 => (0.0, false),
        MouseScrollUnit::Line => (far.signum() * far.abs().clamp(NOTCHES[0], NOTCHES[1]) * (cards.wide + cards.gap), false),
    }
}

/// What is known of the rows from one frame to the next: every change on a page puts new ones there, which have to be
/// where the last ones were.
#[derive(Default)]
pub(super) struct Known {
    rows: [Rolling; Long::COUNT],
    /// From the screen's own pixels, which the mouse has, to the units of the page.
    unit: Option<f32>,
    /// Where the mouse was when it stopped counting, until it has moved away from there.
    asleep: Option<Vec2>,
}

pub(super) fn roll(
    time: Res<Time<Real>>,
    wheel: Res<AccumulatedMouseScroll>,
    mut menu: ResMut<Menu>,
    page: Query<&ComputedNode, With<Shown>>,
    windows: Query<(&Window, &ComputedNode, &UiGlobalTransform)>,
    presses: Query<(&Press, &ComputedNode, &UiGlobalTransform)>,
    mut strips: Query<(&Strip, &mut UiTransform)>,
    mut signs: Query<(&More, Option<&mut BackgroundGradient>, &mut BorderColor, &mut UiTransform), Without<Strip>>,
    mut known: Local<Known>,
) {
    let menu = menu.bypass_change_detection();
    let Known { rows, unit, asleep } = &mut *known;
    let seconds = time.delta_secs().min(0.1);
    let mut there = [false; Long::COUNT];
    for (Window(which), node, place) in &windows {
        there[*which as usize] = true;
        // What was just put on the screen only has its place in the next frame.
        if !node.is_empty() {
            let scale = node.inverse_scale_factor();
            let screen = page.iter().map(|page| page.size().x * scale).fold(0.0, f32::max);
            let row = Rect::from_center_size(place.translation * scale, node.size() * scale);
            rows[*which as usize].spot = Spot { row, screen };
            *unit = Some(scale);
        }
    }
    let Some(unit) = *unit else { return };
    let mouse = menu.cursor.map(|at| at * unit);
    let wheeling = wheel.delta != Vec2::ZERO;
    menu.by_keys &= !wheeling;
    if std::mem::take(&mut menu.mouse_sleeps) || wheeling {
        *asleep = mouse;
    } else if asleep.zip(mouse).is_none_or(|(from, at)| from.distance(at) > WAKES) {
        *asleep = None;
    }

    // The mouse means the row that it is level with, or that is nearest to that.
    let meant = mouse.filter(|_| menu.then.is_none() && !menu.is_asking()).and_then(|at| {
        let away = |which: &Long| {
            let row = rows[*which as usize].spot.row;
            (row.min.y - at.y).max(at.y - row.max.y).max(0.0)
        };
        let is_long = |which: &Long| there[*which as usize] && which.cards().most(rows[*which as usize].spot.row.width()) > 0.0;
        Long::ALL.into_iter().filter(is_long).min_by(|one, other| away(one).total_cmp(&away(other)))
    });
    // There can be something else to press beside a row.
    let on_other = mouse.is_some_and(|at| {
        let mut others = presses.iter().filter(|(press, ..)| !matches!(press, Press::Choice(..)));
        others.any(|(_, node, place)| node.contains_point(*place, at / unit))
    });

    for which in Long::ALL {
        let (row, cards) = (&mut rows[which as usize], which.cards());
        let room = row.spot.row.width();
        if !there[which as usize] || room <= 0.0 {
            // It keeps how much room it had, for when it is back.
            *row = Rolling { spot: row.spot, ..default() };
            continue;
        }
        let (most, chosen) = (cards.most(room), which.chosen(menu));
        let mut at = *row.at.get_or_insert_with(|| {
            (row.to, row.chosen) = (cards.centered(chosen, room), chosen);
            row.to
        });
        let mut along = 0.0;
        if menu.by_keys {
            row.to = cards.centered(chosen, room);
        } else {
            if row.chosen != chosen {
                // It was clicked on, and stays under the mouse.
                row.to = cards.revealed(chosen, at, room);
            }
            let here = mouse.filter(|_| meant == Some(which));
            if here.is_some() && wheeling {
                let (far, at_once) = wheeled(&wheel, cards, unit);
                row.to = (if at_once { at } else { row.to } + far).clamp(0.0, most);
                if at_once {
                    at = row.to;
                    (row.at, row.speed) = (Some(at), 0.0);
                }
            }
            let push = match here {
                Some(mouse) if asleep.is_none() && !on_other => cards.pushed(at, &row.spot, mouse),
                _ => Push::None,
            };
            match row.rests(push, seconds) {
                Push::Along(push) => along = push,
                Push::Card(card) => row.to = cards.revealed(card, at, room),
                Push::None => {}
            }
        }
        row.chosen = chosen;
        row.to = row.to.clamp(0.0, most);
        if along == 0.0 {
            row.settle(seconds)
        } else {
            row.along(along, most, seconds)
        }
        for (lean, pushed) in row.leans.iter_mut().zip([along < 0.0, along > 0.0]) {
            *lean += (f32::from(u8::from(pushed)) - *lean) * (1.0 - (-ROLLS * seconds).exp());
        }
        for (_, mut strip) in strips.iter_mut().filter(|(Strip(of), _)| *of == which) {
            strip.translation = Val2::px(-row.at.unwrap_or(0.0), 0.0);
        }
    }

    for (More(which, side), shadow, mut edge, mut place) in &mut signs {
        let row = &rows[*which as usize];
        let at = row.at.unwrap_or(0.0);
        let hidden = [at, which.cards().most(row.spot.row.width()) - at][*side];
        let shown = (hidden / SHADOW).clamp(0.0, 1.0) * come_in(menu.opened - 0.3);
        let (way, lean) = ([-1.0, 1.0][*side], row.leans[*side]);
        if let Some(mut shadow) = shadow {
            let stops =
                vec![ColorStop::percent(DARK.with_alpha(0.8 * shown), 0.0), ColorStop::percent(DARK.with_alpha(0.0), 100.0)];
            let shade = if *side == 0 { LinearGradient::to_right(stops) } else { LinearGradient::to_left(stops) };
            shadow.set_if_neq(BackgroundGradient::from(shade));
        } else {
            edge.set_if_neq(BorderColor::all(BONE.mix(&ORANGE, lean).with_alpha(shown)));
            // The corner of a square on its tip.
            let rotation = Rot2::degrees(45.0 + 180.0 * (1 - side) as f32);
            place.set_if_neq(UiTransform { translation: Val2::px(way * (5.0 * lean - 4.0), 0.0), rotation, ..default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;
    const CARDS: Cards = Cards { many: 7, wide: CARD, gap: GAP };
    /// As on a screen of 1440 to 900.
    const SPOT: Spot = Spot { row: Rect { min: Vec2::new(84.0, 500.0), max: Vec2::new(1356.0, 680.0) }, screen: 1440.0 };

    fn frames(count: u32, mut each: impl FnMut()) {
        (0..count).for_each(|_| each());
    }

    #[test]
    fn the_chosen_card_is_always_in_sight() {
        for room in [600.0, 1272.0, 3000.0] {
            for many in 1..20 {
                let cards = Cards { many, ..CARDS };
                for chosen in 0..many {
                    let places = [0.0, 300.0, cards.most(room)].map(|at| cards.revealed(chosen, at.min(cards.most(room)), room));
                    for at in places.into_iter().chain([cards.centered(chosen, room)]) {
                        let left = cards.left_of(chosen) - at;
                        assert!(left >= 0.0 && left + CARD <= room, "{chosen} of {many} in {room}");
                    }
                }
            }
        }
        assert_eq!(Cards { many: 4, ..CARDS }.centered(3, 1272.0), 0.0, "four fit, so they stay");
        assert_eq!(CARDS.revealed(1, 0.0, 1272.0), 0.0, "in sight, so nothing moves");
    }

    #[test]
    fn a_row_goes_all_the_way_at_a_side_and_stops_there_gently() {
        let most = CARDS.most(1272.0);
        let mut row = Rolling { at: Some(0.0), ..default() };
        let (mut last, mut speed, mut fastest): (f32, f32, f32) = (0.0, 0.0, 0.0);
        frames(120, || {
            row.along(1.0, most, FRAME);
            let now = (row.at.unwrap() - last) / FRAME;
            assert!(now >= 0.0 && (now - speed).abs() < 200.0, "from {speed} to {now} at once");
            (last, speed, fastest) = (row.at.unwrap(), now, fastest.max(now));
        });
        assert!(most - last < 0.5 && fastest > 700.0, "{last} of {most}, {fastest}");
        // Let go in the middle, it comes to rest soon and doesn't turn round.
        let mut row = Rolling { at: Some(0.0), ..default() };
        frames(20, || row.along(1.0, 5000.0, FRAME));
        let from = row.at.unwrap();
        let mut last = from;
        frames(60, || {
            row.settle(FRAME);
            assert!(row.at.unwrap() >= last - 0.01);
            last = row.at.unwrap();
        });
        assert!(row.speed.abs() < 1.0 && last - from < 120.0);
    }

    #[test]
    fn the_mouse_pushes_at_a_side_brings_a_cut_card_into_sight_and_leaves_the_others_alone() {
        let at = |x: f32, y: f32| CARDS.pushed(0.0, &SPOT, Vec2::new(x, y));
        let Push::Along(slow) = at(1370.0, 600.0) else { panic!() };
        let Push::Along(fast) = at(1430.0, 100.0) else { panic!("anywhere up and down the side") };
        assert!(0.0 < slow && slow < fast && fast <= 1.0);
        assert!(matches!(at(5.0, 600.0), Push::Along(push) if push < -0.9));
        assert_eq!((at(700.0, 600.0), at(1300.0, 100.0)), (Push::None, Push::None));
        assert_eq!(at(1300.0, 600.0), Push::Card(4));
        // Then it is under the mouse still, and stays there.
        let to = CARDS.revealed(4, 0.0, 1272.0);
        assert_eq!(CARDS.pushed(to, &SPOT, Vec2::new(1300.0, 600.0)), Push::None);
        // Next to a row there can be something that belongs to it no more than to the side of the screen.
        let narrow = Spot { row: Rect { max: Vec2::new(1140.0, 680.0), ..SPOT.row }, ..SPOT };
        assert_eq!(CARDS.pushed(0.0, &narrow, Vec2::new(1200.0, 800.0)), Push::None);
    }

    #[test]
    fn a_mouse_that_only_passes_does_nothing() {
        let mut row = Rolling::default();
        frames(5, || assert_eq!(row.rests(Push::Along(0.5), FRAME), Push::None));
        frames(5, || assert_eq!(row.rests(Push::None, FRAME), Push::None));
        frames(5, || assert_eq!(row.rests(Push::Along(0.5), FRAME), Push::None));
        frames(5, || _ = row.rests(Push::Along(0.9), FRAME));
        assert_eq!(row.rests(Push::Along(0.8), FRAME), Push::Along(0.8));
    }

    /// The page with the missions as it lies on a screen with two pixels to a unit.
    struct Page(App);

    impl Page {
        fn new(mouse: Vec2) -> Self {
            let mut app = App::new();
            app.insert_resource(Time::<Real>::default())
                .init_resource::<AccumulatedMouseScroll>()
                .insert_resource(Menu {
                    page: Some(super::super::Page::Mission),
                    fight: Fight::Mission(MissionKind::Landfall),
                    cursor: Some(mouse * 2.0),
                    mouse_sleeps: true,
                    ..default()
                })
                .add_systems(Update, roll);
            let node = |size: Vec2| ComputedNode { size: size * 2.0, inverse_scale_factor: 0.5, ..default() };
            let middle = UiGlobalTransform::from_translation(SPOT.row.center() * 2.0);
            app.world_mut().spawn((Shown, node(Vec2::new(1440.0, 900.0))));
            app.world_mut().spawn((Window(Long::Missions), node(SPOT.row.size()), middle));
            app.world_mut().spawn((Strip(Long::Missions), UiTransform::default()));
            let mut page = Self(app);
            page.wait(1);
            page
        }

        fn wait(&mut self, count: u32) {
            frames(count, || {
                self.0.world_mut().resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_secs_f32(FRAME));
                self.0.update();
                *self.0.world_mut().resource_mut() = AccumulatedMouseScroll::default();
            });
        }

        fn menu(&mut self) -> Mut<'_, Menu> {
            self.0.world_mut().resource_mut()
        }

        fn mouse(&mut self, x: f32, y: f32) {
            self.menu().cursor = Some(Vec2::new(x, y) * 2.0);
        }

        fn wheel(&mut self, unit: MouseScrollUnit, x: f32, y: f32) {
            *self.0.world_mut().resource_mut() = AccumulatedMouseScroll { unit, delta: Vec2::new(x, y) };
            self.wait(1);
        }

        fn at(&mut self) -> f32 {
            let strip = self.0.world_mut().query_filtered::<&UiTransform, With<Strip>>().single(self.0.world()).unwrap();
            let Val::Px(x) = strip.translation.x else { panic!() };
            -x
        }
    }

    #[test]
    fn a_page_that_comes_up_under_the_mouse_stays_until_the_mouse_moves() {
        let mut page = Page::new(Vec2::new(1420.0, 300.0));
        page.wait(90);
        assert_eq!(page.at(), 0.0);
        page.mouse(1420.0, 330.0);
        // Long enough for however many missions there are.
        page.wait(480);
        assert!((page.at() - Long::Missions.cards().most(1272.0)).abs() < 1.0, "{}", page.at());
        // An arrow is stronger, and brings the chosen one back.
        (page.menu().by_keys, page.menu().mouse_sleeps) = (true, true);
        page.wait(90);
        page.menu().by_keys = false;
        page.wait(90);
        assert!(page.at().abs() < 1.0);
    }

    #[test]
    fn a_swipe_moves_the_row_with_the_fingers_and_a_wheel_by_cards() {
        let mut page = Page::new(Vec2::new(700.0, 300.0));
        // Two pixels are one unit, and the content goes where the fingers go.
        page.wheel(MouseScrollUnit::Pixel, -200.0, 12.0);
        assert_eq!(page.at(), 100.0);
        page.wheel(MouseScrollUnit::Pixel, 80.0, 0.0);
        assert_eq!(page.at(), 60.0);
        page.wheel(MouseScrollUnit::Pixel, 9000.0, 0.0);
        assert_eq!(page.at(), 0.0);
        page.wheel(MouseScrollUnit::Line, 0.0, -1.0);
        page.wait(60);
        assert!((page.at() - (CARD + GAP)).abs() < 1.0, "{}", page.at());
        page.wheel(MouseScrollUnit::Line, 0.0, 1.0);
        page.wait(60);
        assert!(page.at().abs() < 1.0);
    }

    #[test]
    fn a_card_that_is_clicked_on_stays_where_it_is() {
        let mut page = Page::new(Vec2::new(900.0, 600.0));
        page.menu().fight = Fight::Mission(campaign::numbered(3));
        page.wait(60);
        assert_eq!(page.at(), 0.0);
        // The arrows bring it to the middle.
        page.menu().by_keys = true;
        page.wait(90);
        assert!((page.at() - CARDS.centered(3, 1272.0)).abs() < 1.0);
    }
}
