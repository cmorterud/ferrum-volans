//! The whole simulated state and its one operation: step.

use crate::aces::Rival;
use crate::arena::{Arena, Solid};
use crate::arrivals::Arrival;
use crate::beam::Beam;
use crate::blade::{Blade, Strike};
use crate::combat::Presses;
use crate::combat::{Projectile, Weapon};
use crate::commit::Commit;
use crate::contest::{Contest, News};
use crate::cores::CoreKind;
use crate::cover::Cover;
use crate::drones::Drone;
use crate::flares::Flare;
use crate::gale::{self, WreckKind};
use crate::giant::Giant;
use crate::grab;
use crate::great_shot;
use crate::greatsword::Stroke;
use crate::harpoon::Line;
use crate::holes::Ruins;
use crate::hunt::Hunt;
use crate::lanes::Ride;
use crate::level::Level;
use crate::loadout::{Loadout, Rig, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, per_tick};
use crate::mech::{Buttons, Input, Mech, Mount, Part};
use crate::mission::Mission;
use crate::moving::Moving;
use crate::parts::EMPTY;
use crate::practice::Target;
use crate::props::{Ground, PropKind, PropState};
use crate::rend;
use crate::salvo::Marked;
use crate::stand::{FRIEND, Stand};
use crate::survival::Survival;
use crate::troops::Battle;
use crate::tuning::Tuning;
use crate::units::Size;
use std::sync::Arc;

