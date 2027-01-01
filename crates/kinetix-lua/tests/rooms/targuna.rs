// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! Targuna: its three missions, from who gives them to what they give, and the
//! ship to the mainland.

use super::feaster_of_souls::walk;
use super::newhaven::arrive;
use super::*;
use kinetix_core::Direction;

const PHYSICAL: &str = "COMBAT_PHYSICALDAMAGE";
/// The captains count it by the clock of the machine.
const BETWEEN_TRIPS: std::time::Duration = std::time::Duration::from_secs(4);
/// To ask whether someone has an achievement.
const ACHIEVED: &str = "local function achieved(name) for _, one in ipairs(me:achievements()) do if one == name or type(one) == 'table' and one.name == name then return true end end return false end";
const ITSELF: UseOn = UseOn::Itself { window: 1 };

fn at(x: u16, y: u16, z: u8) -> Position {
    Position::new(x, y, z)
}

/// Someone of Targuna, as who just left Newhaven, with nothing done.
fn settle_there(level: u32) -> Game {
    let game = arrive();
    let places = common::content().join("world/custom/morlas-cave-npc.xml");
    let places = kinetix_data::spawns::read(&std::fs::read_to_string(places).unwrap()).unwrap();
    let (settled, _) = game.world.borrow_mut().settle_npcs(&places);
    assert_eq!(settled, 1);
    game.act("me:retrain(4) me:set_town(34) me:set_max_health(100000) me:set_health(100000)");
    game.grow_to(level);
    game.place(at(31_941, 31_925, 7));
    game
}

impl Game {
    /// Brings a monster here and kills it.
    fn slay(&mut self, name: &str) {
        self.act(&format!(
            "assert(world.monster('{name}', me:position():offset(1, 0)) or world.monster('{name}', me:position()))"
        ));
        self.hit(name, 300, PHYSICAL); // some resist it
        self.live(200);
    }

