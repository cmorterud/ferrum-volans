//! Everything that is said over the radio, mission by mission in the campaign's order. A mission's own file says when.
//!
//! The story: the war is over and every war machine has been ordered to stand down. Eight pilots refuse. The Registrar
//! keeps the list of their names, and the player flies the last mech that is still allowed to fight. One name is not
//! on the list until the end: the player's.
//!
//! Before another line goes in: it is read in one glance by somebody who is flying, so it has two short sentences at
//! most. It never explains a key or repeats an order, both of which are on the screen. People under pressure say less than they mean.
//! Nothing in here is from another game or a show.
//!
//! How they speak:
//! - The Registrar is exact, dry and tired, counts everything, and cares more than they let on.
//! - Marrow is blunt, likes a good fight and whoever gives them one, and can't sleep in peacetime.
//! - Odile Tarn is polite from very far away.
//! - Old Patience has all the time in the world and calls everybody young.
//! - Merrin Gale laughs at whoever has to stand on something.
//! - Penitent confesses, and asks for nothing.
//! - Anneke Twice says what you did, and does it better.
//! - Volans is courteous, and means to be the last.
//! - Marshal gives orders, keeps to the rules of war, and was never told that it is over. Neither were Verdict and
//!   Vigil, who can only be hunted, and Cinder. None of the four is one of the eight.
//! - Cinder is young, tired and cold, does as told, and has begun to wonder who it is that tells.

use super::{Line, Voice};
use mech_sim::Ace;

const fn registrar(says: &'static str) -> Line {
    Line { who: Voice::Registrar, says }
}

const fn bellwether(says: &'static str) -> Line {
    Line { who: Voice::Bellwether, says }
}

const fn rival(ace: Ace, says: &'static str) -> Line {
    Line { who: Voice::Rival(ace), says }
}

const fn friend(ace: Ace, says: &'static str) -> Line {
    Line { who: Voice::Friend(ace), says }
}

const fn line(says: &'static str) -> Line {
    Line { who: Voice::Line, says }
}

/// The drop from orbit, onto a base that is asleep.
pub mod freefall {
    use super::*;
    const MARROW: Ace = Ace::Marrow;

    /// Locked in the shell, in the dark.
    pub const FALLING: &[Line] = &[
        registrar("The war ended nine days ago. Eight pilots have not stopped."),
        registrar("You are the last one with permission. Use it well."),
    ];
    pub const FLAK: &[Line] = &[registrar("Someone down there is awake after all.")];
    /// Out of the shell and down.
    pub const DOWN: &[Line] = &[registrar("Parked mechs, and nobody in them yet. Keep it that way.")];
    /// The lights of the base come on.
    pub const ALARM: &[Line] = &[registrar("There go the lights. They know.")];
    /// The carrier starts its engines. What to do about it has to be clear to somebody who plays for the first time.
    pub const CARRIER: &[Line] = &[registrar("The carrier wants to leave. It can't without its engines.")];
    pub const MARROW_LANDS: &[Line] = &[rival(MARROW, "So you're the one they kept. Show me why.")];
    /// At half armor, where they stop playing.
    pub const MARROW_TURNS: &[Line] = &[rival(MARROW, "There you are. Now I'm awake too.")];
    /// A while after that, on the way out.
    pub const MARROW_LEAVES: &[Line] = &[
        rival(MARROW, "Good. Best night I've had since the peace."),
        registrar("That was Marrow. First name on the list, and not crossed out."),
    ];
    pub const WON: &[Line] = &[registrar("Forty mechs that nobody has to fight. I like that number.")];
}

/// Across the sea to a lighthouse that is a gun.
pub mod landfall {
    use super::*;
    const ODILE: Ace = Ace::Odile;

    pub const BEGINS: &[Line] = &[registrar("That light on the cape is a gun. Odile Tarn keeps it.")];
    /// Its beam has found the player on the water.
    pub const SEEN: &[Line] = &[rival(ODILE, "I see you. I have seen you for some time.")];
    /// Past the wall and among the generators.
    pub const INSIDE: &[Line] = &[registrar("You're in. It takes three generators to feed that light.")];
    pub const ONE_LEFT: &[Line] = &[rival(ODILE, "You are making my house dark.")];
    pub const THE_LIGHT: &[Line] =
        &[rival(ODILE, "My mother kept this light to bring ships in."), rival(ODILE, "I keep it to stop them.")];
    /// The light mechs that are left hold their fire from here on.
    pub const ODILE_COMES: &[Line] = &[rival(ODILE, "Hold your fire, all of you. This one is mine.")];
    pub const ODILE_BEATEN: &[Line] = &[rival(ODILE, "The coast is yours. I know longer distances than this.")];
    /// The lighthouse has come loose, and the player is next to it.
    pub const IT_FALLS: &[Line] = &[registrar("There goes the light. Get out from under it.")];
    pub const WON: &[Line] = &[registrar("The light is out. Ships are asking me if it's safe. I said yes.")];
}