/// Something that happened during a step, for effects and sound. Never read by the simulation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Which mech, by its place in [`World::mechs`], or something else that can be shot at, by [`World::unit`].
    pub mech: usize,
    pub kind: EventKind,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Jumped,
    Landed {
        speed: Fp,
    },
    QuickBoost {
        direction: Vec2Fp,
    },
    /// A held dash threw itself round to go the other way.
    Reversed {
        direction: Vec3Fp,
    },
    /// A launch, with how full the charge was.
    Afterburner {
        charge: Fp,
    },
    /// That launch was let go just as its charge was full. It comes right after it.
    WellTimed,
    /// It cut its engines at speed, to glide.
    EnginesCut,
    /// It burst straight up. From the ground that comes right after the jump.
    Vaulted,
    /// Its engines are now hot enough to push harder.
    RunsHot,
    /// An afterburner ended against something, losing this much speed.
    HitWall {
        speed: Fp,
    },
    Burnout,
    Recovered,
    /// This mech finished a lock on another.
    LockedOn {
        target: usize,
    },
    /// This mech's laser cannon began to glow, and fires when it is done.
    CannonWindup,
    /// This mech's plasma began to gather, and goes off when it is done.
    PlasmaWindup,
    /// This mech's beam cannon began to charge.
    BeamCharging,
    /// And now it burns. Where it goes is in [`World::beams`] from now until it stops.
    BeamFired,
    /// One of its drones left the shoulders, and one of them was brought down or is spent.
    Released {
        at: Vec3Fp,
    },
    DroneDown {
        at: Vec3Fp,
    },
    /// Its shield took a shot. `id` is 0 for what was never in flight.
    Swallowed {
        id: u32,
        at: Vec3Fp,
    },
    /// A shield of its has stopped a shot on its way there, or most of it: what it was, whose, where and which way it went. `id` as
    /// above.
    Fended {
        id: u32,
        weapon: Weapon,
        by: usize,
        at: Vec3Fp,
        way: Vec3Fp,
    },
    /// Its shield was raised only a moment before this struck it, and took all of it for nothing. `id` as above.
    Stopped {
        id: u32,
        at: Vec3Fp,
    },
    /// Its shield has taken too much, and is gone for a while.
    ShieldBroken {
        mount: u8,
    },
    /// This mech's core is full.
    CoreReady,
    /// It spent its core, and what that did for a while is over.
    Core {
        kind: CoreKind,
    },
    CoreSpent,
    /// This mech's rail gun drove a slug along this line, through everything on it.
    Pierced {
        id: u32,
        from: Vec3Fp,
        to: Vec3Fp,
    },
    /// The wreck of this light mech went up, and took whoever of its side stood this near.
    WreckBurst {
        at: Vec3Fp,
        reach: Fp,
    },
    /// A rifle's beam went from here to there, through everybody in between. `sharp` if it was held steady.
    Needled {
        id: u32,
        from: Vec3Fp,
        to: Vec3Fp,
        sharp: bool,
    },
    /// It is braced for the gun in both its hands, and that is the better for it from now on.
    Braced,
    /// No more goes into its cannon.
    Brimming,
    /// The weapon at this mount began to glow, and goes off when it is done.
    Primed {
        mount: u8,
    },
    /// One leap of this mech's lightning. `lands` is false if it only found the ground.
    Arced {
        from: Vec3Fp,
        to: Vec3Fp,
        lands: bool,
    },
    /// This mech threw a shell high up, which will fall on this place: the newest of [`World::marked`].
    Lobbed {
        mount: u8,
        at: Vec3Fp,
    },
    /// This mech began to stow its guns and open its armor, and then its blade lit up.
    BladeDrawn,
    BladeLit,
    /// The blade went out, because it was put away or got too hot, and then the guns were back.
    BladeOut {
        overheated: bool,
    },
    BladeStowed,
    /// It winds up for a strike, and then the blade comes down.
    BladeRaised {
        strike: Strike,
    },
    BladeSwung {
        strike: Strike,
    },
    /// This mech's blade caught another's strike at this place, and both slid back.
    Blocked {
        by: usize,
        at: Vec3Fp,
    },
    /// This mech holds its blade up to parry.
    ParryRaised,
    /// This mech threw another's strike aside, and whoever struck reels.
    Parried {
        by: usize,
        at: Vec3Fp,
    },
    /// This mech's blade was in the way of a shot, which is gone.
    ShotParried {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
    },
    /// Its blade got too hot from that, and for a moment nothing is in the way of the next strike.
    GuardBroken {
        by: usize,
    },
    /// This mech's blade met another's at this place, and both were thrown back.
    Clash {
        with: usize,
        at: Vec3Fp,
    },
    /// This mech began to throw its flares.
    Flares,
    /// The halves of this mech's shield began to come together, or to swing apart.
    Shield {
        shut: bool,
    },
    /// This mech's visor dropped, or was thrown up again.
    Visor {
        down: bool,
    },
    /// The gates in this mech's torso began to open, or to close.
    Gates {
        open: bool,
    },
    /// This mech fired. The projectile is in [`World::projectiles`] under this id from now until
    /// a `Hit` or `Burst` names it.
    Launched {
        id: u32,
        weapon: Weapon,
        /// Which of its weapons, by [`Slot::mount`].
        mount: u8,
        at: Vec3Fp,
        direction: Vec3Fp,
    },
    /// This mech let go of the springs of its hammers, and leaps.
    Leapt {
        direction: Vec3Fp,
    },
    /// The sword that this mech had raised is on its way, and its mech with it.
    Lunges {
        stroke: Stroke,
        direction: Vec3Fp,
    },
    /// And now it has struck whatever was within reach of the middle of its mech.
    Reaped {
        stroke: Stroke,
        at: Vec3Fp,
        direction: Vec3Fp,
        reach: Fp,
    },
    /// The twin beam at `mount` begins to burn. Both together tell of themselves as [`EventKind::BeamFired`].
    TwinFired {
        mount: u8,
    },
    /// The seals on this mech's sword burst, and then it has drawn it.
    SealsBroke,
    SwordDrawn,
    /// One of its cables struck a foe there, or a shot in the air.
    Stung {
        to: Vec3Fp,
        foe: bool,
    },
    /// Its harpoon is stuck there, in a foe or in something solid.
    Hooked {
        at: Vec3Fp,
        foe: bool,
    },
    /// And now it isn't: it was torn out of whoever it was in, or the line is just gone.
    LineGone {
        at: Vec3Fp,
        torn: bool,
    },
    /// Its lamp left the boom, and burst.
    LampSent {
        at: Vec3Fp,
    },
    LampBurst {
        at: Vec3Fp,
    },
    /// Its hammers went off, and the air burst this far in front of them.
    Hammered {
        at: Vec3Fp,
        direction: Vec3Fp,
        reach: Fp,
    },
    /// This mech was struck by a projectile, which is gone, or burnt by a beam.
    Hit {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
        part: Part,
        damage: Fp,
        by: usize,
    },
    /// This mech's projectile ended on a wall or the ground, or in the air at the end of its flight.
    Burst {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
    },
    /// This mech was caught by a burst that didn't strike it.
    Blasted {
        damage: Fp,
        by: usize,
    },
    /// This mech is in the flame of another's engines. It comes several times a second.
    Singed {
        damage: Fp,
        by: usize,
    },
    /// Lightning struck this mech, which had sunk into a storm, and threw it back up.
    Struck {
        damage: Fp,
    },
    /// This mech fell behind the rocket it was on, into the exhaust, and was thrown back up.
    Backwash {
        damage: Fp,
    },
    /// The engines of the rocket that all of it is about burn.
    Ignited,
    /// It got away from the player, and throttles back for them. It does that once.
    HeldBack,
    /// This mech stood in the water when a surge went by.
    Shocked {
        damage: Fp,
    },
    /// Something of somebody else's only just missed this mech, which was moving, and went by here. `close` is 1 for
    /// what grazed the armor, down to 0.
    NearMiss {
        at: Vec3Fp,
        way: Vec3Fp,
        close: Fp,
    },
    /// This mech's nerve is full.
    NerveFull,
    /// It spends that: in a moment its spears leave.
    Reprisal,
    /// Its pilot has begun to decide on a move, and then it sets off. Nothing can change it any more.
    Poised,
    Committed {
        way: Vec3Fp,
    },
    /// This mech ran into another, or into a light one, at this speed.
    Rammed {
        other: usize,
        at: Vec3Fp,
        speed: Fp,
    },
    /// This mech got hold of another here, and takes it along.
    Grabbed {
        other: usize,
        at: Vec3Fp,
    },
    /// A dash took this mech out of the way of somebody who would have got hold of it.
    Slipped {
        by: usize,
    },
    /// Whoever this mech holds, or threw, went through something here. A building is `heavy`.
    Smashed {
        other: usize,
        at: Vec3Fp,
        way: Vec3Fp,
        heavy: bool,
    },
    /// Or against something that didn't give way, or into somebody else, or it was somebody else they were thrown at.
    Crashed {
        other: usize,
        at: Vec3Fp,
        way: Vec3Fp,
    },
    /// This mech threw whoever it held.
    Threw {
        other: usize,
        way: Vec3Fp,
    },
    /// This mech is held, and tried to get out at the wrong time.
    Strained,
    /// It broke free.
    BrokeFree {
        from: usize,
    },
    /// On a run, the husk of this mech took a hit, and is gone.
    Shed {
        at: Vec3Fp,
    },
    /// It was thrown, and is in control again.
    Righted,
    /// What only the snowed-in city has, and its bunker.
    InTheStorm(crate::whiteout::Blizzard),
    /// Something about what a battle is fought over.
    Goals(News),
    /// What only the harbour on the floor of the sea has, and its submarine.
    InTheDeep(crate::deep::Undersea),
    /// This mech and another flew at each other, and here they are locked.
    HeadOn {
        with: usize,
        at: Vec3Fp,
    },
    /// This mech has used the one press that it has for that.
    Shoved,
    /// It had the better moment, and smashed through the other one.
    SmashedThrough {
        other: usize,
        at: Vec3Fp,
        way: Vec3Fp,
    },
    /// Neither had, and both are blown apart.
    BlownApart {
        from: usize,
        at: Vec3Fp,
    },
    Staggered,
    /// An arm of this mech was torn off, and the gun in it, by something that went this way.
    LostArm {
        left: bool,
        way: Vec3Fp,
    },
    Destroyed {
        by: usize,
    },
    /// This mech is an ace's. It took what would have destroyed another, and gets away instead.
    Withdrew {
        by: usize,
    },
    /// Half of the armor of this mech is gone. It is a rival's, who fights in another way from now on.
    Turned,
    /// And this one of a rival who was beaten sets off, a while after that.
    TakesOff,
    /// In a hunt, a rival gets up again whom losing all of their armor didn't stop.
    Rises,
    /// In a hunt, whoever flies this mech lit a lamp, and is gone from where they were.
    LampLit {
        at: Vec3Fp,
        from: Vec3Fp,
    },
    /// It went out, either because somebody came up to it or because they found who hung it up.
    LampOut {
        at: Vec3Fp,
        found: bool,
    },
    Respawned,
    /// This mech did what a mission asked for: the goal of this number.
    GoalReached {
        goal: usize,
    },
    /// The great leaf of a gate came down behind this mech.
    GateFell,
    /// This dynamo begins to gather, and strikes at whoever is near it.
    DynamoGathers,
    DynamoStrikes,
    /// The tanks that fed its afterburner fell off this mech.
    TanksDropped,
    /// This section of the place broke away, by its place in [`World::sections`].
    BrokeAway {
        section: usize,
    },
    /// This hall of a burning ship has had enough: its gate blows open and the fire comes, by its place in
    /// [`crate::HALLS`].
    HallGoes {
        hall: usize,
    },
    /// The rival has kicked in what they cut out of a gate, and comes through it.
    KickedIn,
    /// The side of the last hall tears off.
    SideGoes,
    /// A girder of its roof or a plate of its deck begins to give way, and then it is down. They are counted as in
    /// [`crate::Blaze::loose`].
    GivesWay {
        loose: usize,
    },
    CameDown {
        loose: usize,
    },
    /// A girder came down on this mech.
    Crushed {
        damage: Fp,
    },
    /// Something broke through the wall of the place from outside.
    WallBroke,
    /// A tower comes down across the avenue, and later it strikes what holds the doors.
    TowerFalls,
    TowerStrikes {
        at: Vec3Fp,
    },
    /// The rival jumps, all the way onto it.
    Leaps,
    /// The doors over the hole have come closer, or have shut: where they stand, by its place in [`crate::GAPS`].
    DoorsClose {
        place: usize,
    },
    /// The air tore the top off a building or took a prop along. It is a wreck from now on: the one of this number.
    TornOff {
        top: usize,
        id: u32,
    },
    TornLoose {
        prop: usize,
        id: u32,
    },
    /// This wreck broke up here, on its `way`. This mech broke it, or nobody did.
    WreckBroke {
        id: u32,
        kind: WreckKind,
        at: Vec3Fp,
        way: Vec3Fp,
    },
    /// This one came down, because the air is still.
    WreckFell {
        id: u32,
        kind: WreckKind,
        at: Vec3Fp,
    },
    /// A wreck struck this mech.
    Slammed {
        damage: Fp,
        at: Vec3Fp,
    },
    /// A spar of the fortress that walks is lifted, or shot through at its joint.
    SparLifts {
        spar: usize,
    },
    SparBroke {
        spar: usize,
    },
    /// One that broke came down along the ground, from here to there.
    SparFell {
        from: Vec3Fp,
        to: Vec3Fp,
    },
    /// One came down here.
    Footfall {
        spar: usize,
        at: Vec3Fp,
    },
    /// Too many are gone, and it is about to go down. Then it does, onto this place.
    Groans,
    GiantDown {
        at: Vec3Fp,
    },
    /// It is about to heave, and does.
    HeaveComes,
    Heaves,
    /// Its furnace has taken as much as it does at a time, and shuts behind fire.
    FurnaceShuts,
    /// The main gun of the fortress turns on the player, burns, and digs up the ground here, or eats into a tower.
    MawOpens,
    MawFires,
    MawCarves {
        at: Vec3Fp,
        held: bool,
    },
    /// That threw this mech off it.
    ShakenOff,
    /// This mech's blade went into the metal of the station, along this line.
    BladeBites {
        seam: usize,
    },
    /// It is through all of it.
    CutThrough {
        seam: usize,
    },
    /// Nothing holds the station's arm any more.
    ArmParts,
    /// The cannon at the end of the dead fleet begins to gather its light, fires, and is done.
    GnomonGathers,
    GnomonFires,
    GnomonRests,
    /// Its light struck this wreck, which had this mech behind it.
    Shaded {
        wreck: usize,
    },
    /// A light mech was in its light.
    BurnedUp {
        at: Vec3Fp,
    },
    /// A wreck came apart, because it burned through.
    WreckGone {
        wreck: usize,
    },
    /// The player, who sits at that cannon now, lets it gather, and fires it. A ship is cut in two by that.
    SeatGathers,
    SeatFires,
    ShipCut {
        ship: usize,
        at: Vec3Fp,
    },
    /// A piece of that is about to go.
    PairStrains {
        pair: usize,
    },
    /// All of it went up.
    GiantBlew {
        at: Vec3Fp,
    },
    /// Something of a drop from orbit.
    OnTheDrop(crate::drop::Moment),
    /// A surge got into a crawler that had lost its mast.
    CrawlerBlew {
        crawler: usize,
        at: Vec3Fp,
    },
    /// This mech came down with both hammers in the ground.
    Slams {
        at: Vec3Fp,
    },
    /// This mech began to gather for the great shot, or fired it.
    GreatShotGathers,
    /// Its engines swing round and burn astern, to stay ahead of what falls.
    BurnsAstern,
    GreatShotFired,
    /// The front of the blast that ends a mission went over this mech and took it along.
    Engulfed,
    /// Hot metal or its fire burned this mech.
    Burned {
        damage: Fp,
    },
    /// This mech damaged a prop without breaking it. Weight on thin ice only counts at every quarter of
    /// the way.
    PropHit {
        prop: usize,
        at: Vec3Fp,
    },
    /// This mech broke a prop, by shooting it, running into it or setting off something near it.
    /// `at` is the middle of the prop and `way` the velocity of what broke it. If it was `cut`, the mech's blade went
    /// through it or through what it stood on, and it comes down in two pieces or as a whole.
    PropBroken {
        prop: usize,
        at: Vec3Fp,
        way: Vec3Fp,
        cut: bool,
    },
    /// This mech blasted a hole into a building. `way` is the way that it went in.
    WallBroken {
        hole: Solid,
        way: Vec3Fp,
    },
    /// So this part of a building has nothing to stand on, and comes down in so many ticks. It topples that way along
    /// the ground, or drops if there is none, down to the height `low`. If it `swings` it still hangs by the other end.
    WallFalls {
        block: Solid,
        way: Vec3Fp,
        swings: bool,
        low: Fp,
        takes: u16,
    },
    /// Half of what it takes to bring down one of [`Arena::landmarks`]: it leans now, the way it was hit.
    LandmarkCracks {
        landmark: usize,
    },
    /// That was the rest. It lands in so many ticks: see [`Ruins::toppling`].
    LandmarkFalls {
        landmark: usize,
        takes: u16,
    },
    /// It has landed, and lies where [`World::wear`] says.
    LandmarkFell {
        landmark: usize,
    },
    /// This mech went into a building here with its blade first, and came out of it again.
    BurstIn {
        at: Vec3Fp,
        way: Vec3Fp,
    },
    BurstOut {
        at: Vec3Fp,
        way: Vec3Fp,
    },
    /// It has landed, and crushed what was under it.
    WallFell {
        block: Solid,
        lies: Solid,
    },
}