    /// Whether a blow does nothing to the Herald.
    fn is_spared(&mut self) -> bool {
        let health = |game: &Self| {
            let world = game.world.borrow();
            let herald = world.creatures_named("Herald of Fire")[0];
            world.creature(herald).unwrap().health()
        };
        let before = health(self);
        self.hit("Herald of Fire", 2, PHYSICAL);
        health(self) == before
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn lizards_are_an_ancient_enemy() {
    let mut game = settle_there(8);
    let (complaints, _guard) = Complaints::listen();
    let (lizzie, camilla) = (at(31_941, 31_920, 7), at(31_942, 31_902, 6));
    let told = game.talk_to(camilla, &["mission", "yes"]);
    assert!(told.contains("didn't order anything"), "{told}");
    // The commander falls for nothing before she asks for it.
    let room = at(31_941, 31_944, 9);
    game.place(room);
    game.slay("Lizard Commander");
    game.act("quest('Targuna.Lizards', 0)");
    let told = game.talk_to(lizzie, &["save", "yes"]);
    assert!(
        told.contains("save") && told.contains("marked the"),
        "{told}"
    );
    game.act("quest('Targuna.Lizards', 1) quest('Targuna.Begun', 1)");
    let told = game.talk_to(lizzie, &["mission"]);
    assert!(told.contains("still down there"), "{told}");
    // Nor does one that falls somewhere else count.
    game.slay("Lizard Commander");
    game.act("quest('Targuna.Lizards', 1)");
    game.place(room);
    game.slay("Lizard Commander");
    game.act("quest('Targuna.Lizards', 2) me:teleport(at(31941, 31928, 9)) is(31936, 31865, 7)");
    let told = game.talk_to(lizzie, &["mission"]);
    assert!(told.contains("finally putting an end"), "{told}");
    game.act("quest('Targuna.Lizards', 3)");
    for (answer, coins) in [("no", 0), ("yes", 2), ("yes", 2)] {
        game.talk_to(camilla, &["mission", answer]);
        game.act(&format!("has(3035, {coins})"));
    }
    game.act("quest('Targuna.Lizards', 4)");
    // The statues cure poison.
    game.act("me:teleport(at(31936, 31864, 8)) me:afflict('poison', 6, { 5, 5, 5 }) assert(me:is_ill('poison'))");
    game.place(at(31_917, 31_877, 8));
    game.use_at(at(31_917, 31_876, 8), 53_068, ITSELF);
    game.act("assert(not me:is_ill('poison'))");
    assert_eq!(complaints.take(), "");
}

#[test]
#[ignore = "needs the content and the map"]
fn a_treasure_lies_under_the_sand() {
    let mut game = settle_there(9);
    let (complaints, _guard) = Complaints::listen();
    let (sterling, morla) = (at(31_928, 31_903, 7), at(33_514, 32_748, 8));
    let told = game.talk_to(sterling, &["adventure", "yes"]);
    assert!(told.contains("level 10"), "{told}");
    game.act("quest('Targuna.Treasure', 0)");
    game.grow_to(10);
    game.talk_to(sterling, &["adventure", "yes"]);
    game.act("quest('Targuna.Treasure', 1)");
    // The turtles carry both ways.
    game.act("me:teleport(at(31924, 31904, 7)) is(33478, 32731, 7)");
    game.act("me:teleport(at(33478, 32729, 7)) is(31924, 31906, 7)");

    // Each egg once in a while; ten are enough.
    let eggs: [(u16, u16); 11] = [
        (33_481, 32_732),
        (33_489, 32_721),
        (33_494, 32_717),
        (33_495, 32_709),
        (33_495, 32_727),
        (33_507, 32_703),
        (33_512, 32_709),
        (33_512, 32_734),
        (33_516, 32_721),
        (33_520, 32_696),
        (33_527, 32_718),
    ];
    // Loose stones on the beach hide the cave. Who digs goes down, and a rope leads out of it.
    let stones = at(33_516, 32_746, 7);
    game.place(at(33_516, 32_747, 7));
    game.work(3_457, stones);
    game.live(200);
    game.act("is(33516, 32746, 8)");
    game.work(3_003, at(33_516, 32_746, 8));
    game.act("assert(me:position().z == 7 and me:position():distance(at(33516, 32746, 7)) <= 1)");

    for (count, &(x, y)) in eggs.iter().enumerate() {
        let egg = at(x, y, 7);
        let free = game.free_beside(egg).unwrap();
        game.place(free);
        game.use_at(egg, 53_140, ITSELF);
        let saved = (count + 1).min(10);
        game.act(&format!("quest('Targuna.Eggs', {saved})"));
        assert_eq!(game.types_at(egg).contains(&53_141), count < 10);
    }
    // Castles of sand fall under the feet, and ten of them are a deed.
    let castles: [(u16, u16); 10] = [
        (33_533, 32_705),
        (33_534, 32_714),
        (33_497, 32_735),
        (33_527, 32_725),
        (33_486, 32_739),
        (33_514, 32_736),
        (33_507, 32_740),
        (33_517, 32_748),
        (33_525, 32_736),
        (33_539, 32_701),
    ];
    for (x, y) in castles {
        let castle = at(x, y, 7);
        game.act(&format!(
            "{ACHIEVED} assert(not achieved('Castle Crasher'))"
        ));
        for _ in 0..2 {
            game.place(castle);
            assert!(game.types_at(castle).contains(&53_072));
        }
    }
    game.act(&format!("{ACHIEVED} assert(achieved('Castle Crasher'))"));

    let told = game.talk_to(morla, &["mission", "yes"]);
    assert!(
        told.contains("0 of 20") && told.contains("10 of 10"),
        "{told}"
    );
    game.live(61_000);
    assert!(game.types_at(at(33_481, 32_732, 7)).contains(&53_140));
    assert!(game.types_at(at(33_533, 32_705, 7)).contains(&53_071));

    game.place(at(33_512, 32_716, 7)); // the cave is not of the pirates
    for name in [
        "Pirate Navigator",
        "Pirate Gunner",
        "Pirate Cook",
        "Pirate Quartermaster",
        "Sea Captain",
    ] {
        for _ in 0..4 {
            game.slay(name);
        }
    }
    game.slay("Pirate Cook");
    game.act("quest('Targuna.Pirates', 20) has(53158, 0)");
    let told = game.talk_to(morla, &["mission", "yes"]);
    assert!(told.contains("sign of gratitude"), "{told}");
    game.act("quest('Targuna.Treasure', 2) has(53158, 1) me:take(53158, 1)");
    let told = game.talk_to(sterling, &["quest"]);
    assert!(told.contains("once more"), "{told}");
    game.talk_to(morla, &["mission", "mission"]);
    game.act("has(53158, 1) me:hand(3031, 60)");
    game.talk_to(morla, &["rope", "yes"]);
    game.act("has(3003, 1) has(3031, 10)");
    let told = game.talk_to(morla, &["rope", "yes"]);
    assert!(told.contains("You need 50 gold"), "{told}");

    // Nothing is there before he marks the spot.
    let spot = at(31_948, 31_924, 7);
    let dig = |game: &mut Game| {
        game.place(at(31_947, 31_924, 7));
        game.work(3_457, spot);
        game.live(200);
    };
    dig(&mut game);
    assert_eq!(game.types_at(spot), [53_631]);
    game.talk_to(sterling, &["quest", "yes"]);
    game.act("quest('Targuna.Treasure', 3) has(53158, 0)");
    dig(&mut game);
    assert_eq!(game.types_at(spot), [615]);
    game.live(31_000);
    assert_eq!(game.types_at(spot), [53_631]);
    game.place(at(31_945, 31_924, 8));
    for _ in 0..2 {
        game.use_at(at(31_944, 31_924, 8), 53_160, ITSELF);
        game.act("quest('Targuna.Treasure', 4) has(53074, 1)");
    }
    assert_eq!(complaints.take(), "");
}

/// Marks, then fire on the same squares until the three slabs are pressed.
fn outlast_the_fire(game: &mut Game, cinders: usize) {
    let all = |game: &Game, kind: u16| {
        let row = |y| (32_488..=32_504).map(move |x| at(x, y, 15));
        let squares = (32_648..=32_664).flat_map(row);
        let found: Vec<_> = squares
            .filter(|&square| game.types_at(square).contains(&kind))
            .collect();
        found
    };
    let (mark, fire, lit) = (53_001, 2_123, 53_096);
    game.place(at(32_495, 32_656, 15));
    for _ in 0..30 {
        if !all(game, mark).is_empty() {
            break;
        }
        game.live(500);
    }
    let marks = all(game, mark);
    assert_eq!((marks.len(), all(game, lit).len()), (21, 3));
    assert!(all(game, fire).is_empty());
    game.live(4_100);
    assert_eq!(all(game, fire), marks);
    // Nothing hurts him in the fire, and out of it he is hurt again.
    for (x, is_safe) in [(32_496, true), (32_497, false), (32_496, true)] {
        game.act(&format!(
            "local herald = world.creatures_named('Herald of Fire')[1] herald:hold(true) herald:teleport(at({x}, 32656, 15))"
        ));
        assert_eq!(game.is_spared(), is_safe, "at {x}");
    }
    assert!(all(game, mark).is_empty());
    for (pressed, slab) in [
        at(32_496, 32_649, 15),
        at(32_503, 32_656, 15),
        at(32_496, 32_663, 15),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            (all(game, fire).len(), all(game, lit).len()),
            (21, 3 - pressed)
        );
        game.place(slab);
    }
    assert_eq!((all(game, fire).len(), all(game, lit).len()), (0, 3));
    assert!(!game.is_spared());
    game.act("world.creatures_named('Herald of Fire')[1]:hold(false)");
    game.act(&format!(
        "assert(#world.creatures_named('Cinderflame') == {cinders}, #world.creatures_named('Cinderflame'))"
    ));
}

#[test]
#[ignore = "needs the content and the map"]
fn the_herald_burns_and_a_ram_is_fed() {
    let mut game = settle_there(11);
    let (complaints, _guard) = Complaints::listen();
    let (emiliana, below) = (at(31_960, 31_901, 6), at(32_412, 32_687, 12));
    let door = |game: &mut Game| {
        game.place(at(31_960, 31_898, 5));
        game.use_at(at(31_961, 31_898, 5), 7_721, ITSELF);
        game.position().x
    };
    let told = game.talk_to(emiliana, &["mission", "yes"]);
    assert!(told.contains("level 12"), "{told}");
    assert_eq!(door(&mut game), 31_960);
    game.act("me:teleport(at(31962, 31898, 5)) me:teleport(at(31962, 31897, 5)) assert(me:position().z == 5)");
    game.grow_to(12);
    game.talk_to(emiliana, &["mission", "yes"]);
    game.act("quest('Targuna.Heat', 1)");
    assert_eq!(door(&mut game), 31_962);
    let told = game.talk_to(emiliana, &["mission"]);
    assert!(told.contains("Go upstairs"), "{told}");
    game.act("me:teleport(at(31962, 31897, 5)) is(32414, 32689, 12)");
    game.act("me:teleport(at(32414, 32691, 12)) is(31962, 31898, 5)");
    let told = game.talk_to(below, &["mission"]);
    assert!(told.contains("where the Herald resides"), "{told}");
    game.act("quest('Targuna.Heat', 2)");

    // The walls only go out with the last of the four slabs, all at once.
    let slabs = [
        at(32_399, 32_658, 14),
        at(32_414, 32_621, 14),
        at(32_438, 32_627, 14),
        at(32_447, 32_664, 14),
    ];
    let across = [
        at(32_415, 32_638, 14),
        at(32_427, 32_669, 14),
        at(32_428, 32_652, 14),
        at(32_432, 32_641, 14),
        at(32_439, 32_643, 14),
        at(32_441, 32_654, 14),
    ];
    let burn = |game: &Game| {
        let burning = |&&place: &&Position| game.types_at(place).contains(&2_123);
        across.iter().filter(burning).count()
    };
    let lit = |game: &Game| {
        let lit = |&&place: &&Position| game.types_at(place).contains(&53_096);
        slabs.iter().filter(lit).count()
    };
    let aside = at(32_426, 32_652, 14);
    for round in 0..2 {
        assert_eq!((burn(&game), lit(&game)), (6, 4), "round {round}");
        for (count, &slab) in slabs.iter().enumerate() {
            assert_eq!((burn(&game), lit(&game)), (6, 4 - count));
            // Twice is no more than once.
            for _ in 0..2 {
                game.place(slab);
                game.place(aside);
            }
        }
        assert_eq!((burn(&game), lit(&game)), (0, 0));
        game.live(121_000);
    }
    // Slabs of who gave up are lit again.
    game.place(slabs[0]);
    game.place(aside);
    assert_eq!(lit(&game), 3);
    game.live(601_000);
    assert_eq!((burn(&game), lit(&game)), (6, 4));
    game.act("me:teleport(at(32424, 32652, 14)) is(32434, 32652, 15)");
    game.act("me:set_speed(400)");
    game.place(at(32_433, 32_652, 15));
    walk(&mut game, Direction::West);
    game.act("is(32426, 32652, 14)");

    let lever = at(32_435, 32_653, 15);
    game.place(at(32_435, 32_654, 15));
    game.pull(lever);
    game.act("is(32491, 32656, 15)");
    for cinders in [0, 3] {
        outlast_the_fire(&mut game, cinders);
    }
    game.hit("Herald of Fire", 300, PHYSICAL);
    game.live(200);
    game.act("quest('Targuna.Heat', 3)");
    // They leave as they like.
    game.live(61_000);
    game.act("assert(me:position().z == 15)");
    game.place(at(32_490, 32_656, 15));
    walk(&mut game, Direction::West);
    game.act("is(32426, 32651, 14)");
    // An hour until the next time.
    game.place(at(32_435, 32_654, 15));
    game.pull(lever);
    game.act("is(32435, 32654, 15)");

    for (answer, turnips) in [("no", 0), ("yes", 1), ("yes", 1)] {
        game.talk_to(emiliana, &["mission", answer]);
        game.act(&format!("has(53073, {turnips})"));
    }
    game.act("quest('Targuna.Heat', 4) me:take(53073, 1)");
    let told = game.talk_to(emiliana, &["lose", "yes"]);
    assert!(told.contains("You need 1000 gold"), "{told}");
    game.act("me:hand(3035, 10)");
    game.talk_to(emiliana, &["mission", "yes"]);
    game.act("has(53073, 1) has(3035, 0) assert(not me:has_mount('Reliable Ram'))");
    game.place(at(31_927, 31_896, 7));
    let ram = at(31_926, 31_896, 7);
    let (spot, stack) = (Spot::Tile(ram), game.index_of(ram, 53_439));
    let on = UseOn::Thing {
        spot,
        stack,
        type_id: 53_439,
    };
    game.use_carried(53_073, on);
    game.act("has(53073, 0) assert(me:has_mount('Reliable Ram'))");
    let told = game.talk_to(emiliana, &["turnips"]);
    assert!(told.contains("everything for now"), "{told}");
    assert_eq!(complaints.take(), "");
}

#[test]
#[ignore = "needs the content and the map"]
fn the_ship_is_paid_once() {
    let (complaints, _guard) = Complaints::listen();
    let (indigo, bluebear) = (at(31_973, 31_892, 6), at(32_310, 32_210, 6));
    for pays_with in ["me:hand(53167, 2)", "me:hand(3043, 1)"] {
        let mut game = settle_there(8);
        // Until then, the way there costs as much as any other.
        let told = game.talk_to(bluebear, &["targuna", "yes"]);
        assert!(told.contains("for 110 gold"), "{told}");
        game.act("assert(me:position().x > 32000) me:hand(3035, 2)");
        game.talk_to(bluebear, &["targuna", "yes"]);
        game.act("assert(me:position():distance(at(31973, 31893, 6)) <= 1) has(3031, 90) me:take(3031, 90)");
        std::thread::sleep(BETWEEN_TRIPS);
        let told = game.talk_to(indigo, &["thais", "yes"]);
        assert!(told.contains("neither a sail pass"), "{told}");
        game.act("quest('Targuna.Passage', 0) assert(me:position().x < 32000)");
        game.act(pays_with);
        game.talk_to(indigo, &["thais", "yes"]);
        game.act(
            "quest('Targuna.Passage', 1) assert(me:position():distance(at(32310, 32210, 6)) <= 1)",
        );
        let left = game.carried(53_167) * 5_000;
        // And for good, both ways.
        std::thread::sleep(BETWEEN_TRIPS);
        let told = game.talk_to(bluebear, &["targuna", "yes"]);
        assert!(!told.contains("5,000"), "{told}");
        game.act("assert(me:position():distance(at(31973, 31893, 6)) <= 1)");
        std::thread::sleep(BETWEEN_TRIPS);
        game.talk_to(indigo, &["thais", "yes"]);
        game.act("assert(me:position():distance(at(32310, 32210, 6)) <= 1)");
        assert_eq!(game.carried(53_167) * 5_000, left);
    }
    assert_eq!(complaints.take(), "");
}

/// Every one who lives there stands where it can, and none at the arrivals.
#[test]
#[ignore = "needs the content and the map"]
fn the_places_have_their_monsters() {
    let text =
        std::fs::read_to_string(common::content().join("world/otservbr-monster.xml")).unwrap();
    let (_, text) = text.split_once("<!-- Targuna").unwrap();
    for (name, least) in [
        ("Lizard Henchman", 10),
        ("Lizard Magician", 10),
        ("Lizard Swordmaster", 10),
        ("Lizard Executioner", 5),
        ("Lizard Commander", 1),
        ("Pirate Navigator", 5),
        ("Pirate Gunner", 5),
        ("Pirate Cook", 5),
        ("Pirate Quartermaster", 5),
        ("Sea Captain", 1),
        ("Infernoid Blob", 10),
        ("Infernoid Hound", 10),
        ("Infernoid Soul", 10),
        ("Infernoid Spiritual", 8),
    ] {
        let found = text.matches(&format!("name=\"{name}\"")).count();
        assert!(found >= least, "{name}: {found}");
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn the_island_teaches_five_things() {
    let mut game = settle_there(8);
    let (complaints, _guard) = Complaints::listen();
    let lessons = |game: &Game, now: [u8; 5]| {
        let [reward, deposit, withdraw, stow, unstow] = now;
        game.act(&format!(
            "quest('Targuna.Reward', {reward}) quest('Targuna.Deposit', {deposit}) quest('Targuna.Withdraw', {withdraw}) quest('Targuna.Stow', {stow}) quest('Targuna.Unstow', {unstow})"
        ));
    };
    lessons(&game, [1; 5]);
    let rewards = common::content().join("systems/daily-reward/daily-reward.toml");
    let rewards = std::fs::read_to_string(rewards).unwrap();
    game.world.borrow_mut().rewards = kinetix_data::rewards::RewardRules::read(&rewards)
        .unwrap()
        .into();
    let adrian = at(31_934, 31_913, 7);
    // What is refused teaches nothing.
    game.talk_to(adrian, &["deposit 100", "yes"]);
    game.talk_to(adrian, &["withdraw 100", "yes"]);
    lessons(&game, [1; 5]);
    game.act("me:hand(3031, 100)");
    game.talk_to(adrian, &["deposit 100", "yes"]);
    lessons(&game, [1, 2, 1, 1, 1]);
    game.talk_to(adrian, &["withdraw 40", "yes"]);
    lessons(&game, [1, 2, 2, 1, 1]);
    game.act("has(3031, 40)");

    let locker = at(31_940, 31_898, 7);
    let free = game.free_beside(locker).unwrap();
    game.place(free);
    let me = game.player;
    assert!(game.world.borrow_mut().unstow(me, 3_031, 1).is_err());
    game.act("me:hand(3582, 3)");
    let bag = (Spot::Body(0), 0, 3_582);
    let stow = |game: &Game| {
        let done = game
            .world
            .borrow_mut()
            .stow(me, bag, kinetix_game::Stow::Units(3));
        game.engine.settle(game.now);
        done
    };
    stow(&game).unwrap();
    lessons(&game, [1, 2, 2, 2, 1]);
    game.world.borrow_mut().unstow(me, 3_582, 1).unwrap();
    game.engine.settle(game.now);
    lessons(&game, [1, 2, 2, 2, 2]);
    game.act("has(3582, 1)");

    let shrine = at(31_946, 31_903, 7);
    let free = game.free_beside(shrine).unwrap();
    game.place(free);
    game.use_at(shrine, 25_803, ITSELF);
    game.world.borrow_mut().take_reward(me);
    game.engine.settle(game.now);
    lessons(&game, [2; 5]);
    // Coming back begins nothing again.
    game.place(at(32_310, 32_210, 6));
    game.place(at(31_941, 31_925, 7));
    lessons(&game, [2; 5]);
    assert_eq!(complaints.take(), "");
}

#[test]
#[ignore = "needs the content and the map"]
fn the_place_of_the_treasure_welcomes_once() {
    let game = settle_there(8);
    let (complaints, _guard) = Complaints::listen();
    let welcomes = |to: Position| {
        game.events();
        game.place(to);
        let events = game.events().into_iter();
        let shown = events.filter(|event| {
            matches!(event, kinetix_game::GameEvent::Sent { message, .. } if message[..] == [0xDC, 13])
        });
        shown.count()
    };
    let (ship, spot) = (at(31_973, 31_893, 6), at(31_948, 31_923, 7));
    assert_eq!(welcomes(ship), 0);
    assert_eq!(welcomes(spot), 1);
    assert_eq!(welcomes(ship), 0);
    assert_eq!(welcomes(spot), 0);
    game.act("quest('Targuna.Welcomed', 1)");
    assert_eq!(complaints.take(), "");
}