/// The fortress that walks to a city.
pub mod aftershock {
    use super::*;
    const PATIENCE: Ace = Ace::Patience;

    pub const BEGINS: &[Line] = &[
        registrar("That fortress was told to stop. Old Patience sent the order back, with corrections."),
        registrar("There is a city in its way."),
    ];
    pub const FIRST_LEG: &[Line] = &[registrar("It felt that.")];
    /// It stops for the player.
    pub const IT_TURNS: &[Line] = &[registrar("It's turning round. I think you have been noticed.")];
    pub const LAST_LEG: &[Line] = &[registrar("One more leg and it can't walk any further.")];
    pub const ON_TOP: &[Line] = &[rival(PATIENCE, "Up here already? Sit down, young one. Nobody is going anywhere.")];
    pub const THE_HATCH: &[Line] = &[rival(PATIENCE, "I have kept this door for thirty years. Knock properly.")];
    pub const PATIENCE_BEATEN: &[Line] =
        &[rival(PATIENCE, "Well. That was worth waiting for."), registrar("Old Patience, stood down. One line through.")];
    pub const FURNACE: &[Line] = &[registrar("That is its heart. The crew left when you got in. I counted them.")];
    pub const GET_OUT: &[Line] = &[registrar("Everything in there is about to be out here. Run.")];
    pub const WON: &[Line] = &[registrar("The city wants to know who that was. I said I'd look it up.")];
}

/// The rocket that has to get away.
pub mod liftoff {
    use super::*;
    const MERRIN: Ace = Ace::Merrin;

    pub const BEGINS: &[Line] = &[
        registrar("There is a fortress in orbit with a switch in it."),
        registrar("Everyone who can switch it off is on this rocket. Keep it standing."),
    ];
    pub const THANKS: &[Line] = &[bellwether("Bellwether here. We can see all of it from the window. So, thank you.")];
    /// The siege guns.
    pub const SIEGE: &[Line] = &[registrar("Those guns aren't aiming at you. That is worse.")];
    /// A beam from space comes for the rocket. What aims it hangs still over the desert.
    pub const SPOTTER: &[Line] = &[registrar("That beam is blind. Somebody down here is pointing for it.")];
    pub const STILL_POINTING: &[Line] = &[registrar("Look for whoever is holding still.")];
    pub const LIGHTS: &[Line] = &[bellwether("Engines are lit. We'd wait for you, but it isn't up to us.")];
    /// It leaves without the player.
    pub const LEFT_BEHIND: &[Line] = &[bellwether("We're going. We can't hold it. Sorry!"), registrar("Go and get it.")];
    pub const ABOARD: &[Line] = &[bellwether("Something heavy just landed on us. Please be you.")];
    pub const BOOSTERS: &[Line] = &[bellwether("Boosters go in a moment. Don't be on them.")];
    pub const GUNSHIPS: &[Line] = &[bellwether("Four gunships. One of us just asked if they're friendly.")];
    pub const SPACE: &[Line] = &[registrar("One ship in your way. A rocket can't go round.")];
    pub const MERRIN_COMES: &[Line] = &[rival(MERRIN, "You climb like someone carrying furniture.")];
    pub const MERRIN_HURT: &[Line] = &[rival(MERRIN, "Oh, you're enjoying this. Good. So am I.")];
    pub const MERRIN_BEATEN: &[Line] = &[rival(MERRIN, "Fine. I'll come down. I won't like it.")];
    pub const WON: &[Line] = &[bellwether("We're through. Twelve aboard, all talking at once.")];
}

/// The colony whose wall breaks.
pub mod blowout {
    use super::*;
    const PENITENT: Ace = Ace::Penitent;