/// Cloning copies everything that changes; the arena is shared.
#[derive(Clone, Debug)]
pub struct World {
    pub tick: u32,
    /// The game's own numbers, which are the default mech's. What another mech makes of them is in
    /// [`World::rig`].
    pub tuning: Tuning,
    pub arena: Arc<Arena>,
    pub mechs: Vec<Mech>,
    /// How well each of them is played, by [`World::level`]. Empty if nobody was given a level.
    pub(crate) levels: Vec<Level>,
    /// The levels that speed and reprisals pay some of them by, where that isn't how well they are played.
    pub(crate) rewards: Vec<Option<Level>>,
    /// Those of them with a person inside, whom a battle spares some of its fire: see [`World::cover`].
    pub(crate) covers: Vec<Cover>,
    /// The aces among them, if there are any. See [`World::cast`].
    pub(crate) rivals: Vec<Rival>,
    /// What is special about the duel with one of those. See [`World::hunt`].
    pub(crate) hunt: Option<Hunt>,
    /// The light mechs and how it stands, if this is a battle and not a duel.
    pub battle: Option<Battle>,
    /// What there is to fight over in it, if there is anything. See [`World::stake_out`].
    pub contest: Option<Contest>,
    /// How the mission is going, if this is one. It is a battle too.
    pub mission: Option<Mission>,
    /// What there is to practice on, if this is a range.
    pub practice: Option<Target>,
    /// Whether this is a duel of nothing but blades: see [`World::only_sabers`].
    pub sabers: bool,
    /// The fortress that walks, where there is one.
    pub giant: Option<Giant>,
    /// How a last stand goes, in the mission that is one.
    pub(crate) stand: Option<Stand>,
    /// How a fight of a survival run goes, if this is one. It is a battle too.
    pub survival: Option<Survival>,
    /// Nothing hurts the player for now: they watch something else, and can't see what comes at them.
    pub spared: bool,
    /// How each of the arena's props is doing, in the arena's order.
    pub props: Vec<PropState>,
    /// Whether shots blast holes into buildings, and what has become of those.
    pub ruins: Ruins,
    /// Everything in flight, oldest first.
    pub projectiles: Vec<Projectile>,
    /// Every flare that burns, oldest first.
    pub flares: Vec<Flare>,
    pub drones: Vec<Drone>,
    /// Where shells are about to fall, the soonest first.
    pub marked: Vec<Marked>,
    /// Every beam that burnt in the last step. Worked out anew each time, like `events`.
    pub beams: Vec<Beam>,
    /// Who is on the way into a mission. See [`World::arrivals`].
    pub(crate) arrivals: Vec<Arrival>,
    pub(crate) next_id: u32,
    /// Whether the ids begin anew with every tick: see [`World::steady_ids`].
    pub(crate) steady: bool,
    /// What each mech makes of `tuning`, worked out again at the start of every step.
    pub(crate) rigs: Vec<Rig>,
    /// What the last step did.
    pub events: Vec<Event>,
}

