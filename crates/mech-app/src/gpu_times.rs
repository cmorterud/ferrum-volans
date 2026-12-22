//! How long the graphics card spends on each step of drawing, printed after a run with `--shots`.
//! Not in a run that is timed: asking the card takes a little time of its own.

use crate::{Options, loading::Loading};
use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use std::collections::BTreeMap;

/// Milliseconds in all, and how many frames had them.
#[derive(Resource, Default)]
struct Spent(BTreeMap<String, (f64, u32)>);

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    if options.autotest.is_some() && options.shots.is_some() && !options.only_shots {
        app.add_plugins(RenderDiagnosticsPlugin).init_resource::<Spent>().add_systems(Last, (add_up, report).chain());
    }
}

fn add_up(measured: Res<DiagnosticsStore>, loading: Res<Loading>, mut spent: ResMut<Spent>) {
    if !loading.ready {
        return;
    }
    for one in measured.iter() {
        if let Some(step) = one.path().as_str().strip_suffix("/elapsed_gpu")
            && let Some(took) = one.value()
        {
            let sum = spent.0.entry(step.trim_start_matches("render/").to_string()).or_default();
            sum.0 += took;
            sum.1 += 1;
        }
    }
}

fn report(mut exits: MessageReader<AppExit>, spent: Res<Spent>) {
    if exits.read().next().is_none() {
        return;
    }
    let mut steps: Vec<_> = spent.0.iter().map(|(step, (sum, frames))| (sum / f64::from(*frames), step)).collect();
    steps.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (took, step) in steps {
        println!("graphics card: {took:7.3} ms  {step}");
    }
}
