//! What a survival run says: what a fight asks for, and what each thing does that can be picked up on the way.

use crate::aces::billing;
use crate::sim::PLAYER;
use mech_sim::{LAP, Outcome, RunStage, TICKS_PER_SECOND, Trial, Upgrade, World};

/// What a fight of a run is called, and what there is to do in it.
pub fn trial(trial: Trial) -> [&'static str; 2] {
    match trial {
        Trial::Duel => ["Duel", "One full mech. Bring it down."],
        Trial::Swarm => ["Swarm", "Light mechs, a few at a time. Destroy all of them."],
        Trial::Escort => ["Escort", "A full mech and the light ones that follow it. They stop once it is down."],
        Trial::Holdout => ["Holdout", "More come than you can destroy. Stay alive until the clock runs out."],
        Trial::Blades => ["Blades", "One full mech, and no guns for either of you."],
        Trial::Pair => ["Two at once", "Two full mechs, both worn. Bring both down."],
        Trial::Rival(ace) => [billing(ace).name, "A rival, and there is no way around them."],
    }
}

/// Which fight of how many it is. After the last of them it goes on, and there is nothing to count up to.
pub fn number(stage: RunStage) -> String {
    let number = stage.number + 1;
    if stage.number < LAP { format!("Fight {number} of {LAP}") } else { format!("Fight {number}") }
}

/// The two lines that a fight begins with.
pub fn opens(stage: RunStage) -> [String; 2] {
    [number(stage).to_uppercase(), trial(stage.trial())[0].into()]
}

/// How far it is, for the top of the screen.
pub fn tally(world: &World, stage: RunStage) -> String {
    let left = match (world.swarm(), world.holds_for()) {
        (Some((left, _)), _) => format!("{left} LEFT"),
        (_, Some(ticks)) => {
            let seconds = ticks.div_ceil(TICKS_PER_SECOND as u32);
            format!("HOLD OUT  {}:{:02}", seconds / 60, seconds % 60)
        }
        _ => match world.mechs[1..].iter().filter(|mech| mech.alive()).count() {
            0 | 1 => trial(stage.trial())[0].to_uppercase(),
            more => format!("{more} LEFT"),
        },
    };
    format!("{}    {left}", number(stage).to_uppercase())
}

/// How a fight of a run ended, in large letters, and what that means.
pub fn verdict(world: &World) -> Option<(bool, [String; 2])> {
    let survival = world.survival.as_ref()?;
    let stage = survival.stage;
    Some(match survival.outcome? {
        Outcome::Won => {
            let left = share(world.mechs[PLAYER].armor.to_num::<f32>() / world.tuning_of(PLAYER).armor_max.to_num::<f32>());
            let what = if stage.is_last() { "RUN COMPLETE" } else { "FIGHT WON" };
            (true, [what.into(), format!("{left} of your armor is left")])
        }
        Outcome::Lost => (false, ["RUN OVER".into(), won(stage.number)]),
    })
}

pub fn won(fights: u16) -> String {
    match fights {
        0 => "You didn't get through the first fight".into(),
        1 => "You got through one fight".into(),
        fights => format!("You got through {fights} fights"),
    }
}

/// A share of the armor. Whoever still stands has at least some of it.
pub fn share(armor: f32) -> String {
    format!("{:.0} %", (armor * 100.0).clamp(1.0, 100.0))
}

/// What something to pick up is called, and what it does.
pub fn upgrade(upgrade: Upgrade) -> [&'static str; 2] {
    match upgrade {
        Upgrade::Remora => ["Remora", "Every cut of your blade gives you a little armor back."],
        Upgrade::Moray => ["Moray", "Your shots hit much harder from close by, and weaker from far off."],
        Upgrade::Archerfish => ["Archerfish", "Your shots hit much harder from far off, and weaker from close by."],
        Upgrade::PistolShrimp => ["Pistol Shrimp", "Jumping off bursts the air around you and hurts whoever is near."],
        Upgrade::Firetail => ["Firetail", "The flame of your engines reaches almost twice as far, and burns what you fly past."],
        Upgrade::Hammerhead => ["Hammerhead", "Ram anybody. It costs you nothing and hurts them more than twice as much."],
        Upgrade::DepthCharge => ["Depth Charge", "Whatever you destroy or stagger blows up, and takes its neighbors along."],
        Upgrade::ColdBlood => ["Cold Blood", "Every shot that just misses you loads your guns and fills your energy."],
        Upgrade::Breaker => ["Breaker", "Come down hard, and the ground breaks under whoever is near."],
        Upgrade::SecondWind => ["Second Wind", "Get up again the first time you go down. Once in the whole run."],
        Upgrade::Cornered => ["Cornered", "With little armor left, all your guns load twice as fast."],
        Upgrade::Slipstream => ["Slipstream", "For a moment after every dash, your shots hit half as hard again."],
        Upgrade::MirrorScales => ["Mirror Scales", "A shot that you parry flies back at whoever fired it."],
        Upgrade::Frenzy => ["Frenzy", "Destroy or stagger somebody, and all your guns are loaded and your energy is full."],
        Upgrade::Husk => ["Husk", "Go unhurt for nine seconds, and the next hit does nothing."],
        Upgrade::Floodtide => {
            ["Floodtide core", "Your core now gives you endless energy for eight seconds, and makes you faster."]
        }
        Upgrade::Broadside => ["Broadside core", "Your core now loads every gun you carry and fires them all at once."],
        Upgrade::Molt => ["Molt core", "Your core now throws your outer armor at everybody around you."],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Fight, Sim};
    use bevy::prelude::default;
    use mech_sim::{Carried, Level};

    #[test]
    fn every_card_has_room_for_what_it_says_and_no_two_say_the_same() {
        let all = Upgrade::ALL.map(upgrade);
        for (at, [name, about]) in all.iter().enumerate() {
            assert!(name.len() <= 16 && (30..=92).contains(&about.len()), "{name}: {}", about.len());
            assert!(all[..at].iter().all(|[other, same]| other != name && same != about), "{name}");
        }
    }

    #[test]
    fn a_fight_says_how_far_it_is_and_how_it_ended() {
        let mut stages = (0..40).flat_map(|seed| (0..LAP).map(move |number| (seed, number)));
        let mut find = |wanted: Trial| {
            let stage = |(seed, number)| RunStage { number, ..RunStage::first(seed, Level::Normal) };
            stages.by_ref().map(stage).find(|stage| stage.trial() == wanted).unwrap()
        };
        let sim = |stage: RunStage| Sim::new(stage.place(), Fight::Run(stage), default(), &[default(); 2]);
        let stage = find(Trial::Swarm);
        let mut swarm = sim(stage);
        let (left, all) = swarm.world.swarm().unwrap();
        assert_eq!((left, tally(&swarm.world, stage)), (all, format!("FIGHT {} OF 9    {all} LEFT", stage.number + 1)));
        assert_eq!(verdict(&swarm.world), None);
        swarm.world.survival.as_mut().unwrap().outcome = Some(Outcome::Lost);
        assert_eq!(verdict(&swarm.world).unwrap().1[0], "RUN OVER");
        let stage = find(Trial::Holdout);
        assert!(tally(&sim(stage).world, stage).contains("HOLD OUT  1:"));
        let stage = find(Trial::Pair);
        assert!(tally(&sim(stage).world, stage).ends_with("2 LEFT"));
        let beyond = RunStage { number: LAP + 2, carried: Carried::default(), ..stage };
        assert_eq!(number(beyond), "Fight 12");
    }
}