impl World {
    /// The default mech at each of the arena's first `mechs` spawns.
    pub fn new(arena: Arena, tuning: Tuning, mechs: usize) -> Self {
        Self::with_loadouts(arena, tuning, &vec![Loadout::default(); mechs])
    }

    /// One mech for each loadout, at the arena's spawns in order.
    pub fn with_loadouts(arena: Arena, tuning: Tuning, loadouts: &[Loadout]) -> Self {
        let spawns = arena.spawns.iter().zip(loadouts);
        let props = vec![PropState::default(); arena.props().len()];
        let mechs = spawns.map(|(&(at, yaw), &loadout)| Mech::with_loadout(at, yaw, &tuning, loadout)).collect();
        Self {
            tick: 0,
            tuning,
            arena: Arc::new(arena),
            mechs,
            levels: Vec::new(),
            rewards: Vec::new(),
            covers: Vec::new(),
            rivals: Vec::new(),
            hunt: None,
            battle: None,
            contest: None,
            mission: None,
            practice: None,
            sabers: false,
            giant: None,
            stand: None,
            survival: None,
            spared: false,
            props,
            ruins: Ruins::default(),
            projectiles: Vec::new(),
            flares: Vec::new(),
            drones: Vec::new(),
            marked: Vec::new(),
            beams: Vec::new(),
            arrivals: Vec::new(),
            next_id: 0,
            steady: false,
            rigs: Vec::new(),
            events: Vec::new(),
        }
    }

    /// This mech's own numbers, for its body and for each of its weapons.
    pub fn rig(&self, mech: usize) -> Rig {
        let mut rig = self.mechs[mech].rig(&self.tuning);
        self.upgrade(mech, &mut rig);
        self.arena.soaked(rig, &self.tuning)
    }

    /// This mech's own numbers for its body: its full armor, its energy, how fast it goes.
    pub fn tuning_of(&self, mech: usize) -> Tuning {
        self.rig(mech).body
    }

