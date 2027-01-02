//! Draws every arena from above, for the design document: `cargo run -p mech-sim --example arena_maps -- docs/design/maps`.
//! Run it again after changing where something stands.
#![allow(clippy::float_arithmetic)]

use std::fmt::Write;

use mech_sim::{Arena, Fp, Place, PropKind, Solid, Stuff, Vec2Fp, Vec3Fp};

/// The width of a picture, in its own units.
const SIDE: f64 = 760.0;
/// The colours of low, middling and high things, from above. Each holds up to this height, in metres.
const HEIGHTS: [(f64, &str); 6] =
    [(3.0, "#dbe4ea"), (20.0, "#b7c8d4"), (60.0, "#8ba6b9"), (120.0, "#5f8199"), (200.0, "#395b75"), (f64::MAX, "#1a3549")];

/// The picture of one arena, and how its metres go on it.
struct Map {
    svg: String,
    half: f64,
}

impl Map {
    fn at(&self, at: Vec2Fp) -> (f64, f64) {
        let part = |value: Fp| (value.to_num::<f64>() + self.half) / (self.half * 2.0) * SIDE;
        (part(at.x), part(at.z))
    }

    fn long(&self, metres: f64) -> f64 {
        metres / (self.half * 2.0) * SIDE
    }

    fn rect(&mut self, min: Vec2Fp, max: Vec2Fp, look: &str) {
        let ((x, y), (right, bottom)) = (self.at(min), self.at(max));
        let (wide, high) = (right - x, bottom - y);
        writeln!(self.svg, r#"<rect x="{x:.1}" y="{y:.1}" width="{wide:.1}" height="{high:.1}" {look}/>"#).unwrap();
    }

    fn circle(&mut self, at: Vec2Fp, metres: f64, look: &str) {
        let ((x, y), radius) = (self.at(at), self.long(metres));
        writeln!(self.svg, r#"<circle cx="{x:.1}" cy="{y:.1}" r="{radius:.1}" {look}/>"#).unwrap();
    }

    fn text(&mut self, x: f64, y: f64, words: &str) {
        writeln!(
            self.svg,
            r##"<text x="{x:.0}" y="{y:.0}" font-family="sans-serif" font-size="13" fill="#22313c">{words}</text>"##
        )
        .unwrap();
    }

    /// Something solid, as dark as it is high. What a mech can pass under has a dashed edge and lets what is below show through.
    fn solid(&mut self, solid: &Solid) {
        let under = solid.min.y > Fp::from_num(6);
        let edge = if under { r#"fill-opacity="0.8" stroke-dasharray="3 2""# } else { "" };
        // The ground between crevasses is made of blocks as well, and where those meet is nothing to see.
        let width = if solid.max.y == 0 { "0" } else { "0.5" };
        let look = format!(r##"fill="{}" stroke="#22313c" stroke-width="{width}" {edge}"##, colour(solid.max.y));
        self.rect(solid.min.flat(), solid.max.flat(), &look);
    }

    /// The outline of a block that lies at an angle.
    fn tilted(&mut self, corners: &[Vec3Fp]) {
        let high = corners.iter().map(|at| at.y).max().unwrap_or_default();
        let points = outline(corners.iter().map(|at| self.at(at.flat())).collect());
        let points: Vec<String> = points.iter().map(|(x, y)| format!("{x:.1},{y:.1}")).collect();
        let (points, fill) = (points.join(" "), colour(high));
        writeln!(
            self.svg,
            r##"<polygon points="{points}" fill="{fill}" fill-opacity="0.85" stroke="#22313c" stroke-width="0.5"/>"##
        )
        .unwrap();
    }
}

fn colour(top: Fp) -> &'static str {
    HEIGHTS.iter().find(|(height, _)| top.to_num::<f64>() <= *height).map_or("#000", |(_, colour)| colour)
}

/// The points on the outside of all of these, in order round them.
fn outline(mut points: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let half = |points: &mut dyn Iterator<Item = (f64, f64)>| {
        let mut round: Vec<(f64, f64)> = Vec::new();
        for next in points {
            while let [.., a, b] = round[..] {
                if (b.0 - a.0) * (next.1 - a.1) - (b.1 - a.1) * (next.0 - a.0) > 0.0 {
                    break;
                }
                round.pop();
            }
            round.push(next);
        }
        round.pop();
        round
    };
    let mut round = half(&mut points.iter().copied());
    round.extend(half(&mut points.iter().rev().copied()));
    round
}

fn draw(arena: &Arena) -> String {
    let mut map = Map { svg: String::new(), half: arena.half.to_num() };
    let high = SIDE + 52.0;
    writeln!(map.svg, r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIDE} {high}" width="{SIDE}" height="{high}">"#)
        .unwrap();
    writeln!(map.svg, r##"<rect width="{SIDE}" height="{high}" fill="#ffffff"/>"##).unwrap();
    let ground = match arena.ground {
        _ if arena.space.is_some() => "#eef0f6",
        _ if arena.storm.is_some() => "#e9e3ef",
        _ if arena.floor < 0 => "#7d9fb0",
        Stuff::Metal => "#f4f2ee",
        Stuff::Ice => "#eff7fa",
        Stuff::Water => "#dcebf2",
    };
    writeln!(map.svg, r#"<rect width="{SIDE}" height="{SIDE}" fill="{ground}"/>"#).unwrap();
    for lane in &arena.lanes {
        let colour = if lane.flow.z < 0 { "#9cc4f5" } else { "#f5cf8a" };
        map.rect(lane.min, lane.max, &format!(r#"fill="{colour}""#));
    }

    let mut solids: Vec<&Solid> = arena.solids.iter().collect();
    solids.sort_by_key(|solid| solid.max.y);
    for solid in solids {
        map.solid(solid);
    }
    for melt in &arena.melts {
        map.rect(melt.min, melt.max, r##"fill="#e8542f""##);
    }
    for hulk in arena.tilted() {
        for block in &hulk.blocks {
            let ends = [block.min, block.max];
            let corner = |n: usize| hulk.world(Vec3Fp::new(ends[n & 1].x, ends[n >> 1 & 1].y, ends[n >> 2].z)) + hulk.middle;
            map.tilted(&(0..8).map(corner).collect::<Vec<_>>());
        }
    }
    for prop in arena.props() {
        let (min, max) = (prop.solid.min.flat(), prop.solid.max.flat());
        match prop.kind {
            PropKind::Crust => map.rect(min, max, r##"fill="#8fe0c8" stroke="#2f9c7f" stroke-width="0.5""##),
            PropKind::Tank => map.rect(min, max, r##"fill="#d4351c" stroke="#d4351c" stroke-width="1.5""##),
            _ => map.rect(min, max, r##"fill="#b98a4a" stroke="#6d4f26" stroke-width="0.5""##),
        }
    }
    for vent in &arena.vents {
        map.circle(vent.at, vent.radius.to_num(), r##"fill="#ffffff" fill-opacity="0.6" stroke="#d4351c" stroke-width="2""##);
    }
    if let Some(breach) = arena.breach {
        map.circle(breach.at, breach.radius.to_num(), r##"fill="#22313c""##);
        map.circle(breach.at, breach.reach.to_num(), r##"fill="none" stroke="#d4351c" stroke-width="2" stroke-dasharray="6 5""##);
    }
    if arena.surge.is_some() {
        map.circle(Vec2Fp::ZERO, 60.0, r##"fill="none" stroke="#d4351c" stroke-width="2""##);
    }
    for (number, (at, _)) in arena.spawns.iter().enumerate() {
        let (x, y) = map.at(at.flat());
        writeln!(map.svg, r##"<circle cx="{x:.1}" cy="{y:.1}" r="10" fill="#ffd33d" stroke="#22313c" stroke-width="1.5"/>"##)
            .unwrap();
        map.text(x - 4.0, y + 5.0, &(number + 1).to_string());
    }

    // What the colours mean, and how long a hundred metres are.
    let mut x = 8.0;
    map.text(x, SIDE + 20.0, "Top of it, in metres:");
    x += 136.0;
    let mut from = 0.0;
    for (to, colour) in HEIGHTS {
        writeln!(
            map.svg,
            r##"<rect x="{x}" y="{}" width="16" height="14" fill="{colour}" stroke="#22313c" stroke-width="0.5"/>"##,
            SIDE + 9.0
        )
        .unwrap();
        let words = if to == f64::MAX { format!("over {from}") } else { format!("to {to}") };
        map.text(x + 21.0, SIDE + 20.0, &words);
        x += 76.0;
        from = to;
    }
    let (long, y) = (map.long(200.0), SIDE + 40.0);
    writeln!(map.svg, r##"<path d="M8 {y} h{long:.1}" stroke="#22313c" stroke-width="3"/>"##).unwrap();
    let across = map.half * 2.0;
    map.text(long + 16.0, y + 4.0, &format!("200 m. The arena is {across} m across and its ceiling is at {} m.", arena.ceiling));
    map.svg.push_str("</svg>\n");
    map.svg
}

fn main() {
    let folder = std::env::args().nth(1).expect("say which folder the maps go to");
    std::fs::create_dir_all(&folder).expect("the folder can be made");
    for place in Place::ALL {
        let path = format!("{folder}/{}.svg", place.name());
        std::fs::write(&path, draw(&place.arena())).expect("the map can be written");
        println!("{path}");
    }
}