    pub const QUIET: &[Line] =
        &[registrar("Penitent walked down this street an hour ago."), registrar("People live here. Walk, if you can.")];
    pub const THE_WALL: &[Line] = &[registrar("That was the end wall. The whole city is leaving through it.")];
    pub const CABLES: &[Line] = &[registrar("The doors want to close. Something is holding them open.")];
    pub const TWO_CUT: &[Line] = &[registrar("They're moving. Eight thousand people just felt that.")];
    pub const PENITENT_COMES: &[Line] = &[rival(PENITENT, "I broke the wall. I will not tell you it was an order.")];
    /// The sword comes out.
    pub const DRAWS: &[Line] = &[rival(PENITENT, "I swore I would not draw it again. So. That too.")];
    pub const TOWER_LOOSE: &[Line] = &[registrar("That building is going your way. You could go with it.")];
    pub const RAMS: &[Line] = &[registrar("Only the rams are left. After that the doors do the rest.")];
    pub const PENITENT_BEATEN: &[Line] = &[rival(PENITENT, "Write it down, Registrar. All of it.")];
    pub const WON: &[Line] = &[registrar("The doors are shut. I can hear people shouting, so there is air.")];
}

/// The duel in a burning ship.
pub mod flashover {
    use super::*;
    const MARROW: Ace = Ace::Marrow;

    pub const BEGINS: &[Line] = &[rival(MARROW, "Blades only. There are people behind that glass.")];
    pub const WHY: &[Line] = &[registrar("The crew are still getting out. Keep Marrow busy.")];
    /// The first hall is finished.
    pub const COME_ON: &[Line] = &[rival(MARROW, "This room's done. Come on.")];
    pub const SLEEPLESS: &[Line] = &[rival(MARROW, "All this peace. I haven't slept once.")];
    pub const SECOND_HALL_GOES: &[Line] = &[registrar("Two lifts away. One is stuck. They are climbing.")];
    pub const YOU_TOO: &[Line] = &[rival(MARROW, "What will you do, after? You don't know either.")];
    pub const LAST_HALL: &[Line] = &[registrar("Everyone is off that ship but the two of you.")];
    /// The last hall opens to space.
    pub const OPENS: &[Line] = &[rival(MARROW, "There. That's a better view.")];
    /// To the last cut.
    pub const LOSES_AN_ARM: &[Line] = &[rival(MARROW, "Keep it. I've got another.")];
    pub const WON: &[Line] =
        &[registrar("Marrow held that fight until the last pod was away."), registrar("I have no column for that.")];
}

/// The station's arm, which has to come off.
pub mod breakaway {
    use super::*;
    const ANNEKE: Ace = Ace::Anneke;

    pub const BEGINS: &[Line] = &[
        registrar("The yard at the end of this arm still builds mechs. Take the arm off."),
        registrar("It is empty. I had them count twice."),
    ];
    pub const ANNEKE_SEES: &[Line] = &[rival(ANNEKE, "You cut. I'll keep up.")];
    pub const NECK: &[Line] = &[rival(ANNEKE, "Over the edge, along the side, and under. I have it now.")];
    pub const ADRIFT: &[Line] = &[registrar("The arm is off. That's four kilometers of it, and you're standing on it.")];
    pub const BOTH: &[Line] = &[rival(ANNEKE, "They told us both to stand down. And here we both are.")];
    /// The piece with both of them on it turns over.
    pub const ROLLS: &[Line] = &[rival(ANNEKE, "The sky went first. Now us.")];
    pub const HURT: &[Line] = &[rival(ANNEKE, "I only do what you do. Do something better.")];
    pub const WON: &[Line] =
        &[rival(ANNEKE, "You stop first. Then I'll know how."), registrar("Anneke Twice, stood down. I wrote it once.")];
}

/// Among the dead ships, toward a cannon.
pub mod umbra {
    use super::*;
    const ODILE: Ace = Ace::Odile;

    pub const BEGINS: &[Line] = &[registrar("The war ended here. Nobody came to tidy up.")];
    /// The first shot has cut the escort apart.
    pub const FIRST_SHOT: &[Line] = &[registrar("It burns whatever it can see. Stay behind something large.")];
    /// Light mechs come out of a wreck, into the line of their own cannon.
    pub const CROSSFIRE: &[Line] = &[registrar("That gun doesn't ask whose side they're on. Let it work.")];
    pub const ODILE_COMES: &[Line] = &[rival(ODILE, "I told you there were longer distances.")];
    pub const ODILE_HURT: &[Line] = &[rival(ODILE, "It was quiet out here. Nobody ever came this close.")];
    pub const ODILE_BEATEN: &[Line] =
        &[rival(ODILE, "Enough. Somebody else can keep the lights."), registrar("Odile Tarn, stood down.")];
    pub const BARREL: &[Line] = &[registrar("The way in is the way the shot comes out. Mind the time.")];
    pub const THE_SEAT: &[Line] = &[registrar("That is Volans' fleet, leaving. You have one shot. So did they.")];
    pub const WON: &[Line] = &[registrar("I saw that from my desk.")];
}