    /// Advances 1/60 s. `inputs` has one entry per mech, in order.
    pub fn step(&mut self, inputs: &[Input]) {
        assert_eq!(inputs.len(), self.mechs.len(), "one input per mech");
        self.events.clear();
        self.beams.clear();
        self.rigs.clear();
        for mech in 0..self.mechs.len() {
            let rig = self.rig(mech);
            self.rigs.push(rig);
        }
        if self.steady {
            self.next_id = self.next_id.max(self.tick << 7);
        }
        self.mind_landmarks();
        self.slow_the_rival();
        self.tire_who_never_lands();
        let shut_in = self.shut_in(inputs);
        let (steers, inputs) = (inputs.first().copied(), shut_in.as_deref().unwrap_or(inputs));
        let led = self.take_the_sticks(inputs);
        let inputs = led.as_deref().unwrap_or(inputs);
        let ordered = self.hold_to_it(inputs);
        let (raw, inputs) = (inputs, ordered.as_ref().map_or(inputs, |(own, _)| own));
        let before: Vec<Vec3Fp> = self.units().map(|(_, unit)| unit.position).collect();
        let pressed = |button| move |(mech, input): (&Mech, &Input)| input.buttons.has(button) && !mech.held.has(button);
        let switches: Vec<bool> = self.mechs.iter().zip(inputs).map(pressed(Buttons::SWITCH)).collect();
        let gates: Vec<bool> = self.mechs.iter().zip(inputs).map(pressed(Buttons::GATES)).collect();
        let cores: Vec<bool> = self.mechs.iter().zip(inputs).map(pressed(Buttons::CORE)).collect();
        let reprisals: Vec<bool> = match &ordered {
            Some((_, taps)) => taps.clone(),
            None => self.mechs.iter().zip(inputs).map(pressed(Buttons::REPRISAL)).collect(),
        };
        let blades: Vec<bool> = self.mechs.iter().zip(inputs).map(pressed(Buttons::BLADE)).collect();
        let grabs = self.before_grabs(inputs);
        self.begin_bursts();
        self.walk_on();
        self.roll_on();
        self.snow_on();
        self.dive_on();
        let swept = (!self.mechs.is_empty()).then(|| self.with_iced_engines(self.swept_along(inputs[0])));
        let stands = self.has_just_landed();
        let kept: Vec<_> = self.mechs.iter().map(rend::kept).collect();
        let (mut smashed, mut landed) = (Vec::new(), Vec::new());
        let through: Vec<Vec<Solid>> = (0..self.mechs.len()).map(|index| self.lets_through(index)).collect();
        let nearer = self.comes_nearer().zip(self.heart());
        let sunk = self.sunk_ground();
        for (index, (mech, &input)) in self.mechs.iter_mut().zip(inputs).enumerate() {
            if shut_in.is_some() && index == 0 {
                // It falls in its shell: see [`World::ride_down`].
            } else if mech.alive() && mech.grab.hangs() {
                // In somebody's hands, or thrown: see [`World::carry`].
                mech.hang_on(input);
            } else if mech.alive() && self.arrivals.iter().any(|arrival| arrival.unit == index) {
                // Still on the way here: see [`World::fly_them_in`].
                mech.read_buttons(input);
            } else if mech.alive() && mech.blade.still > 0 {
                // A blade just went in: both hang there for an instant, and what was pressed is acted on after it.
                mech.hang(input);
            } else if let Some(rip) = self.ruins.rips.iter_mut().find(|rip| usize::from(rip.by) == index && mech.alive()) {
                mech.rip_along(rip, input);
            } else if mech.alive() {
                self.arena
                    .vents
                    .iter()
                    .for_each(|vent| vent.lift(self.tick, mech.position, &mut mech.velocity, &mut mech.grounded));
                let input = match mech.stagger_ticks {
                    0 => input,
                    // Not even a dash gets out of this.
                    _ if mech.blade.thrown() => Input { buttons: Buttons::default(), ..input },
                    _ => staggered(input),
                };
                let input = swept.filter(|_| index == 0 && mech.stagger_ticks == 0).unwrap_or(input);
                let input = if stands && index == FRIEND { still(input) } else { input };
                let flow = self.giant.as_ref().map(|giant| giant.carry(index, &mut mech.position, &mut mech.velocity));
                let tower = self.mission.as_ref().and_then(|mission| mission.gale.as_ref()).map(|gale| &gale.tower);
                let rides = tower.and_then(|tower| tower.carry(index, &mut mech.position, &mut mech.velocity));
                let carried = self.stand.as_ref().map(|stand| stand.carry(&mut mech.position, &mut mech.velocity));
                let hunter = self.mission.as_ref().and_then(|mission| mission.deep.as_ref()).map(|deep| &deep.hunter);
                let carried = carried.or_else(|| hunter.map(|hunter| hunter.carry(&mut mech.position, &mut mech.velocity)));
                let mut ground = Ground::new(&self.arena, &mut self.props, &self.tuning, Size::MECH);
                ground.deck = self.giant.as_ref().and_then(|giant| giant.footing(mech.position));
                ground.deck = ground.deck.or_else(|| tower.and_then(|tower| tower.deck(mech.position)));
                ground.through = &through[index];
                ground.deck = ground.deck.or_else(|| self.stand.as_ref().and_then(|stand| stand.footing(mech.position)));
                ground.deck = ground.deck.or_else(|| hunter.and_then(|hunter| hunter.deck(mech.position)));
                ground.floor = sunk.unwrap_or(ground.floor);
                let rig = &self.rigs[index];
                let mut input = input;
                let braced = match nearer.filter(|_| index == 0) {
                    Some((speed, heart)) => {
                        let shot = &mut self.mission.as_mut().expect("there is one").shot;
                        let lit;
                        (input, lit) = great_shot::burn_astern(shot, mech, heart, input);
                        if lit {
                            self.events.push(Event { mech: 0, kind: EventKind::BurnsAstern });
                        }
                        great_shot::feed(mech, input, &rig.body);
                        mech.position.z += per_tick(speed);
                        Some(great_shot::burdened(&rig.body))
                    }
                    None if mech.grab.busy() => Some(grab::burdened(&rig.body, &self.tuning)),
                    None if mech.blade.blocks() => Some(mech.behind_a_block(&rig.body)),
                    None => mech.beam.is_some().then(|| rig.braced(mech.loadout.weapon(Slot::RightHand))),
                };
                let tuning = braced.as_ref().unwrap_or(&rig.body);
                if let Some(breach) = &self.arena.breach {
                    let (at, velocity) = (&mut mech.position, &mut mech.velocity);
                    breach.drag(self.tick, at, velocity, mech.grounded, &mut ground, tuning.step_height);
                }
                if let Some(gale) = self.mission.as_mut().and_then(|mission| mission.gale.as_mut()) {
                    let (step, share) = (tuning.step_height, gale::share(&self.tuning, mech.grounded, rig.lightness));
                    gale.carry(index, &mut mech.position, share, &mut ground, step, &self.tuning);
                }
                let ride = Ride::begin(&self.arena.lanes, mech.position, &mut mech.velocity);
                mech.step(input, tuning, &mut ground, |kind| {
                    if let EventKind::Landed { speed } = kind {
                        landed.push((index, speed));
                    }
                    self.events.push(Event { mech: index, kind });
                });
                if let (Some(giant), Some(flow)) = (&self.giant, flow) {
                    giant.push_out(Size::MECH, &mut mech.position, &mut mech.velocity);
                    mech.velocity = mech.velocity + flow;
                }
                mech.velocity = mech.velocity + rides.unwrap_or_default();
                mech.velocity = mech.velocity + carried.unwrap_or_default();
                // The speed it leaves a lane with bleeds off as slowly as an afterburner's.
                mech.coasting |= ride.end(&mut mech.position, &mut mech.velocity);
                smashed.extend(ground.smashed.into_iter().map(|(prop, way)| (prop, way, index)));
            }
        }
        if let Some(steers) = steers.filter(|_| shut_in.is_some()) {
            self.ride_down(steers);
        }
        self.finish_bursts();
        self.forget_presses(raw);
        (0..self.mechs.len()).for_each(|index| self.note_rider(index));
        (0..self.mechs.len()).for_each(|index| self.note_who_rides(index));
        self.drag_blades(&kept, raw.first().copied().unwrap_or_default());
        for (prop, way, by) in smashed {
            self.run_through(prop, way, by);
        }
        self.meet_head_on(&before);
        self.stop_at_them(&before);
        if let Some(grabs) = grabs {
            self.carry(inputs, grabs);
        }
        self.get_away();
        self.tend_the_lamps();
        self.blow_back();
        self.slam_down(&landed);
        self.weigh_on_ice(&landed);
        self.burn_fuses();
        self.land_buildings();
        self.topple();
        self.strike_the_fallen();
        self.burn();
        self.spread_the_fire();
        self.fly_them_in(inputs);
        self.march();
        self.earth(&before);
        self.fall();
        self.scorch_before_it();
        self.burn_down();
        self.blow_out();
        self.go_up();
        self.go_down();
        self.stand_fast();
        self.go_to_pieces();
        self.turn_the_cannon();
        self.plunge_on(inputs, &before);
        self.fire_guns();
        self.run_the_keep();
        let presses = Presses { switches, gates, cores, blades, reprisals };
        self.finish_rips(inputs);
        self.fight(inputs, &presses, &before);
        self.contend();
        self.see_what_sits();
        self.see_what_gets_them();
        self.press();
        self.judge();
        self.run_on();
        self.restock();
        self.tick += 1;
    }

    /// From now on what is fired gets an id that says in which tick, and not how much was fired before. For a duel over a
    /// network, where the last moments are played again once it is known what the other one did in them: a shot of ours
    /// is still the same shot then, although one of theirs came before it.
    pub fn steady_ids(&mut self) {
        self.steady = true;
    }

    pub(crate) fn tell(&mut self, mech: usize, kind: EventKind) {
        self.events.push(Event { mech, kind });
    }

    /// One number for everything that can change a later step. Two machines that agree on it
    /// agree on the game.
    pub fn checksum(&self) -> u64 {
        let mut sum = Checksum::new();
        sum.add(i64::from(self.tick));
        // The numbers of thin ice and of space mean nothing where there is none, those of battles nothing in a duel, and
        // those of a weapon nothing if nobody carries it.
        let thin = self.arena.props().iter().any(|prop| prop.kind == PropKind::Crust);
        let carried = |weapon| self.mechs.iter().any(|mech| Slot::MOUNTS.iter().any(|slot| mech.loadout.weapon(*slot) == weapon));
        let flares = self.mechs.iter().any(|mech| mech.loadout.has_flares());
        let gates = self.mechs.iter().any(|mech| mech.loadout.has_chest_guns());
        let moves = self.mechs.iter().any(|mech| mech.loadout.moves());
        let cores = self.mechs.iter().any(|mech| mech.loadout.core().is_some());
        let blades = self.mechs.iter().any(|mech| mech.blade != Blade::default());
        let eased = self.levels.iter().any(|level| *level != Level::default());
        let paid = self.rewards_nerve() && self.rewards.iter().any(Option::is_some);
        let counts = |group: &str| match group {
            "blade" => blades,
            "cut" => blades && self.battle.is_some(),
            "parry" => blades && self.tuning.parries(),
            "levels" => eased || paid,
            "ice" => thin,
            "space" => self.arena.space.is_some(),
            "water" => self.arena.water,
            "battle" => self.battle.is_some(),
            "goals" => self.contest.is_some(),
            "kinds" => self.battle.as_ref().is_some_and(Battle::has_new_kinds),
            "cover" => !self.covers.is_empty(),
            "mission" => self.mission.is_some(),
            "blaze" => self.blaze().is_some(),
            "gale" => self.gale().is_some(),
            "keep" => self.keep().is_some(),
            "launch" => self.rocket().is_some(),
            "rend" => self.rend().is_some(),
            "gnomon" => self.gnomon().is_some(),
            "giant" => self.giant.is_some(),
            "drop" => self.drop().is_some(),
            "plunge" => self.plunge().is_some(),
            "stand" => self.stand.is_some(),
            "survival" => self.survival.is_some(),
            "white" => self.whiteout().is_some(),
            "deep" => self.deep().is_some(),
            "beam" => carried(Weapon::Beam) || carried(Weapon::Rail),
            "coil" => carried(Weapon::Coil),
            "hammer" => carried(Weapon::Hammer),
            "sting" => carried(Weapon::Sting),
            "crescent" => carried(Weapon::Crescent),
            "harpoon" => carried(Weapon::Harpoon),
            "lure" => carried(Weapon::Lure),
            "quill" => carried(Weapon::Quill),
            "sword" => carried(Weapon::Greatsword),
            "twin" => carried(Weapon::Twin),
            "salvo" => self.rigs.iter().any(|rig| rig.weapons.iter().any(|own| own.shell_count > 1)),
            "rail" => carried(Weapon::Rail),
            "arc" => carried(Weapon::Arc),
            "fan" => carried(Weapon::Fan),
            "drone" => carried(Weapon::Drone),
            "ward" => carried(Weapon::Ward),
            "guard" => carried(Weapon::Guard),
            "rifle" => carried(Weapon::Rifle),
            "swell" => carried(Weapon::Swell),
            "brace" => carried(Weapon::Brace),
            "scatter" => carried(Weapon::Scatter),
            // Only looks.
            "bolts" => false,
            "volley" => carried(Weapon::Rocket),
            "mortar" => carried(Weapon::Mortar),
            "cluster" => carried(Weapon::Cluster),
            "flares" => flares,
            "gates" => gates,
            "moving" => moves,
            "cores" => cores,
            "nerve" => self.rewards_nerve(),
            "walls" => self.ruins.breaks,
            "topple" => self.topples(),
            "acts" => self.acts() && !self.rivals.is_empty(),
            "commit" => self.commits(),
            "grab" => self.tuning.grab_on > 0,
            "joust" => self.tuning.joust_on > 0,
            "limb" => self.tuning.limb_on > 0,
            "practice" => self.practice.is_some(),
            _ => true,
        };
        for param in Tuning::PARAMS.iter().filter(|param| counts(param.group)) {
            // A switch stood in front of each of these that was always on in the end. It still counts, or every known
            // checksum would have moved with nothing to see for it.
            if matches!(param.name, "dash_speed" | "aim_up" | "cut_windup" | "block_lunge") {
                sum.fp(Fp::ONE);
            }
            sum.fp(param.get(&self.tuning));
        }
        if eased {
            self.levels.iter().for_each(|level| sum.add(*level as i64));
        }
        if paid {
            self.rewards.iter().for_each(|level| sum.add(level.map_or(-1, |level| level as i64)));
        }
        self.rivals.iter().for_each(|rival| rival.add_to(&mut sum));
        self.hunt.iter().for_each(|hunt| hunt.add_to(&mut sum));
        self.arrivals.iter().for_each(|arrival| arrival.add_to(&mut sum));
        self.covers.iter().for_each(|cover| cover.add_to(&mut sum));
        sum.add(i64::from(self.next_id));
        if self.steady {
            sum.add(1);
        }
        for projectile in &self.projectiles {
            let Projectile {
                id,
                weapon,
                mount,
                owner,
                target,
                decoy,
                committed,
                position,
                velocity,
                age,
                fuse,
                power,
                passed,
                upright,
                off,
            } = projectile;
            sum.add(i64::from(*committed));
            sum.add(i64::from(*id));
            sum.add(*weapon as i64);
            sum.add(i64::from(*mount));
            sum.add(i64::from(*owner));
            sum.add(target.map_or(-1, i64::from));
            if let Some(flare) = decoy {
                sum.add(i64::from(*flare));
            }
            if *power > 0 {
                sum.fp(*power);
            }
            if *passed > 0 {
                sum.add(i64::from(*passed));
            }
            if *fuse > 0 {
                sum.add(i64::from(*fuse));
            }
            if *off != Vec3Fp::ZERO {
                sum.vec3(*off);
            }
            if *upright {
                sum.add(1);
            }
            sum.vec3(*position);
            sum.vec3(*velocity);
            sum.add(i64::from(*age));
        }
        for Marked { owner, mount, at, ticks } in &self.marked {
            sum.add(i64::from(*owner) << 32 | i64::from(*mount) << 16 | i64::from(*ticks));
            sum.vec3(*at);
        }
        for Drone { id, owner, seat, target, position, velocity, armor, age, clock, sights } in &self.drones {
            for value in [i64::from(*id), i64::from(*owner), i64::from(*seat), i64::from(*age), i64::from(*clock)] {
                sum.add(value);
            }
            sum.add(target.map_or(-1, i64::from));
            sum.vec3(sights.unwrap_or_default());
            sum.vec3(*position);
            sum.vec3(*velocity);
            sum.fp(*armor);
        }
        for Flare { id, owner, position, velocity, age } in &self.flares {
            sum.add(i64::from(*id) << 32 | i64::from(*owner) << 16 | i64::from(*age));
            sum.vec3(*position);
            sum.vec3(*velocity);
        }
        for PropState { damage, broken, fuse, lit_by } in &self.props {
            sum.fp(*damage);
            sum.add(i64::from(*broken) << 32 | i64::from(*fuse) << 8 | i64::from(*lit_by));
        }
        // What is left of the buildings follows from the holes, in their order.
        self.ruins.add_to(&mut sum);
        if self.spared {
            sum.add(1);
        }
        if let Some(battle) = &self.battle {
            battle.add_to(&mut sum);
        }
        if let Some(contest) = &self.contest {
            contest.add_to(&mut sum);
        }
        if let Some(mission) = &self.mission {
            mission.add_to(&mut sum);
        }
        if let Some(giant) = &self.giant {
            giant.add_to(&mut sum);
        }
        if let Some(stand) = &self.stand {
            stand.add_to(&mut sum);
        }
        if let Some(survival) = &self.survival {
            survival.add_to(&mut sum);
        }
        if let Some(target) = self.practice {
            sum.add(target as i64);
        }
        if self.sabers {
            sum.add(1);
        }
        for mech in &self.mechs {
            // Taken apart by name, so that a new field does not compile until it is added here.
            let Mech {
                position,
                velocity,
                aim_yaw,
                aim_pitch,
                body_yaw,
                grounded,
                boosting,
                hovering,
                climbing,
                vault_ticks,
                vault_rest,
                flung,
                thrust,
                energy,
                burnout,
                quick_direction,
                quick_rise,
                quick_windup,
                quick_ticks,
                quick_cooldown,
                dash_ticks,
                sway,
                charging,
                full_ticks,
                gliding,
                carried,
                heat,
                burst_ticks,
                charge,
                burn_ticks,
                burn_yaw,
                burn_pitch,
                coasting,
                tanks,
                landing_ticks,
                armor,
                part_damage,
                impact,
                stagger_ticks,
                down_ticks,
                kills,
                lock_target,
                lock,
                locked,
                weapons,
                flares,
                chest,
                sights,
                core,
                line,
                nerve,
                commit,
                blade,
                grab,
                wards,
                moving,
                lost,
                beam,
                loadout,
                quick_pressed,
                jump_pressed,
                ledge_grace,
                climb_wait,
                cut_wait,
                regen_wait,
                held,
            } = mech;
            for Mount { wait, windup, left, next } in weapons {
                for value in [wait, windup, left, next] {
                    sum.add(i64::from(*value));
                }
            }
            sum.loadout(loadout);
            if loadout.has_flares() {
                for value in [flares.wait, flares.left, flares.next] {
                    sum.add(i64::from(value));
                }
            }
            if loadout.has_chest_guns() {
                for value in [chest.wait, chest.windup, chest.left, chest.next] {
                    sum.add(i64::from(value));
                }
            }
            if loadout.core().is_some() {
                sum.fp(core.charge);
                sum.add(i64::from(core.left));
                sum.add(i64::from(core.molted));
            }
            if let Some(Line { at, to, age }) = line {
                sum.vec3(*at);
                sum.add(to.map_or(-1, i64::from));
                sum.add(i64::from(*age));
            }
            if self.rewards_nerve() {
                sum.fp(nerve.charge);
                sum.fp(nerve.momentum);
                sum.add(i64::from(nerve.windup));
                sum.add(i64::from(nerve.left));
                sum.add(i64::from(nerve.dashed));
            }
            if self.commits() {
                let Commit { held, poised, loose, age, brakes, way, toward, attack, target, aim } = commit;
                for value in [*held, u16::from(*poised), u16::from(*loose), *age, *brakes, attack.0] {
                    sum.add(i64::from(value));
                }
                sum.vec3(*way);
                sum.vec3(*toward);
                sum.add(target.map_or(-1, i64::from));
                sum.add(i64::from(aim.0) << 16 | i64::from(aim.1 as u16));
            }
            if *blade != Blade::default() {
                let Blade {
                    stance,
                    shift,
                    heat,
                    strike,
                    windup,
                    left,
                    wait,
                    way,
                    target,
                    rush,
                    still,
                    reels,
                    rest,
                    leaves,
                    flight,
                    cut,
                    step,
                    parry,
                } = blade;
                sum.add(*stance as i64);
                sum.add(*flight as i64);
                sum.add(strike.map_or(-1, |strike| strike as i64));
                sum.add(target.map_or(-1, i64::from));
                for value in [shift, windup, left, wait, still, reels, rest] {
                    sum.add(i64::from(*value));
                }
                sum.fp(*heat);
                sum.fp(*rush);
                sum.fp(*step);
                sum.vec3(*way);
                sum.add(cut.len() as i64);
                cut.iter().for_each(|victim| sum.add(i64::from(*victim)));
                if self.tuning.parries() {
                    let crate::Parrying {
                        parries,
                        again,
                        met,
                        hurried,
                        press,
                        blocks,
                        worn,
                        mends,
                        early_parry,
                        hurries,
                        reels,
                        bare,
                        early,
                        stale,
                    } = parry;
                    sum.fp(*worn);
                    sum.add(i64::from(*mends) << 4 | i64::from(*hurried) << 3 | i64::from(*blocks) << 2 | *press as i64);
                    sum.add(
                        i64::from(*again) << 36
                            | i64::from(*parries) << 20
                            | i64::from(*hurries) << 3
                            | i64::from(*met) << 2
                            | i64::from(*early_parry) << 1
                            | i64::from(*reels),
                    );
                    sum.add(i64::from(stale[0]) << 3 | i64::from(stale[1]) << 2);
                    sum.add(i64::from(*bare));
                    sum.add(early.map_or(-1, |(strike, left)| i64::from(left) << 1 | strike as i64));
                }
                if *leaves {
                    sum.add(1);
                }
            }
            if self.tuning.grab_on > 0 {
                grab.add_to(&mut sum);
            }
            if *moving != Moving::default() {
                let Moving { shut, shuts, aimed, shed, spring } = moving;
                sum.fp(*shut);
                sum.fp(*shed);
                sum.add(i64::from(*shuts) << 32 | i64::from(*aimed) << 16 | i64::from(*spring));
            }
            if lost.any() {
                sum.add(i64::from(lost.right) << 1 | i64::from(lost.left));
            }
            wards.iter().filter(|store| **store > 0).for_each(|store| sum.fp(*store));
            sights.iter().filter(|way| **way != Vec3Fp::ZERO).for_each(|way| sum.vec3(*way));
            if let Some(way) = beam {
                sum.vec3(*way);
            }
            if let Some(left) = tanks {
                sum.add(i64::from(*left));
            }
            sum.add(i64::from(*dash_ticks));
            sum.fp(*sway);
            sum.add(i64::from(*full_ticks));
            sum.add(i64::from(*burst_ticks));
            sum.add(i64::from(*gliding));
            sum.fp(*carried);
            sum.fp(*heat);
            sum.add(i64::from(*cut_wait));
            sum.add(i64::from(*vault_ticks) << 32 | i64::from(*vault_rest) << 16 | i64::from(*flung));
            sum.vec3(*position);
            sum.vec3(*velocity);
            sum.fp(*energy);
            sum.fp(*thrust);
            sum.fp(*charge);
            sum.fp(*armor);
            sum.fp(*impact);
            sum.fp(*lock);
            for damage in part_damage {
                sum.fp(*damage);
            }
            sum.add(lock_target.map_or(-1, i64::from));
            sum.fp(quick_direction.x);
            sum.fp(quick_direction.z);
            sum.fp(*quick_rise);
            sum.add(i64::from(*aim_pitch));
            sum.add(i64::from(*burn_pitch));
            for flag in [grounded, boosting, hovering, climbing, burnout, charging, coasting, locked] {
                sum.add(i64::from(*flag));
            }
            for value in [
                aim_yaw,
                body_yaw,
                quick_windup,
                quick_ticks,
                quick_cooldown,
                burn_ticks,
                burn_yaw,
                landing_ticks,
                quick_pressed,
                jump_pressed,
                ledge_grace,
                climb_wait,
                regen_wait,
                stagger_ticks,
                down_ticks,
                kills,
            ] {
                sum.add(i64::from(*value));
            }
            sum.add(i64::from(held.0));
        }
        sum.0
    }
}