/// The fortress that falls.
pub mod perigee {
    use super::*;
    const VOLANS: Ace = Ace::Volans;

    pub const BEGINS: &[Line] = &[
        bellwether("We found the switch. Volans cut the wires behind it."),
        registrar("So it is coming down, on people. Break its drives."),
    ];
    pub const HALL: &[Line] = &[registrar("Through the middle. There is no time to go round.")];
    pub const DRIVES: &[Line] = &[bellwether("Those drives push it down. Without them it breaks up, up here.")];
    pub const VOLANS_COMES: &[Line] = &[rival(VOLANS, "They ended a war with a signature. I shall end it properly.")];
    pub const VOLANS_HURT: &[Line] = &[rival(VOLANS, "One pilot left, and nobody to fight. That is peace.")];
    pub const VOLANS_LEAVES: &[Line] = &[rival(VOLANS, "Then it will be the two of us. Do not be late.")];
    /// It comes apart, and the head falls on alone.
    pub const BREAKS_UP: &[Line] = &[registrar("One piece is still whole. It would be the heavy one.")];
    pub const TURN_ROUND: &[Line] = &[registrar("Four million people are looking up. Take the time you need.")];
    pub const WON: &[Line] = &[registrar("It is raining iron, all of it into the sea. Thank you.")];
}

/// The last stand under the cable.
pub mod rearguard {
    use super::*;
    const MARROW: Ace = Ace::Marrow;
    const MARSHAL: Ace = Ace::Marshal;

    pub const BEGINS: &[Line] = &[
        registrar("Everyone behind you is waiting for a lift. Give them time."),
        line("Front row's yours, pilot. We'll try to keep up."),
    ];
    pub const SURGE: &[Line] = &[line("Tide's coming. Keep them on the flats!")];
    /// Three machines wade in, and everybody else goes back.
    pub const FIRST_POINT_LOST: &[Line] = &[line("We're falling back. Save us a place.")];
    /// The siege guns have a tower and a bridge over them.
    pub const TOWER: &[Line] = &[line("Big guns, in cover. Make it fall on them.")];
    /// Full mechs break the line.
    pub const LOSING: &[Line] = &[registrar("I have nothing left to send. I'm sorry.")];
    /// Whoever leads them has said who they are by then.
    pub const MARSHAL_COMES: &[Line] = &[rival(MARSHAL, "Well held. Lay them down, and nobody will follow you.")];
    pub const MARSHAL_BEATEN: &[Line] = &[
        rival(MARSHAL, "All columns, about turn. In good order."),
        registrar("Marshal isn't on my list. I don't think anyone told them it was over."),
    ];
    /// Once their name is off the screen, and what they always say with it.
    pub const ONE_ARM: &[Line] = &[friend(MARROW, "One arm. Still my good one.")];
    pub const LAST_LIFT: &[Line] = &[line("Last lift's loading. There's a space on it. It's yours.")];
    pub const WON: &[Line] =
        &[friend(MARROW, "Go on up. Put me down as stood down."), registrar("Marrow, stood down. I'm glad to write that one.")];
    /// On the way up.
    pub const THE_LIFT: &[Line] = &[registrar("One name left. It is waiting for you at the top.")];
}

/// A city in the snow, beside the story, and the bunker that nobody switched off.
pub mod whiteout {
    use super::*;
    const CINDER: Ace = Ace::Cinder;

    /// On their way out from under the snow.
    pub const BEGINS: &[Line] = &[registrar("Hearthside is freezing. Its heat goes up this street and never comes back.")];
    /// Past the first of those who were left here.
    pub const THEY_SLEEP: &[Line] = &[registrar("There are mechs under those drifts. Nobody told me they were here.")];
    pub const THE_HEAT: &[Line] = &[registrar("So that is what the storm is made of. Somebody is burning a city.")];
    /// All of them get up at once.
    pub const SQUARE: &[Line] = &[registrar("They all woke at once. That was an order, and it wasn't mine.")];
    pub const CINDER_COMES: &[Line] = &[rival(CINDER, "Hold the street. That's all it ever says.")];
    pub const CINDER_LEAVES: &[Line] = &[
        rival(CINDER, "I never asked who gives the orders. You ask them."),
        registrar("Cinder thinks there is still a war. So does whoever they listen to."),
    ];
    /// The snow comes down on both sides.
    pub const THE_RUN: &[Line] = &[registrar("The roofs are letting go. Keep moving.")];
    pub const THE_ICEHOUSE: &[Line] = &[registrar("A command bunker, and nobody in it. We forgot to switch it off.")];
    /// Each of the first two that sat.
    pub const ONE: &[Line] = &[registrar("It felt that. It is taking a breath.")];
    pub const TWO: &[Line] = &[registrar("Now it is looking for you. I take that as a good sign.")];
    pub const WON: &[Line] = &[
        friend(CINDER, "It stopped talking. What do I do now?"),
        registrar("Go inside, Cinder. It's over. They have the heating on."),
    ];
}

/// A harbour on the floor of a sea, beside the story, and the last boat that still hunts over it.
pub mod slackwater {
    use super::*;
    const VIGIL: Ace = Ace::Vigil;

    /// On the way down, as the lamps come on.
    pub const BEGINS: &[Line] = &[registrar("Keelrest, a thousand metres down. Somebody has left the lamps on.")];
    pub const THE_ROAD: &[Line] = &[registrar("Follow the lamps in. Mind what hangs over the road.")];
    /// It goes by right overhead.
    pub const SHE_PASSES: &[Line] = &[registrar("That is the Coelacanth. I have her down as lost with all hands.")];
    pub const VIGIL_COMES: &[Line] = &[rival(VIGIL, "You came by the road. Then you must be my relief.")];
    pub const VIGIL_LEAVES: &[Line] = &[
        rival(VIGIL, "The harbour is yours. She isn't. She never comes when I call."),
        registrar("There is nobody aboard her. There is only the last thing she was told."),
    ];
    pub const THE_MINES: &[Line] = &[registrar("She sank half a fleet with those. Let one go as she passes over it.")];
    /// Torpedoes, for the first time.
    pub const HEARD: &[Line] = &[registrar("She calls out, and listens for what answers. Put rock between you.")];
    pub const ONE: &[Line] = &[registrar("All her lamps are out. She is still there. Watch the water.")];
    pub const TWO: &[Line] = &[registrar("She has stopped hiding. I think she is coming for you.")];
    pub const SHE_GOES: &[Line] = &[friend(VIGIL, "She's going home. Then my watch is over.")];
    /// Everything lights up.
    pub const WON: &[Line] = &[registrar("So that is what it looks like down there when nobody is shooting.")];
}

/// Two mechs on their way down through the edge of the air.
pub mod last_light {
    use super::*;
    const VOLANS: Ace = Ace::Volans;

    pub const BEGINS: &[Line] = &[rival(VOLANS, "No armies, and no orders. At last.")];
    /// The first glow on the armor.
    pub const GLOWS: &[Line] = &[rival(VOLANS, "We are both falling. Either of us could stop.")];
    pub const HURT: &[Line] = &[rival(VOLANS, "You have read that list to its end, I hope.")];
    /// The heat takes the guns.
    pub const GUNS_BURN: &[Line] = &[rival(VOLANS, "There go the guns. That was the war. This is only us.")];
    pub const BLADES: &[Line] = &[registrar("I can see you both from the ground. So can everyone.")];
    pub const LAST_PASS: &[Line] = &[rival(VOLANS, "Once more, then. Properly.")];
    pub const VOLANS_BEATEN: &[Line] = &[rival(VOLANS, "One pilot ends this war. I had hoped it would be me.")];
    /// The fire is over and it is quiet.
    pub const LAST_NAME: &[Line] = &[
        registrar("Volans, stood down. That was the last of them."),
        registrar("There is one more name. I have known it since the first day."),
        registrar("It's yours. Pilot, the war is over. Stand down."),
    ];
    pub const POWERS_DOWN: &[Line] = &[registrar("Thank you. I'm closing the book.")];
    pub const FLIES_ON: &[Line] = &[registrar("I seem to have lost your page. Fly safely.")];
}