/// What a reeling mech makes of its orders: only a quick boost still works.
fn staggered(input: Input) -> Input {
    Input { buttons: Buttons(input.buttons.0 & Buttons::QUICK_BOOST.0), ..input }
}

/// They only look around.
fn still(input: Input) -> Input {
    Input { yaw: input.yaw, pitch: input.pitch, ..Input::default() }
}

/// FNV-1a, a byte at a time. Small, and pinned here so that no library update can change it.
pub(crate) struct Checksum(u64);

impl Checksum {
    fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }

    pub fn add(&mut self, value: i64) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }

    pub fn fp(&mut self, value: Fp) {
        self.add(i64::from(value.to_bits()));
    }

    fn name(&mut self, value: &str) {
        self.add(value.len() as i64);
        value.bytes().for_each(|byte| self.add(i64::from(byte)));
    }

    /// By name, so that a new item doesn't change the sum of a mech that hasn't got it.
    pub fn loadout(&mut self, loadout: &Loadout) {
        for item in Slot::ALL.map(|slot| loadout.get(slot).id).into_iter().filter(|id| *id != EMPTY) {
            self.name(item);
        }
    }

    pub fn vec3(&mut self, value: Vec3Fp) {
        self.fp(value.x);
        self.fp(value.y);
        self.fp(value.z);
    }
}
