// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! Quests on the real map: a long one from its first lever to its last chest,
//! and what the short ones do. Needs its folder, as `datapack.rs` does.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::{
    collections::{HashMap, VecDeque},
    fs,
    fs::File,
    sync::{Arc, Mutex},
};

use common::Game;
use kinetix_core::{Direction, Position, Spot};
use kinetix_data::{items::ItemTypes, map::BaseMap, spawns};
use kinetix_game::{
    Creature, CreatureId, CreatureKind, GameEvent, MoveOrder, Player, UseOn, World,
};
use kinetix_lua::Folders;
use tracing::subscriber::DefaultGuard;

const BAG: Spot = Spot::Window {
    window: 0,
    index: 0,
};
/// Straight ways first, as people walk.
const WAYS: [Direction; 8] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
    Direction::NorthEast,
    Direction::SouthEast,
    Direction::SouthWest,
    Direction::NorthWest,
];

fn start() -> Game {
    let content = common::content();
    let read = |path: &str| fs::read(content.join(path)).unwrap();
    let mut types = ItemTypes::from_appearances(&read("items/appearances.dat")).unwrap();
    types.apply_xml(&read("items/items.xml")).unwrap();
    let map = File::open(content.join("world/otservbr.otbm")).unwrap();
    let mut world = World::new(BaseMap::load(map, &types).unwrap(), types);
    world.number_items_from(1_000);
    let game = Game::new(world, Position::new(32_369, 32_241, 7));
    let folders = Folders {
        own: common::own_scripts(),
        ported: Some(content.clone()),
    };
    game.engine.load(&folders).unwrap();
    let places = fs::read_to_string(content.join("world/otservbr-npc.xml"));
    let places = spawns::read(&places.unwrap()).unwrap();
    game.world.borrow_mut().settle_npcs(&places);
    game.engine.startup(game.now);
    game
}

impl Game {
    /// Walks as a player does: tile by tile, over fields and all. Gives where
    /// that led to, which holes and teleports decide.
    fn go(&mut self, x: u16, y: u16) -> Position {
        let from = self.position();
        let to = Position::new(x, y, from.z);
        let steps = self.route(from, to);
        for step in steps {
            let before = self.position();
            self.events();
            // What waits there is not what this is about.
            self.world.borrow_mut().set_health(self.player, 100_000);
            let world = &self.world;
            world
                .borrow_mut()
                .follow_path(self.player, [step], self.now);
            self.engine.settle(self.now);
            self.live(3_000);
            let went = self
                .events()
                .into_iter()
                .any(|event| matches!(event, GameEvent::Moved { id, .. } if id == self.player));
            // A teleport of the map takes away without a step.
            let went = went || self.position() != before;
            assert!(went, "{step:?} of {before}, going to {to}");
        }
        self.position()
    }

    /// The shortest way over the free tiles of a floor, however long.
    fn route(&self, from: Position, to: Position) -> Vec<Direction> {
        let world = self.world.borrow();
        let mut came = HashMap::from([(from, None)]);
        let mut open = VecDeque::from([from]);
        while let Some(here) = open.pop_front() {
            if here == to {
                break;
            }
            for way in WAYS {
                let Some(next) = here.step(way) else { continue };
                // Teleports and holes only as the end of the way.
                let leads_away = world
                    .marks_at(next)
                    .any(|it| [1949, 385].contains(&it.type_id));
                let traits = world.traits(next);
                let free = traits.has_ground() && !traits.blocks() && !leads_away;
                if (free || next == to) && !came.contains_key(&next) {
                    came.insert(next, Some((here, way)));
                    open.push_back(next);
                }
            }
        }
        assert!(came.contains_key(&to), "no way from {from} to {to}");
        let mut steps = Vec::new();
        let mut here = to;
        while let Some(Some((before, way))) = came.get(&here) {
            steps.push(*way);
            here = *before;
        }
        steps.reverse();
        steps
    }

    fn pull(&mut self, x: u16, y: u16, z: u8) {
        let place = Position::new(x, y, z);
        let lever = *self.types_at(place).last().unwrap();
        self.use_at(place, lever, UseOn::Itself { window: 1 });
        self.live(500);
    }

    fn give(&self, item: u16, count: u16) {
        self.engine
            .run_old(
                "gift",
                &format!("assert(Game.getPlayers()[1]:addItem({item}, {count}))"),
            )
            .unwrap();
        self.engine.settle(self.now);
    }

    /// Uses the newest thing of the backpack on the top of a tile.
    fn use_on(&mut self, item: u16, place: Position) {
        let types = self.types_at(place);
        let on = UseOn::Thing {
            spot: Spot::Tile(place),
            stack: u8::try_from(types.len() - 1).unwrap(),
            type_id: *types.last().unwrap(),
        };
        self.now += 2_000;
        self.use_from(BAG, 0, item, on);
        self.live(500);
    }

    /// Throws the newest thing of the backpack on a tile.
    fn throw(&mut self, item: u16, to: Position) {
        let order = MoveOrder {
            from: BAG,
            stack: 0,
            type_id: item,
            to: Spot::Tile(to),
            count: 1,
        };
        let world = &self.world;
        world.borrow_mut().move_item(self.player, order, self.now);
        self.engine.settle(self.now);
        self.live(500);
    }

    /// Uses something of the backpack on an item of a tile.
    fn use_type_on(&mut self, item: u16, target: u16, place: Position) {
        let types = self.types_at(place);
        let stack = types.iter().rposition(|it| *it == target).unwrap();
        let on = UseOn::Thing {
            spot: Spot::Tile(place),
            stack: u8::try_from(stack).unwrap(),
            type_id: target,
        };
        self.now += 2_000;
        self.use_from(BAG, 0, item, on);
        self.live(500);
    }

    /// Takes something loose from a tile to the backpack.
    fn take(&mut self, item: u16, from: Position) {
        let types = self.types_at(from);
        let stack = types.iter().rposition(|it| *it == item).unwrap();
        let order = MoveOrder {
            from: Spot::Tile(from),
            stack: u8::try_from(stack).unwrap(),
            type_id: item,
            to: Spot::Body(3),
            count: 1,
        };
        let world = &self.world;
        world.borrow_mut().move_item(self.player, order, self.now);
        self.engine.settle(self.now);
        self.live(500);
    }

    /// Stands on a tile or on a free one beside it.
    fn near(&mut self, x: u16, y: u16, z: u8) {
        let place = Position::new(x, y, z);
        let ways = WAYS.into_iter().filter_map(|way| place.step(way));
        let free = std::iter::once(place).chain(ways).find(|&place| {
            let traits = self.world.borrow().traits(place);
            traits.has_ground() && !traits.blocks()
        });
        self.place(free.unwrap());
    }

    fn talk(&mut self, text: &str) -> String {
        self.world.borrow_mut().address(self.player, text, true);
        self.engine.settle(self.now);
        self.live(4_000);
        let answers = self.events().into_iter().filter_map(|event| match event {
            GameEvent::Answered { text, .. } => Some(text.to_string()),
            _ => None,
        });
        answers.collect::<Vec<_>>().join(" ")
    }

    fn script(&self, source: &str) {
        self.engine.run_old("test", source).unwrap();
    }

    /// Asserts what the quest keeps about the player.
    fn check(&self, name: &str, value: i32) {
        let source = format!(
            "local quest = Storage.Quest.U7_2.TheQueenOfTheBanshees
            local kept = Game.getPlayers()[1]:getStorageValue(assert(quest.{name}))
            assert(kept == {value}, '{name} is ' .. kept)"
        );
        self.engine.run_old("check", &source).unwrap();
    }

    /// What the quest keeps about the player, by its name.
    fn is(&self, name: &str, value: i64) {
        self.run(&format!(
            "local is = world.players()[1]:quest('{name}'); assert(is == {value}, '{name}: ' .. is)"
        ));
    }

    fn begin(&self, name: &str, value: i64) {
        self.run(&format!("world.players()[1]:set_quest('{name}', {value})"));
    }

    fn has(&self, kind: u16, x: u16, y: u16, z: u8) -> bool {
        self.types_at(Position::new(x, y, z)).contains(&kind)
    }

    /// Appears on a tile, and tells where that led to.
    fn enter(&mut self, x: u16, y: u16, z: u8) -> (u16, u16, u8) {
        self.place(Position::new(x, y, z));
        let to = self.position();
        (to.x, to.y, to.z)
    }

    /// A tile of the lake of the Cursed Crystal shallow enough to stand on.
    fn shallow_water(&self) -> Position {
        let lake = (31_957..=31_966).flat_map(|x| (32_935..=32_942).map(move |y| (x, y)));
        let mut tiles = lake.map(|(x, y)| Position::new(x, y, 9));
        let shallow = |at: &Position| {
            let types = self.types_at(*at);
            types.iter().any(|it| (4809..=4813).contains(it))
                && !self.world.borrow().traits(*at).blocks()
        };
        tiles.find(shallow).unwrap()
    }

    /// Where something with an action id is, close to a place.
    fn marked(&self, action: u16, (x, y, z): (u16, u16, u8), within: u16) -> Position {
        let world = self.world.borrow();
        let mut around = (x - within..=x + within)
            .flat_map(|x| (y - within..=y + within).map(move |y| Position::new(x, y, z)));
        let has_it = |at: &Position| {
            let count = world.stack(*at).map_or(0, Iterator::count);
            (0..count).any(|index| {
                let found = world.point_at(*at, index);
                found.is_some_and(|found| found.marks.action_id == action)
            })
        };
        around.find(has_it).unwrap()
    }

    /// Beside something, in the doorway if it is all walls.
    fn get_beside(&self, place: Position) {
        // Walls are hung from the south or from the east.
        for (x, y) in [(0, 1), (1, 0), (1, 1), (-1, 1)] {
            let at = place.offset(x, y, 0).unwrap();
            let traits = self.world.borrow().traits(at);
            if traits.has_ground() && !traits.blocks() {
                self.place(at);
                if self.position() == at {
                    return;
                }
            }
        }
        if self.free_beside(place).is_some() {
            return self.stand_beside(place);
        }
        let mut ways = WAYS.into_iter().filter_map(|way| place.step(way));
        let doorway = ways.find(|&at| {
            let mut types = self.types_at(at).into_iter();
            let world = self.world.borrow();
            types.any(|it| world.item_types().name(it).contains("door"))
        });
        self.place(doorway.unwrap_or_else(|| panic!("nothing beside {place}")));
    }

    /// Pulls, opens or picks something from beside it.
    fn touch(&mut self, x: u16, y: u16, z: u8) {
        self.get_beside(Position::new(x, y, z));
        self.now += 2_000;
        self.pull(x, y, z);
    }

    /// Uses something new on an item of a tile. Tells what is left of it.
    fn apply(&mut self, item: u16, target: u16, (x, y, z): (u16, u16, u8)) -> u32 {
        let before = self.carried(item);
        self.get_beside(Position::new(x, y, z));
        self.give(item, 1);
        self.use_type_on(item, target, Position::new(x, y, z));
        self.carried(item) - before
    }

    /// Uses the newest thing of the backpack by itself.
    fn use_alone(&mut self, item: u16) {
        self.now += 2_000;
        self.use_from(BAG, 0, item, UseOn::Itself { window: 1 });
        self.live(500);
    }

    fn put(&self, kind: u16, (x, y, z): (u16, u16, u8)) {
        self.run(&format!(
            "local it, why = world.create({kind}, 1, world.position({x}, {y}, {z}))
             assert(it, '{kind} at {x}, {y}, {z}: ' .. tostring(why))"
        ));
    }
}

/// What the scripts complain about, on the thread of a test.
#[derive(Clone, Default)]
struct Complaints(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Complaints {
    fn write(&mut self, text: &[u8]) -> std::io::Result<usize> {
        // Also among what a failed test shows.
        eprint!("{}", String::from_utf8_lossy(text));
        self.0.lock().unwrap().extend_from_slice(text);
        Ok(text.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Complaints {
    fn listen() -> (Self, DefaultGuard) {
        let complaints = Self::default();
        let writer = complaints.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::ERROR)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        (complaints, tracing::subscriber::set_default(subscriber))
    }

    fn none(&self) {
        let told = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        assert!(told.is_empty(), "{told}");
    }
}

/// Someone with the level and the backpack to go anywhere.
fn veteran() -> Game {
    let mut game = start();
    game.is_hardy = true;
    let experience = kinetix_game::experience_for_level(100);
    let grow = format!("Game.getPlayers()[1]:addExperience({experience})");
    game.engine.run_old("grow", &grow).unwrap();
    game.run("assert(world.players()[1]:give(2854))");
    game.use_from(Spot::Body(3), 0, 2854, UseOn::Itself { window: 0 });
    let player = game.player;
    let mut world = game.world.borrow_mut();
    let tester = world.creature_mut(player).unwrap().player_mut().unwrap();
    tester.capacity = 100_000_000;
    drop(world);
    game
}

#[test]
#[ignore = "needs the content and the map"]
fn the_queen_of_the_banshees_from_the_first_lever_to_the_last_chest() {
    let mut game = start();
    {
        let mut world = game.world.borrow_mut();
        let tester = world.creature_mut(game.player).unwrap();
        tester.player_mut().unwrap().vocation = 8;
    }
    let experience = kinetix_game::experience_for_level(100);
    let grow = format!("Game.getPlayers()[1]:addExperience({experience})");
    game.engine.run_old("grow", &grow).unwrap();
    game.run("assert(world.players()[1]:give(2854))");
    game.use_from(Spot::Body(3), 0, 2854, UseOn::Itself { window: 0 });

    // Who did nothing yet does not get to the chests.
    game.place(Position::new(32_223, 31_871, 14));
    no_entry(&mut game);
    hidden_seal(&mut game);
    plague_seal(&mut game);
    seal_of_demonrage(&mut game);
    seal_of_sacrifice(&mut game);
    seal_of_the_true_path(&mut game);
    seal_of_logic(&mut game);
    kiss_of_the_queen(&mut game);
    chests(&mut game);
}

fn hidden_seal(game: &mut Game) {
    game.place(Position::new(32_314, 31_911, 12));
    game.pull(32_315, 31_910, 12);
    game.place(Position::new(32_212, 31_889, 12));
    game.pull(32_212, 31_888, 12);
    game.place(Position::new(32_259, 31_893, 10));
    assert_eq!(game.go(32_262, 31_887), Position::new(32_262, 31_887, 11));
    game.go(32_265, 31_862);
    game.pull(32_266, 31_861, 11);
    assert_eq!(game.go(32_266, 31_860), Position::new(32_266, 31_860, 12));
    assert_eq!(game.go(32_266, 31_857), Position::new(32_266, 31_864, 12));
    game.go(32_266, 31_891);
    game.give(3456, 1);
    game.use_on(3456, Position::new(32_266, 31_892, 12));
    let below = Position::new(32_266, 31_892, 13);
    assert_eq!(game.go(32_266, 31_892), below);
    assert_eq!(game.go(32_278, 31_903), Position::new(32_266, 31_849, 15));
    game.check("FirstSeal", 1);
}

fn plague_seal(game: &mut Game) {
    game.place(Position::new(32_177, 31_877, 15));
    // Without the pearls nobody passes.
    assert_eq!(game.go(32_176, 31_869).y, 31_870);
    for (pearl, beside, altar) in [(3026, 32_174, 32_173), (3027, 32_179, 32_180)] {
        game.go(beside, 31_871);
        game.give(pearl, 1);
        game.throw(pearl, Position::new(altar, 31_871, 15));
    }
    let passed = game.go(32_176, 31_869);
    assert_eq!(passed, Position::new(32_176, 31_863, 15));
    assert_eq!(game.go(32_171, 31_853), Position::new(32_272, 31_849, 15));
    game.check("SecondSeal", 1);
}

fn seal_of_demonrage(game: &mut Game) {
    game.place(Position::new(32_223, 31_831, 15));
    game.go(32_215, 31_838);
    game.check("ThirdSealWarlocks", 1);
    // Both came. Fighting them is for other tests.
    let clear = "local came = {}
        for _, it in ipairs(Game.getSpectators(Position(32215, 31838, 15), false, false, 9, 9, 9, 9)) do
            -- One may have called a golem, which serves no one once it is gone.
            if it:isMonster() and not it:getMaster() then came[#came + 1] = it end
        end
        assert(#came == 2, #came)
        for _, it in ipairs(came) do it:remove() end";
    game.engine.run_old("clear", clear).unwrap();
    game.engine.settle(game.now);
    // The wrong one first: it does not move.
    for y in [31_845, 31_843, 31_845, 31_844, 31_842, 31_846] {
        game.go(32_219, y);
        game.pull(32_220, y, 15);
    }
    assert_eq!(game.go(32_215, 31_849), Position::new(32_271, 31_857, 15));
    game.check("ThirdSeal", 1);
}

fn seal_of_sacrifice(game: &mut Game) {
    game.place(Position::new(32_247, 31_886, 14));
    assert_eq!(game.go(32_250, 31_892).x, 32_249);
    game.go(32_244, 31_892);
    // A vial of blood.
    game.give(2874, 5);
    game.use_on(2874, Position::new(32_243, 31_892, 14));
    assert_eq!(game.go(32_250, 31_892), Position::new(32_261, 31_849, 15));
    game.check("FourthSeal", 1);
}

fn seal_of_the_true_path(game: &mut Game) {
    let entrance = Position::new(32_185, 31_939, 14);
    game.place(entrance);
    assert_eq!(game.go(32_192, 31_938), entrance);
    game.go(32_187, 31_936);
    for (x, y) in [
        (32_187, 31_937),
        (32_188, 31_937),
        (32_188, 31_938),
        (32_189, 31_938),
        (32_189, 31_939),
        (32_190, 31_940),
        (32_191, 31_939),
        (32_191, 31_938),
    ] {
        game.go(x, y);
    }
    game.check("FifthSealTile", 9);
    assert_eq!(game.go(32_192, 31_938), Position::new(32_268, 31_856, 15));
    game.check("FifthSeal", 1);
}

fn seal_of_logic(game: &mut Game) {
    game.place(Position::new(32_311, 31_970, 13));
    for (x, burns) in [(32_309, true), (32_311, true), (32_313, false)] {
        for (y, from) in [(31_975, 31_974), (31_976, 31_977)] {
            let fire = Position::new(x, y, 13);
            let wanted = if burns { 1996 } else { 1998 };
            if !game.types_at(fire).contains(&wanted) {
                game.go(x, from);
                game.pull(x + 1, y, 13);
            }
            assert!(game.types_at(fire).contains(&wanted), "{fire}");
        }
    }
    assert_eq!(game.go(32_311, 31_978), Position::new(32_261, 31_856, 15));
    game.check("SixthSeal", 1);
}

fn kiss_of_the_queen(game: &mut Game) {
    game.place(Position::new(32_259, 31_865, 14));
    for text in [
        "hi",
        "seventh seal",
        "yes",
        "yes",
        "yes",
        "yes",
        "yes",
        "yes",
        "kiss",
        "yes",
    ] {
        let answer = game.talk(text);
        assert!(!answer.is_empty(), "no answer to {text}");
    }
    assert_eq!(game.position(), Position::new(32_202, 31_812, 8));
    game.check("LastSeal", 1);
}

fn chests(game: &mut Game) {
    game.place(Position::new(32_223, 31_868, 14));
    for y in [
        31_869, 31_872, 31_875, 31_878, 31_881, 31_884, 31_887, 31_890,
    ] {
        game.go(32_223, y - 1);
        game.pull(32_223, y, 14);
        assert_eq!(game.position(), Position::new(32_223, y, 14));
        game.go(32_223, y + 1);
    }
    let below = game.go(32_219, 31_894);
    assert_eq!(below, Position::new(32_219, 31_895, 15));
    for (x, y, item, count, name) in [
        (32_212, 31_896, 3081, 1, "StoneSkinAmulet"),
        (32_226, 31_896, 3049, 1, "StealthRing"),
        (32_212, 31_910, 3428, 1, "TowerShield"),
        (32_226, 31_910, 3281, 1, "GiantSword"),
        (32_218, 31_912, 3079, 1, "BootsOfHaste"),
        (32_220, 31_912, 3035, 100, "PlatinumCoin"),
    ] {
        // From the side of the middle of the room.
        let beside = if x < 32_219 { x + 1 } else { x - 1 };
        game.go(beside, if y < 31_900 { y + 1 } else { y - 1 });
        for told in ["You have found", "is empty"] {
            game.events();
            game.pull(x, y, 15);
            let texts = game.told();
            assert!(
                texts.iter().any(|it| it.contains(told)),
                "{name}: {texts:?}"
            );
        }
        let world = game.world.borrow();
        let count_of = |item| world.count_carried(game.player, item, None);
        // The ring goes to the finger, where it is another type.
        let worn = world.item_types().worn_form(item);
        let carried = if worn == item { 0 } else { count_of(worn) } + count_of(item);
        assert_eq!(carried, count, "{name}");
        drop(world);
        game.check(&format!("Reward.{name}"), 1);
    }
    assert_eq!(game.go(32_219, 31_913), Position::new(32_269, 31_853, 15));
    game.check("FinalBattle", 1);
    // The way out, and the doors never open again.
    let outside = Position::new(32_201, 31_845, 7);
    assert_eq!(game.go(32_264, 31_853), outside);
    game.place(Position::new(32_223, 31_871, 14));
    no_entry(game);
}

/// The first door of the seals stays shut.
fn no_entry(game: &mut Game) {
    let before = game.position();
    game.events();
    game.pull(32_223, 31_872, 14);
    assert_eq!(game.position(), before);
    let told = game.told();
    assert!(told.iter().any(|it| it.contains("sealed")), "{told:?}");
}

/// The short quests, each where it is on the map. The steps are in Lua, as
/// what they change is seen from there.
#[test]
#[ignore = "needs the content and the map"]
fn short_quests_do_what_they_say() {
    let mut game = start();
    let experience = kinetix_game::experience_for_level(100);
    let grow = format!("Game.getPlayers()[1]:addExperience({experience})");
    game.engine.run_old("grow", &grow).unwrap();
    game.run("assert(world.players()[1]:give(2854))");
    game.use_from(Spot::Body(3), 0, 2854, UseOn::Itself { window: 0 });
    let quest = |game: &Game, name: &str, value: i64| {
        let source = format!(
            "local it = world.players()[1]; local is = it:quest('{name}'); assert(is == {value}, '{name}: ' .. is)"
        );
        game.run(&source);
    };
    let set = |game: &Game, name: &str, value: i64| {
        let source = format!("world.players()[1]:set_quest('{name}', {value})");
        game.run(&source);
    };
    let stands = |game: &Game, kind: u16, x: u16, y: u16, z: u8| {
        game.types_at(Position::new(x, y, z)).contains(&kind)
    };

    // Levers that open and close, at every pull.
    for (lever, beside, wall, kind) in [
        (
            (32_573, 32_121, 7),
            (32_573, 32_122),
            (32_566, 32_119, 7),
            1270,
        ),
        (
            (32_778, 32_232, 8),
            (32_778, 32_233),
            (32_780, 32_231, 8),
            389,
        ),
    ] {
        game.near(beside.0, beside.1, lever.2);
        for closed in [true, false, true] {
            assert_eq!(stands(&game, kind, wall.0, wall.1, wall.2), closed);
            game.pull(lever.0, lever.1, lever.2);
        }
    }
    // Both levers of a bridge tell what is there, not what they were.
    for (x, y, bridge) in [
        (32_414, 32_252, true),
        (32_413, 32_230, false),
        (32_414, 32_252, true),
    ] {
        game.near(x, y + 1, 10);
        game.pull(x, y, 10);
        assert_eq!(stands(&game, 5770, 32_411, 32_232, 10), bridge);
    }
    // Rocks and magic walls that go away.
    for (lever, kind, xs, y, z) in [
        ((33_290, 31_715, 12), 1791, 33_295..=33_299, 31_677, 15),
        ((32_180, 31_633, 8), 2129, 32_186..=32_189, 31_626, 8),
        ((32_600, 32_105, 14), 1271, 32_593..=32_601, 32_104, 14),
    ] {
        assert!(xs.clone().all(|x| stands(&game, kind, x, y, z)));
        game.near(lever.0, lever.1 + 1, lever.2);
        game.pull(lever.0, lever.1, lever.2);
        assert!(!xs.clone().any(|x| stands(&game, kind, x, y, z)));
    }
    // The lighthouse.
    game.near(32_227, 32_279, 8);
    game.pull(32_227, 32_278, 8);
    assert!(stands(&game, 7767, 32_225, 32_276, 8));
    game.near(32_225, 32_284, 10);
    game.pull(32_225, 32_285, 10);
    assert!(stands(&game, 1949, 32_232, 32_276, 9));
    game.place(Position::new(32_231, 32_276, 9));
    assert_eq!(game.go(32_232, 32_276), Position::new(32_225, 32_274, 10));

    // The parchment brings demons once: what was taken is a common one.
    game.place(Position::new(33_063, 31_625, 15));
    let demons = "local came = 0
        for _, it in ipairs(Game.getSpectators(Position(33063, 31625, 15), false, false, 9, 9, 9, 9)) do
            if it:isMonster() then came = came + 1; it:remove() end
        end
        assert(came == ";
    let from = Position::new(33_063, 31_624, 15);
    game.take(2819, from);
    game.script(&format!("{demons}4, came)"));
    assert_eq!(
        game.world.borrow().count_carried(game.player, 2819, None),
        1
    );
    game.throw(2819, from);
    game.take(2819, from);
    game.script(&format!("{demons}0, came)"));

    // Things used on others.
    let lens = Position::new(32_592, 31_645, 2);
    game.near(32_592, 31_646, 2);
    set(&game, "U8_1.ToBlindTheEnemy.Questline", 1);
    game.give(3463, 1);
    game.use_type_on(3463, 132, lens);
    quest(&game, "U8_1.ToBlindTheEnemy.Questline", 2);
    assert!(!stands(&game, 132, 32_592, 31_645, 2));
    game.live(61_000);
    assert!(stands(&game, 132, 32_592, 31_645, 2));

    let here = Position::new(32_369, 32_241, 7);
    game.place(here);
    let hunt = "U8_7.SpiritHunters.";
    set(&game, &format!("{hunt}Mission01"), 3);
    game.give(4050, 1);
    let body = here.offset(1, 0, 0).unwrap();
    for caught in 0..3 {
        game.run(&format!(
            "assert(world.create(5993, 1, world.position({}, {}, {})))",
            body.x, body.y, body.z
        ));
        game.use_type_on(4050, 5993, body);
        quest(&game, &format!("{hunt}CharmUse"), 1);
        quest(&game, &format!("{hunt}GhostUse"), caught);
        assert!(!game.types_at(body).contains(&5993));
    }

    // The monsters some wait for, out of the protection of a temple.
    game.place(Position::new(32_230, 32_276, 9));
    set(&game, "U8_1.TowerDefenceQuest.Questline", 2);
    set(&game, "U8_2.TheThievesGuildQuest.Mission04", 3);
    for name in ["Goblin Leader", "Nomad", "Renegade Orc"] {
        game.script(&format!(
            "local prey = assert(Game.createMonster('{name}', Position(32231, 32276, 9), true, true))
             doTargetCombatHealth(Player('Tester'), prey, COMBAT_HOLYDAMAGE, -9999, -9999)"
        ));
        game.engine.settle(game.now);
        game.live(500);
    }
    quest(&game, "U8_1.TowerDefenceQuest.Questline", 3);
    quest(&game, "U8_2.TheThievesGuildQuest.Mission04", 4);
    quest(&game, "U8_54.AnUneasyAlliance.QuestDoor", 1);

    // Places that lead elsewhere.
    game.place(Position::new(33_658, 31_657, 7));
    assert_eq!(game.go(33_657, 31_657), Position::new(33_657, 31_658, 8));
    let hoist = "U8_0.TheIceIslands.FormorgarMinesHoist";
    game.place(Position::new(32_157, 31_125, 10));
    assert_eq!(game.go(32_157, 31_126), Position::new(32_157, 31_125, 10));
    set(&game, &format!("{hoist}Skeleton"), 1);
    set(&game, &format!("{hoist}Chest"), 1);
    // The lever of the map is pulled.
    assert_eq!(game.go(32_157, 31_126), Position::new(32_157, 31_125, 9));
    assert_eq!(game.go(32_157, 31_126), Position::new(32_157, 31_125, 10));
    game.near(32_171, 32_440, 7);
    game.pull(32_171, 32_439, 7);
    assert_eq!(game.position(), Position::new(32_172, 32_439, 8));

    // A door for who has the deer to fetch.
    let door = Position::new(32_660, 32_192, 8);
    game.near(32_660, 32_193, 8);
    let before = game.position();
    game.pull(door.x, door.y, door.z);
    assert_eq!(game.position(), before);
    set(&game, "U8_1.TheTravellingTrader.Mission02", 3);
    game.pull(door.x, door.y, door.z);
    assert_eq!(game.position(), door);
    game.place(before);
    assert!(stands(&game, 1642, door.x, door.y, door.z), "it closes");
}

/// What one uses, carries or steps on in the other short quests.
#[test]
#[ignore = "needs the content and the map"]
fn things_and_places_of_short_quests() {
    let mut game = start();
    let experience = kinetix_game::experience_for_level(100);
    let grow = format!("Game.getPlayers()[1]:addExperience({experience})");
    game.engine.run_old("grow", &grow).unwrap();
    game.run("assert(world.players()[1]:give(2854))");
    game.use_from(Spot::Body(3), 0, 2854, UseOn::Itself { window: 0 });
    let quest = |game: &Game, name: &str, value: i64| {
        let source = format!(
            "local is = world.players()[1]:quest('{name}'); assert(is == {value}, '{name}: ' .. is)"
        );
        game.run(&source);
    };
    let set = |game: &Game, name: &str, value: i64| {
        let source = format!("world.players()[1]:set_quest('{name}', {value})");
        game.run(&source);
    };

    set(&game, "U8_54.SeaOfLight.Questline", 8);
    set(&game, "U8_1.TibiaTales.UltimateBoozeQuest", 1);
    // Things used on what lies on the ground: thing, on, becomes, on becomes.
    let ground = Position::new(32_231, 32_276, 9);
    for (item, on, item_then, on_then) in [
        (3736, 10_297, None, 22_008),
        (138, 5538, Some(136), 5538),
        (9698, 9695, Some(9699), 9695),
    ] {
        game.place(Position::new(32_230, 32_276, 9));
        game.give(item, 1);
        game.run(&format!(
            "assert(world.create({on}, 1, world.position(32231, 32276, 9)))"
        ));
        game.use_type_on(item, on, ground);
        assert_eq!(game.carried(item), 0);
        if let Some(then) = item_then {
            assert_eq!(game.carried(then), 1);
        }
        assert!(game.types_at(ground).contains(&on_then));
        game.run(&format!(
            "assert(world.tile(world.position(32231, 32276, 9)):item({on_then}):remove())"
        ));
    }
    quest(&game, "U8_54.SeaOfLight.Questline", 9);
    quest(&game, "U8_1.TibiaTales.UltimateBoozeQuest", 2);

    // Four sheets, one of them twice, and the piano.
    game.stand_beside(Position::new(32_406, 32_794, 9));
    let before = game.position();
    game.pull(32_406, 32_794, 9);
    assert_eq!(game.position(), before);
    for (sheet, stays) in [(6087, 0), (6088, 0), (6089, 0), (6090, 0), (6090, 1)] {
        game.give(sheet, 1);
        game.use_from(BAG, 0, sheet, UseOn::Itself { window: 1 });
        game.live(1_000);
        assert_eq!(game.carried(sheet), stays);
    }
    game.pull(32_406, 32_794, 9);
    assert_eq!(game.position(), Position::new(32_402, 32_794, 9));
    for book in [9093, 11_541, 19_065] {
        game.give(book, 1);
        game.use_from(BAG, 0, book, UseOn::Itself { window: 1 });
        game.live(1_000);
    }

    // Places used once for each player.
    for (name, from, to, x, y, z, gives) in [
        (
            "U7_4.DjinnWar.EfreetFaction.Mission02",
            1,
            2,
            33_109,
            32_530,
            3,
            3233,
        ),
        (
            "U8_54.AnUneasyAlliance.Questline",
            3,
            4,
            33_155,
            31_297,
            3,
            0,
        ),
    ] {
        set(&game, name, from);
        game.near(x, y + 1, z);
        for _ in 0..2 {
            game.pull(x, y, z);
            quest(&game, name, to);
        }
        assert_eq!(game.carried(gives), u32::from(gives > 0));
    }
    game.live(11_000);
    let ball = Position::new(33_155, 31_297, 3);
    assert!(game.types_at(ball).contains(&10_186), "it goes out again");

    // Tiles.
    let brother = "U10_80.TheLostBrotherQuest";
    set(&game, brother, 1);
    game.place(Position::new(32_959, 32_674, 4));
    quest(&game, brother, 2);
    game.place(Position::new(32_517, 32_909, 7));
    assert_eq!(game.position(), Position::new(32_519, 32_914, 7));
    let grate = Position::new(32_482, 32_170, 14);
    game.place(Position::new(32_468, 32_119, 14));
    assert!(game.types_at(grate).contains(&435));
    game.place(Position::new(33_150, 32_864, 7));
    assert_eq!(game.position(), Position::new(33_147, 32_864, 7));
    assert!(!game.types_at(grate).contains(&435));
    let pot = game
        .types_at(Position::new(33_145, 32_862, 7))
        .contains(&3465);
    game.place(Position::new(33_148, 32_864, 7));
    let to = if pot {
        (33_151, 32_864)
    } else {
        (33_145, 32_863)
    };
    assert_eq!(game.position(), Position::new(to.0, to.1, 7));
    for (from, to) in [
        ((32_966, 32_626, 5), (32_968, 32_626, 5)),
        ((32_968, 32_629, 7), (32_968, 32_631, 8)),
        ((32_967, 32_630, 8), (32_971, 32_620, 8)),
    ] {
        game.place(Position::new(from.0, from.1, from.2));
        assert_eq!(game.position(), Position::new(to.0, to.1, to.2));
    }
}

/// Three more players, beside the first.
fn team(game: &Game) -> Vec<CreatureId> {
    let mut team = vec![game.player];
    for name in ["Second", "Third", "Fourth"] {
        let mut player = Player::default();
        player.level = 20;
        player.capacity = 1_000_000;
        let mut member = Creature::new(name, game.position(), 100);
        member.kind = CreatureKind::Player(Box::new(player));
        team.push(game.world.borrow_mut().add_creature(member));
    }
    team
}

/// The two that take four players at once.
#[test]
#[ignore = "needs the content and the map"]
fn teams_of_four_go_together_or_not_at_all() {
    let mut game = start();
    let team = team(&game);
    // Promoted ones are of the same vocation. The paladin stands by the lever.
    for (vocation, &member) in [7, 5, 6, 8].into_iter().zip(&team) {
        let mut world = game.world.borrow_mut();
        let member = world.creature_mut(member).unwrap().player_mut().unwrap();
        member.vocation = vocation;
    }
    let stand = |game: &Game, places: [(u16, u16, u8); 4]| {
        for (&member, (x, y, z)) in team.iter().zip(places) {
            let place = Position::new(x, y, z);
            game.world.borrow_mut().teleport(member, place).unwrap();
        }
        game.engine.settle(game.now);
    };
    let places = |game: &Game| -> Vec<Position> {
        team.iter().map(|&member| game.place_of(member)).collect()
    };

    // The desert: each on the tile of the vocation, with the sacrifices.
    let tiles = [
        (32_673, 32_085, 8),
        (32_677, 32_089, 8),
        (32_669, 32_089, 8),
        (32_673, 32_093, 8),
    ];
    stand(&game, tiles);
    let before = places(&game);
    let altars = [
        (3059, 32_679, 32_089),
        (3585, 32_667, 32_089),
        (3349, 32_673, 32_083),
        (3264, 32_673, 32_094),
    ];
    for (count, (item, x, y)) in altars.into_iter().enumerate() {
        // Pulled with some missing, whatever way the lever is.
        game.pull(32_673, 32_086, 8);
        assert!(!game.told().is_empty());
        assert_eq!(places(&game), before, "with {count} sacrifices");
        game.lay(item, 1, Position::new(x, y, 8));
    }
    game.pull(32_673, 32_086, 8);
    let to = [32_670, 32_671, 32_673, 32_672].map(|x| Position::new(x, 32_071, 8));
    assert_eq!(places(&game), to);
    for (item, x, y) in altars {
        assert!(!game.types_at(Position::new(x, y, 8)).contains(&item));
    }

    // The Annihilator: not below the level, once with it, not twice.
    let tiles = [33_225, 33_224, 33_223, 33_222].map(|x| (x, 31_671, 13));
    stand(&game, tiles);
    let before = places(&game);
    game.pull(33_226, 31_671, 13);
    assert_eq!(places(&game), before);
    game.script(&format!(
        "for _, it in ipairs(Game.getPlayers()) do it:addExperience({}) end",
        kinetix_game::experience_for_level(100)
    ));
    game.pull(33_226, 31_671, 13);
    let to = [33_222, 33_221, 33_220, 33_219].map(|x| Position::new(x, 31_659, 13));
    assert_eq!(places(&game), to);
    game.script(
        "local demons = 0
         for _, it in ipairs(Game.getSpectators(Position(33221, 31659, 13), false, false, 6, 6, 6, 6)) do
             if it:isMonster() and it:getName() == 'Angry Demon' then demons = demons + 1 end
         end
         assert(demons == 6, demons)",
    );
    stand(&game, tiles);
    game.pull(33_226, 31_671, 13);
    assert_eq!(places(&game), before, "one team a day");
}

/// Portals, tiles and stairs of the medium quests: where each leads, before
/// and after its mission.
#[test]
#[ignore = "needs the content and the map"]
fn medium_quests_lead_where_they_should() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();

    // Portals that only a mission opens, and what each of them takes.
    let society = "U7_6.ExplorerSociety.";
    let closed = Position::new(32_369, 32_241, 7);
    for (mission, from, to, step) in [
        (
            "TheAstralPortals",
            (32_665, 32_736, 6),
            (32_498, 31_622, 6),
            56,
        ),
        (
            "TheAstralPortals",
            (32_497, 31_622, 6),
            (32_665, 32_735, 6),
            56,
        ),
        ("TheIceMusic", (32_358, 32_807, 6), (32_320, 31_137, 6), 62),
        ("TheIceMusic", (32_321, 31_137, 6), (32_359, 32_807, 6), 62),
    ] {
        game.begin(&format!("{society}{mission}"), step);
        game.begin(&format!("{society}QuestLine"), step);
        game.place(closed);
        assert_ne!(game.enter(from.0, from.1, from.2), to, "without a pearl");
        game.give(5021, 1);
        assert_eq!(game.enter(from.0, from.1, from.2), to);
        assert_eq!(game.carried(5021), 0);
    }
    let sled = (32_367, 31_058, 7);
    game.begin("U8_0.TheIceIslands.Mission06", 9);
    assert_ne!(game.enter(sled.0, sled.1, sled.2), (32_407, 31_067, 7));
    game.give(3582, 1);
    assert_eq!(game.enter(sled.0, sled.1, sled.2), (32_407, 31_067, 7));

    let apes = "U7_6.TheApeCity.";
    let (snakes, inside) = ((32_839, 32_533, 9), (32_749, 32_536, 10));
    assert_ne!(game.enter(snakes.0, snakes.1, snakes.2), inside);
    game.begin(&format!("{apes}Questline"), 17);
    assert_eq!(game.enter(snakes.0, snakes.1, snakes.2), inside);

    let children = "U8_54.ChildrenOfTheRevolution.";
    assert_ne!(game.enter(33_356, 31_124, 7), (33_261, 31_077, 8));
    game.begin(&format!("{children}teleportAccess"), 1);
    for (from, to) in [
        ((33_356, 31_124, 7), (33_261, 31_077, 8)),
        ((33_261, 31_076, 8), (33_356, 31_126, 7)),
        // The Cursed Crystal.
        ((31_973, 32_905, 11), (31_971, 32_904, 10)),
        ((31_973, 32_905, 10), (31_975, 32_911, 9)),
        ((32_009, 32_928, 9), (32_009, 32_929, 10)),
        ((32_009, 32_928, 10), (32_009, 32_929, 9)),
        // The Spike.
        ((32_234, 32_604, 9), (32_243, 32_619, 9)),
        ((32_223, 32_606, 15), (32_237, 32_605, 15)),
        // The Paradox Tower.
        ((32_477, 31_905, 7), (32_478, 31_908, 7)),
        ((32_487, 31_928, 7), (32_566, 31_959, 1)),
        // The Sea Serpent, the Outlaw Camp and Draconia.
        ((31_943, 31_046, 7), (31_943, 31_045, 2)),
        ((31_943, 31_046, 2), (31_943, 31_044, 7)),
        ((32_619, 32_248, 6), (32_619, 32_249, 8)),
        ((32_815, 31_599, 9), (32_818, 31_599, 9)),
        // The portal of the Shattered Isles without its mushrooms.
        ((31_919, 32_600, 10), (31_919, 32_596, 10)),
    ] {
        assert_eq!(game.enter(from.0, from.1, from.2), to, "{from:?}");
    }
    for (kind, x, y) in [
        (3723, 31_918, 32_598),
        (3725, 31_918, 32_599),
        (3732, 31_920, 32_598),
        (3728, 31_920, 32_599),
    ] {
        game.put(kind, (x, y, 10));
    }
    assert_eq!(game.enter(31_919, 32_600, 10), (31_916, 32_607, 10));
    game.put(3206, (32_816, 31_601, 9));
    assert_eq!(game.enter(32_815, 31_599, 9), (32_701, 31_639, 6));

    // Tiles that a mission sends to, once each.
    for (quest, from, to, x, y, z) in [
        (
            "U8_54.ChildrenOfTheRevolution.Questline",
            4,
            5,
            33_177,
            31_193,
            7,
        ),
        ("U8_0.TheIceIslands.Questline", 30, 31, 32_455, 31_166, 12),
        ("U8_1.SecretService.TBIMission03", 1, 2, 32_640, 32_735, 7),
        (
            "U8_54.UnnaturalSelection.Mission05",
            0,
            0,
            32_982,
            31_431,
            1,
        ),
    ] {
        game.enter(x, y, z);
        game.is(quest, 0);
        game.begin(quest, from);
        game.near(x, y + 2, z);
        game.enter(x, y, z);
        game.is(quest, to);
    }
    game.begin(&format!("{children}Questline"), 7);
    game.begin(&format!("{children}Mission02"), 1);
    for (x, y, z) in [
        (33_229, 31_157, 7),
        (33_230, 31_157, 7),
        (33_228, 31_151, 8),
        (33_257, 31_174, 7),
    ] {
        game.enter(x, y, z);
    }
    game.is(&format!("{children}Mission02"), 4);
    game.begin(&format!("{apes}Questline"), 7);
    game.enter(33_305, 32_861, 13);
    game.is(&format!("{apes}ParchmentDecyphering"), 1);

    // The skull that sees the world, and the dance.
    let selection = "U8_54.UnnaturalSelection.";
    game.begin(&format!("{selection}Mission02"), 1);
    game.enter(33_263, 31_834, 1);
    game.is(&format!("{selection}Mission02"), 1);
    game.give(10_159, 1);
    game.near(32_230, 32_276, 9);
    for (step, (x, y, z)) in (1..).zip([
        (33_263, 31_834, 1),
        (32_711, 31_668, 1),
        (32_537, 31_772, 1),
        (33_216, 32_450, 1),
        (33_149, 32_845, 2),
        (32_588, 32_801, 4),
        (32_346, 32_808, 2),
        (32_789, 31_238, 3),
        (32_236, 31_096, 2),
        (32_344, 32_265, 0),
        (32_316, 31_752, 0),
    ]) {
        game.is(&format!("{selection}Mission02"), step);
        game.enter(x, y, z);
    }
    game.is(&format!("{selection}Mission02"), 12);
    game.begin(&format!("{selection}DanceStatus"), 1);
    let dance = [
        (0, 0),
        (-1, 1),
        (0, 0),
        (1, 1),
        (0, 0),
        (0, 1),
        (-1, 0),
        (0, -1),
        (1, 0),
        (0, -1),
        (0, 0),
        (-1, -1),
        (0, 0),
        (1, -1),
        (0, 0),
        (0, -1),
    ];
    let middle = Position::new(32_991, 31_497, 1);
    // A wrong step begins it again.
    for (x, y) in [(0, 0), (1, 1)].into_iter().chain(dance) {
        game.place(middle.offset(x, y, 0).unwrap());
    }
    game.is(&format!("{selection}Mission03"), 3);
    game.is(&format!("{selection}Questline"), 7);
    complaints.none();
}

/// What the medium quests give, take and change on the map.
#[test]
#[ignore = "needs the content and the map"]
fn medium_quests_give_and_take() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();

    // Things found once, at the step of the mission.
    for (quest, from, to, (x, y, z), gives) in [
        (
            "U7_6.ExplorerSociety.JoiningTheExplorers",
            1,
            3,
            (32_598, 31_934, 15),
            4834,
        ),
        (
            "U7_6.ExplorerSociety.TheLizardUrn",
            27,
            28,
            (32_957, 32_834, 8),
            4847,
        ),
        (
            "U7_6.ExplorerSociety.TheBonelordSecret",
            30,
            31,
            (33_308, 32_279, 12),
            173,
        ),
        (
            "U7_6.ExplorerSociety.TheOrcPowder",
            33,
            34,
            (32_967, 31_719, 2),
            13_974,
        ),
        (
            "U7_6.ExplorerSociety.TheElvenPoetry",
            36,
            37,
            (32_704, 31_605, 14),
            4844,
        ),
        (
            "U7_6.ExplorerSociety.TheMemoryStone",
            39,
            40,
            (33_152, 31_640, 11),
            4841,
        ),
        (
            "U7_6.ExplorerSociety.TheSpectralDress",
            48,
            49,
            (32_259, 31_949, 14),
            4836,
        ),
        (
            "U7_6.ExplorerSociety.CalassaQuest",
            1,
            2,
            (31_937, 32_771, 13),
            21_378,
        ),
        (
            "U8_54.ChildrenOfTheRevolution.Questline",
            9,
            10,
            (33_318, 31_410, 8),
            10_183,
        ),
        (
            "U7_24.ThePostmanMissions.Mission08",
            1,
            2,
            (32_514, 32_248, 8),
            3219,
        ),
        (
            "U10_70.TheCursedCrystal.SheetOfPaper",
            0,
            1,
            (31_974, 32_907, 8),
            2820,
        ),
        (
            "U10_70.TheCursedCrystal.SmallCrystalBell",
            0,
            1,
            (32_031, 32_914, 8),
            21_554,
        ),
        (
            "U10_70.TheCursedCrystal.Oneeyedjoe",
            0,
            1,
            (32_022, 32_918, 10),
            21_504,
        ),
        (
            "U10_80.TheGreatDragonHunt.WarriorSkeleton",
            0,
            1,
            (33_007, 32_607, 8),
            5882,
        ),
        ("U6_4.OutlawCampQuest", 0, 1, (32_620, 32_198, 10), 3295),
    ] {
        if from > 0 {
            game.touch(x, y, z);
            assert_eq!(game.carried(gives), 0, "{quest} before its time");
            game.begin(quest, from);
        }
        for _ in 0..2 {
            game.events();
            game.touch(x, y, z);
            let told = game.told();
            assert_eq!(game.carried(gives), 1, "{quest}: {told:?}");
            game.is(quest, to);
        }
    }
    game.is("U7_6.ExplorerSociety.QuestLine", 48);
    let society = "U7_6.ExplorerSociety.";
    game.begin(&format!("{society}QuestLine"), 57);
    game.begin(&format!("{society}TheIslandofDragons"), 57);
    game.touch(32_321, 31_455, 9);
    game.is(&format!("{society}TheIslandofDragons"), 58);

    // Things used on something of the map: thing, on, where, quest, from, to
    // and how many of it are left.
    for (item, on, place, quest, from, to, left) in [
        (
            4842,
            2199,
            (32_754, 32_559, 9),
            "TheRuneWritings",
            42,
            43,
            0,
        ),
        (7242, 0, (32_078, 31_217, 7), "TheIceMusic", 60, 61, 0),
    ] {
        game.begin(&format!("{society}{quest}"), from);
        game.begin(&format!("{society}QuestLine"), from);
        let on = if on == 0 {
            *game
                .types_at(Position::new(place.0, place.1, place.2))
                .last()
                .unwrap()
        } else {
            on
        };
        assert_eq!(game.apply(item, on, place), left);
        game.is(&format!("{society}{quest}"), to);
        game.is(&format!("{society}QuestLine"), to);
    }
    // On the ground of a cave: what is used, on what, and what each becomes.
    let ground = (32_231, 32_276, 9);
    let islands = "U8_0.TheIceIslands.";
    let fool = "U8_1.WhatAFoolishQuest.";
    let spike = "U10_20.SpikeTaskQuest.";
    // Another one would go around the neck, instead of to the backpack.
    game.give(3081, 1);
    for (item, on, quest, from, to, item_then, on_then) in [
        (
            4867,
            3874,
            format!("{society}ThePlantCollection"),
            18,
            19,
            4868,
            3874,
        ),
        (
            4863,
            4992,
            format!("{society}TheButterflyHunt"),
            9,
            10,
            4864,
            0,
        ),
        (
            4872,
            4994,
            format!("{society}TheIceDelivery"),
            6,
            7,
            4872,
            4994,
        ),
        (7243, 1079, format!("{islands}Mission03"), 0, 2, 7244, 1079),
        (117, 116, format!("{fool}Questline"), 8, 8, 118, 116),
        (127, 129, format!("{fool}Contract"), 0, 0, 0, 128),
        (
            7140,
            7142,
            "U8_0.BarbarianTest.Questline".into(),
            4,
            4,
            7141,
            7142,
        ),
        (
            7141,
            7174,
            "U8_0.BarbarianTest.Questline".into(),
            4,
            4,
            7140,
            7175,
        ),
        (
            939,
            3496,
            "U8_2.TheHuntForTheSeaSerpent.QuestLine".into(),
            1,
            1,
            0,
            3496,
        ),
        (
            7532,
            7538,
            "U8_1.KosheiTheDeathless.RewardDoor".into(),
            0,
            1,
            0,
            7538,
        ),
        (
            27_263,
            7821,
            "U11_50.HiddenThreats.QuestLine".into(),
            1,
            1,
            27_266,
            7821,
        ),
        (
            27_265,
            27_266,
            "U11_50.HiddenThreats.QuestLine".into(),
            1,
            1,
            0,
            27_267,
        ),
        (
            27_267,
            3458,
            "U11_50.HiddenThreats.QuestLine".into(),
            1,
            1,
            27_268,
            3458,
        ),
        (
            19_204,
            19_208,
            format!("{spike}Spike_Upper_Pacifier_Main"),
            0,
            1,
            19_204,
            19_213,
        ),
        (
            19_204,
            19_208,
            format!("{spike}Spike_Upper_Pacifier_Main"),
            6,
            7,
            0,
            19_213,
        ),
        (
            19_203,
            19_211,
            format!("{spike}Spike_Upper_Pacifier_Main"),
            7,
            7,
            19_203,
            19_211,
        ),
        (
            19_207,
            19_217,
            format!("{spike}Spike_Middle_Charge_Main"),
            0,
            0,
            19_216,
            19_379,
        ),
        (
            19_218,
            19_217,
            format!("{spike}Spike_Middle_Charge_Main"),
            0,
            1,
            0,
            19_379,
        ),
        (
            19_214,
            19_215,
            format!("{spike}Spike_Middle_Mushroom_Main"),
            0,
            1,
            19_214,
            19_215,
        ),
        (
            11_466,
            21_504,
            "U10_70.TheCursedCrystal.Questline".into(),
            0,
            0,
            21_505,
            0,
        ),
        (
            21_505,
            21_507,
            "U10_70.TheCursedCrystal.Questline".into(),
            0,
            2,
            21_506,
            0,
        ),
    ] {
        game.begin(&quest, from);
        if quest.contains("ExplorerSociety") {
            game.begin(&format!("{society}QuestLine"), from);
        }
        game.begin(&format!("{islands}Questline"), 6);
        if quest.ends_with("Contract") {
            game.begin(&format!("{fool}Questline"), 29);
        }
        game.place(Position::new(32_230, 32_276, 9));
        game.run(
            "local at = world.position(32231, 32276, 9)
            for _, it in ipairs(world.tile(at):items()) do if it:type() ~= 429 then it:remove() end end",
        );
        game.put(on, ground);
        game.run("for _, it in ipairs(world.players()[1]:worn(3):contents()) do it:remove() end");
        game.give(item, 1);
        game.use_type_on(item, on, Position::new(ground.0, ground.1, ground.2));
        game.is(&quest, to);
        if item_then == 0 {
            assert_eq!(game.carried(item), 0, "{item} on {on}");
        } else {
            assert_eq!(game.carried(item_then), 1, "{item} on {on}");
        }
        assert_eq!(game.has(on, 32_231, 32_276, 9), on == on_then, "{on} stays");
        assert!(
            on_then == 0 || game.has(on_then, 32_231, 32_276, 9),
            "{on} becomes {on_then}"
        );
    }
    complaints.none();
}

/// Levers, stairs and walls of the medium quests.
#[test]
#[ignore = "needs the content and the map"]
fn medium_quests_change_the_map() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();

    // The Paradox Tower, from the skulls of the hill to the four chests.
    let ladder = 1948;
    assert_eq!(game.enter(32_566, 31_957, 1), (32_566, 31_957, 1));
    for x in [32_563, 32_565, 32_567, 32_569] {
        game.put(3114, (x, 31_957, 1));
    }
    game.enter(32_566, 31_959, 1);
    assert_eq!(game.enter(32_566, 31_957, 1), (32_479, 31_923, 7));
    assert_eq!(game.enter(32_481, 31_905, 7), (32_481, 31_905, 7));
    assert!(game.has(1947, 32_478, 31_902, 7), "the stairs");
    game.enter(32_478, 31_908, 7);
    assert!(game.has(1791, 32_478, 31_902, 7), "the stone is back");
    let row = |y, z, kinds: [u16; 6]| {
        kinds
            .into_iter()
            .zip(32_476..)
            .map(move |(kind, x)| (kind, (x, y, z)))
    };
    for (lever, stairs, wants) in [
        (
            (32_479, 31_905, 6),
            (32_476, 31_904, 6),
            row(31_900, 6, [2773, 2773, 2772, 2772, 2773, 2772]).collect::<Vec<_>>(),
        ),
        (
            (32_479, 31_905, 4),
            (32_476, 31_904, 4),
            row(31_900, 4, [3593, 3587, 3590, 3585, 3592, 3589]).collect(),
        ),
        (
            (32_478, 31_904, 3),
            (32_479, 31_904, 3),
            vec![(3537, (32_478, 31_903, 3)), (3543, (32_479, 31_903, 3))],
        ),
    ] {
        for (kind, (x, y, z)) in wants {
            if game.has(kind, x, y, z) {
                continue;
            }
            game.touch(lever.0, lever.1, lever.2);
            assert!(!game.has(ladder, stairs.0, stairs.1, stairs.2), "too early");
            if kind == 2772 || kind == 2773 {
                game.touch(x, y, z);
            } else {
                game.put(kind, (x, y, z));
            }
        }
        for there in [true, false] {
            game.touch(lever.0, lever.1, lever.2);
            assert_eq!(
                game.has(ladder, stairs.0, stairs.1, stairs.2),
                there,
                "{lever:?}"
            );
        }
    }
    game.touch(32_481, 31_904, 5);
    game.live(3_000);
    game.script(
        "local came = 0
         for _, it in ipairs(Game.getSpectators(Position(32479, 31900, 5), false, false, 3, 3, 1, 1)) do
             if it:isMonster() then came = came + 1; it:teleportTo(Position(32476, 31900, 5)) end
         end
         assert(came == 1, came)",
    );
    game.engine.settle(game.now);
    assert!(
        game.has(ladder, 32_478, 31_904, 5),
        "the ghoul brings the ladder"
    );
    game.live(101_000);
    assert!(!game.has(ladder, 32_478, 31_904, 5));
    assert!(game.has(9125, 32_481, 31_904, 5));
    game.enter(32_477, 31_902, 1);
    assert_eq!(game.position(), Position::new(32_477, 31_902, 1));
    game.is("U7_24.TheParadoxTower.Reward.Wand", 1);
    game.is("U7_24.TheParadoxTower.Reward.Egg", 0);

    // Children of the Revolution: two of the levers solve it.
    let children = "U8_54.ChildrenOfTheRevolution.";
    game.begin(&format!("{children}Questline"), 13);
    game.apply(10_189, 9125, (33_349, 31_125, 5));
    game.is(&format!("{children}Questline"), 14);
    game.touch(33_349, 31_125, 5);
    game.touch(33_349, 31_127, 5);
    game.is(&format!("{children}Questline"), 17);
    game.live(6_000);
    assert!(game.has(9125, 33_349, 31_125, 5));
    // The door of Zalamon.
    game.place(Position::new(33_348, 31_413, 8));
    let outside = game.position();
    game.pull(33_348, 31_412, 8);
    assert_eq!(game.position(), outside);
    game.begin("U8_54.TheNewFrontier.Mission08", 2);
    game.pull(33_348, 31_412, 8);
    assert_eq!(game.position(), Position::new(33_348, 31_412, 8));
    game.place(outside);
    assert!(game.has(9874, 33_348, 31_412, 8), "it closes");

    // The gate of the ape city: the lever outside waits for six others.
    let wall = (32_864, 32_556, 11);
    assert!(game.has(1563, wall.0, wall.1, wall.2));
    game.touch(32_862, 32_557, 11);
    assert!(game.has(1563, wall.0, wall.1, wall.2));
    for (x, y) in [
        (32_891, 32_590),
        (32_843, 32_649),
        (32_808, 32_613),
        (32_775, 32_583),
        (32_756, 32_494),
        (32_799, 32_556),
    ] {
        game.touch(x, y, 11);
        assert!(game.has(2773, x, y, 11));
    }
    game.touch(32_862, 32_557, 11);
    assert!(!game.has(1563, wall.0, wall.1, wall.2));
    game.live(11_000);
    assert!(game.has(1563, wall.0, wall.1, wall.2));
    for (x, y) in [
        (32_792, 32_527),
        (32_823, 32_525),
        (32_876, 32_584),
        (32_744, 32_586),
    ] {
        game.apply(4835, 4995, (x, y, 10));
        assert!(game.has(4996, x, y, 10));
    }
    assert_eq!(game.enter(32_854, 32_544, 10), (32_885, 32_632, 11));

    // Draconia, the Demon Helmet and Koshei.
    for (lever, kind, at) in [
        ((32_792, 31_595, 7), 1282, (32_792, 31_581, 7)),
        ((32_792, 31_579, 7), 1772, (32_790, 31_594, 7)),
        ((33_330, 31_574, 15), 1842, (33_314, 31_575, 15)),
    ] {
        for closed in [true, false, true] {
            assert_eq!(game.has(kind, at.0, at.1, at.2), closed, "{lever:?}");
            game.touch(lever.0, lever.1, lever.2);
        }
    }
    game.place(Position::new(33_315, 31_575, 15));
    let led = game.go(33_316, 31_574);
    assert_eq!(led, Position::new(33_328, 31_592, 14));

    // The shrine of a monk, for who is not one.
    let way = "U14_15.TheWayOfTheMonk.";
    game.touch(32_046, 31_861, 5);
    game.is(&format!("{way}DawnportFirstShrine"), 1);
    // Hunts: the husky pays for each, the dragons only in their lair.
    game.place(Position::new(32_230, 32_276, 9));
    for name in ["Husky", "Husky", "Dragon", "Black Knight"] {
        game.begin("U8_1.SecretService.AVINMission04", 1);
        game.script(&format!(
            "local prey = assert(Game.createMonster('{name}', Position(32231, 32276, 9), true, true))
             doTargetCombatHealth(Player('Tester'), prey, COMBAT_LIFEDRAIN, -99999, -99999)"
        ));
        game.engine.settle(game.now);
        game.live(500);
    }
    game.is("U8_0.TheIceIslands.HuskyKill", 2);
    game.is("U10_80.TheGreatDragonHunt.DragonCounter", 0);
    game.is("U8_1.SecretService.AVINMission04", 2);
    complaints.none();
}

/// The disguises, dives, ambushes and other rarer steps of the medium quests.
#[test]
#[ignore = "needs the content and the map"]
fn medium_quests_do_the_rest() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();
    let cave = Position::new(32_230, 32_276, 9);
    let empty = |game: &Game| {
        game.run("for _, it in ipairs(world.players()[1]:worn(3):contents()) do it:remove() end");
    };
    let monsters = |game: &Game, x: u16, y: u16, z: u8, name: &str| -> usize {
        let world = game.world.borrow();
        let around = (x - 9..=x + 9).flat_map(|x| (y - 9..=y + 9).map(move |y| (x, y)));
        around
            .flat_map(|(x, y)| world.creatures_at(Position::new(x, y, z)))
            .filter(|&id| world.creature(id).is_some_and(|it| &*it.name == name))
            .count()
    };

    // With a light, a ring and an amulet on, what comes goes to the backpack.
    game.give(2920, 1);
    game.give(3092, 1);
    game.give(3081, 1);

    // Things used by themselves, and what the player looks like then.
    for (item, look, gives) in [
        (7865, 66, 0),
        (397, 137, 0),
        (144, 65, 144),
        (897, 0, 9598),
        (898, 0, 9596),
        (899, 0, 9594),
        (3218, 0, 0),
    ] {
        empty(&game);
        game.give(item, 1);
        game.use_alone(item);
        game.live(1_000);
        if look > 0 {
            game.run(&format!(
                "local is = world.players()[1]:look(); assert(is == {look}, '{item} ' .. is)"
            ));
            game.script("Game.getPlayers()[1]:removeCondition(CONDITION_OUTFIT)");
        }
        assert_eq!(game.carried(item), u32::from(gives == item), "{item}");
        assert!(gives == 0 || game.carried(gives) == 1, "{item}");
    }

    // Things used on a place of the map: quest, from and to.
    let fool = "U8_1.WhatAFoolishQuest.";
    let islands = "U8_0.TheIceIslands.";
    let service = "U8_1.SecretService.";
    game.begin(&format!("{islands}Questline"), 39);
    for (item, place, quest, from, to) in [
        (
            349,
            (32_020, 31_439, 1),
            format!("{service}TBIMission05"),
            1,
            2,
        ),
        (
            350,
            (32_908, 32_112, 7),
            format!("{service}CGBMission03"),
            1,
            2,
        ),
        (
            3217,
            (31_948, 31_711, 6),
            "U7_24.ThePostmanMissions.Mission09".into(),
            2,
            3,
        ),
        (
            7873,
            (32_598, 32_381, 10),
            "U8_2.TheThievesGuildQuest.Mission08".into(),
            1,
            2,
        ),
        (
            7289,
            (32_138, 31_113, 14),
            format!("{islands}Obelisk01"),
            0,
            5,
        ),
        (
            7289,
            (32_119, 30_992, 14),
            format!("{islands}Obelisk02"),
            0,
            5,
        ),
        (
            7289,
            (32_180, 31_069, 14),
            format!("{islands}Obelisk03"),
            0,
            5,
        ),
        (
            7289,
            (32_210, 31_027, 14),
            format!("{islands}Obelisk04"),
            0,
            5,
        ),
        (121, (32_312, 31_754, 7), format!("{fool}Questline"), 17, 17),
        (142, (33_062, 32_431, 2), format!("{fool}Questline"), 34, 34),
        (
            4835,
            (32_858, 32_526, 11),
            "U7_6.TheApeCity.Questline".into(),
            17,
            17,
        ),
    ] {
        empty(&game);
        game.begin(&quest, from);
        let on = *game
            .types_at(Position::new(place.0, place.1, place.2))
            .last()
            .unwrap();
        game.apply(item, on, place);
        game.is(&quest, to);
    }
    game.is(&format!("{islands}Mission12"), 4);
    game.is(&format!("{fool}WhoopeeCushion"), 1);
    game.is(&format!("{fool}OldWornCloth"), 1);
    game.is("U7_6.TheApeCity.SnakeDestroyer", 1);
    assert!(game.has(1069, 32_910, 32_112, 7), "the bugs");

    // The fool: into the past and back, the cat and the pies.
    empty(&game);
    game.begin(&format!("{fool}Questline"), 11);
    game.place(Position::new(32_646, 31_903, 3));
    game.give(112, 1);
    game.use_alone(112);
    assert_eq!(game.position(), Position::new(32_659, 31_853, 13));
    game.begin(&format!("{fool}EmperorBeardShave"), 1);
    game.use_alone(112);
    assert_eq!(game.position(), Position::new(32_646, 31_903, 3));
    assert_eq!(game.carried(112), 0);
    game.begin(&format!("{fool}Questline"), 19);
    game.touch(32_311, 31_744, 9);
    game.is(&format!("{fool}CatBasket"), 1);
    assert_eq!(monsters(&game, 32_314, 31_746, 9, "Cat"), 1);
    game.live(11_000);
    assert_eq!(monsters(&game, 32_314, 31_746, 9, "Cat"), 0);
    empty(&game);
    game.give(119, 1);
    game.enter(33_190, 31_787, 7);
    assert_eq!((game.carried(119), game.carried(3135)), (0, 1));

    // Three seals, painted; the paint is used up.
    game.begin(&format!("{islands}Questline"), 8);
    empty(&game);
    game.give(7253, 1);
    let seal = Position::new(32_231, 32_276, 9);
    for _ in 0..3 {
        game.place(cave);
        game.put(7178, (32_231, 32_276, 9));
        game.use_type_on(7253, 7178, seal);
        assert!(game.types_at(seal).contains(&7252));
        game.live(31_000);
        assert!(game.types_at(seal).contains(&7178));
        game.run("world.tile(world.position(32231, 32276, 9)):item(7178):remove()");
    }
    game.is(&format!("{islands}Questline"), 9);
    assert_eq!(game.carried(7253), 0);

    // Yakchal and her hall, once a day.
    empty(&game);
    for _ in 0..2 {
        game.apply(3249, 7362, (32_205, 31_002, 14));
        assert_eq!(monsters(&game, 32_205, 31_002, 14, "Yakchal"), 1);
    }
    game.place(cave);
    game.live(31_000);
    assert!(monsters(&game, 32_205, 31_002, 14, "Frost Dragon") > 0);

    // The Cursed Crystal: a whirl for the bell, wax for the ears.
    let crystal = "U10_70.TheCursedCrystal.";
    empty(&game);
    let water = game.shallow_water();
    game.place(water);
    game.give(21_554, 1);
    game.use_alone(21_554);
    assert!(game.types_at(water).contains(&7804), "the whirl");
    game.live(11_000);
    assert!(!game.types_at(water).contains(&7804));
    game.begin(&format!("{crystal}Oneeyedjoe"), 1);
    let here = Position::new(31_942, 32_937, 10);
    game.stand_beside(here);
    empty(&game);
    game.give(9106, 1);
    let me = UseOn::Creature(game.player);
    game.now += 2_000;
    game.use_from(BAG, 0, 9106, me);
    game.live(500);
    game.is(&format!("{crystal}Oneeyedjoe"), 2);
    let at = game.position();
    game.put(10_420, (at.x, at.y, at.z));
    game.give(21_506, 1);
    game.use_type_on(21_506, 10_420, at);
    game.is(&format!("{crystal}Oneeyedjoe"), 3);
    assert!(game.has(10_870, 31_942, 32_936, 10));
    game.live(6_000);
    assert!(game.has(10_797, 31_942, 32_936, 10));

    // The Spike: a larva at the nests, the detector and the thermometer.
    let spike = "U10_20.SpikeTaskQuest.";
    game.begin(&format!("{spike}Spike_Middle_Nest_Main"), 4);
    game.enter(32_242, 32_611, 11);
    game.run("local is = world.players()[1]:look(); assert(is == 307, is)");
    game.place(cave);
    game.put(19_209, (32_231, 32_276, 9));
    game.pull(32_231, 32_276, 9);
    game.is(&format!("{spike}Spike_Middle_Nest_Main"), 5);
    assert!(game.has(19_210, 32_231, 32_276, 9));
    game.begin(&format!("{spike}Spike_Middle_Charge_Main"), 1);
    game.enter(32_242, 32_611, 11);
    game.is(&format!("{spike}Spike_Middle_Charge_Main"), 3);
    empty(&game);
    for (item, task) in [
        (19_205, "Spike_Upper_Track_Main"),
        (19_206, "Spike_Lower_Lava_Main"),
    ] {
        game.begin(&format!("{spike}{task}"), 0);
        game.give(item, 1);
        game.events();
        game.use_alone(item);
        game.live(1_000);
        let told = game.told().join(" ");
        assert!(
            told.contains("The detector points") || told.contains("not the hot spot"),
            "{told}"
        );
    }

    // The mead of the barbarians, the bear and the drunk who is not.
    let test = "U8_0.BarbarianTest.";
    game.begin(&format!("{test}Questline"), 2);
    for _ in 0..3 {
        game.touch(32_201, 31_154, 7);
    }
    game.is(&format!("{test}MeadTotalSips"), 3);
    for (kind, from, to) in [(7174, 4, 4), (7175, 4, 5), (7176, 6, 6)] {
        game.begin(&format!("{test}Questline"), from);
        game.place(cave);
        game.run(
            "for _, it in ipairs(world.tile(world.position(32231, 32276, 9)):items()) do
            if it:type() ~= 429 then it:remove() end end",
        );
        game.put(kind, (32_231, 32_276, 9));
        game.now += 2_000;
        game.pull(32_231, 32_276, 9);
        game.is(&format!("{test}Questline"), to);
    }

    // Shrines, telescope, treasures and the season of the horn.
    game.touch(32_082, 31_879, 5);
    game.is("U14_15.TheWayOfTheMonk.DawnportSecondShrine", 1);
    // The first one stands at two places.
    for place in ["at", "also_at"] {
        game.begin("U14_15.TheWayOfTheMonk.ShrinesCount", 1);
        game.run(&format!(
            "local shrine = include('quests/merudri_shrines')[1].{place}
            world.players()[1]:teleport(world.position(unpack(shrine)):offset(0, 1))",
        ));
        game.engine.settle(game.now);
        let beside = game.position();
        game.pull(beside.x, beside.y - 1, beside.z);
        game.is("U14_15.TheWayOfTheMonk.ShrinesCount", 2);
    }
    let serpent = "U8_2.TheHuntForTheSeaSerpent.";
    game.begin(&format!("{serpent}QuestLine"), 1);
    game.place(cave);
    game.run(
        "for _, it in ipairs(world.tile(world.position(32231, 32276, 9)):items()) do
        if it:type() ~= 429 then it:remove() end end",
    );
    game.put(938, (32_231, 32_276, 9));
    for _ in 0..10 {
        game.begin(&format!("{serpent}Bait"), 1);
        game.now += 2_000;
        game.pull(32_231, 32_276, 9);
    }
    game.begin("U10_80.TheGreatDragonHunt.DragonCounter", 50);
    assert_ne!(
        game.enter(31_938, 31_041, 6),
        (31_938, 31_041, 8),
        "without a helmet"
    );
    game.touch(32_085, 31_025, 1);

    // The guards of the technomancer wake up once.
    for _ in 0..3 {
        game.touch(32_576, 31_862, 14);
    }
    assert_eq!(monsters(&game, 32_576, 31_862, 14, "Mad Technomancer"), 1);

    // The nest of the cave spider throws out who is late.
    game.begin("U11_50.HiddenThreats.CorymRescueMission", 9);
    assert_eq!(game.enter(33_040, 32_081, 12), (33_023, 32_106, 12));
    game.live(100);
    assert_eq!(monsters(&game, 33_034, 32_107, 12, "Cave Spider"), 1);
    game.run("world.players()[1]:set_quest('U11_50.HiddenThreats.CorymRescueMission', 9)");
    for _ in 0..301 {
        let mut world = game.world.borrow_mut();
        world.set_health(game.player, 100_000);
        drop(world);
        game.live(1_000);
    }
    assert_eq!(game.position(), Position::new(33_056, 32_004, 11));

    complaints.none();
}

/// Tools, levers and walls of the medium quests, one by one.
#[test]
#[ignore = "needs the content and the map"]
#[allow(clippy::too_many_lines)]
fn medium_quests_keep_their_smaller_steps() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();
    let (cave, ground) = (Position::new(32_230, 32_276, 9), (32_231, 32_276, 9));
    // All hands full, so that what comes goes to the backpack.
    for worn in [3270, 3412, 2920, 3092, 3081] {
        game.give(worn, 1);
    }
    let empty = |game: &Game| {
        game.run("for _, it in ipairs(world.players()[1]:worn(3):contents()) do it:remove() end");
    };
    let clear = |game: &Game| {
        game.run(
            "for _, it in ipairs(world.tile(world.position(32231, 32276, 9)):items()) do
            if it:type() ~= 429 then it:remove() end end",
        );
    };
    let (knife, crowbar, pick, spoon) = (3469, 3304, 3456, 3468);

    // Used on things that the map has.
    let (fool, isles) = ("U8_1.WhatAFoolishQuest.", "U7_8.TheShatteredIsles.");
    let (ice, society) = ("U8_0.TheIceIslands.", "U7_6.ExplorerSociety.");
    game.begin(&format!("{society}QuestLine"), 53);
    game.begin(&format!("{society}SpectralStone"), 1);
    for (item, place, quest, from, to) in [
        (
            crowbar,
            (32_013, 31_562, 4),
            "U7_24.ThePostmanMissions.Mission02".into(),
            1,
            2,
        ),
        (
            crowbar,
            (32_862, 32_507, 9),
            "U7_6.TheApeCity.Casks".into(),
            0,
            1,
        ),
        (
            crowbar,
            (32_862, 32_505, 9),
            "U7_6.TheApeCity.Casks".into(),
            1,
            2,
        ),
        (7244, (32_360, 31_365, 7), format!("{ice}Questline"), 6, 7),
        (
            5938,
            (33_024, 32_672, 6),
            "U7_8.DruidOutfits.CeironsWaterskin".into(),
            0,
            1,
        ),
        (
            10_183,
            (33_291, 31_122, 5),
            "U8_54.ChildrenOfTheRevolution.Questline".into(),
            10,
            11,
        ),
        (
            4840,
            (32_665, 32_736, 6),
            format!("{society}TheSpectralStone"),
            53,
            54,
        ),
    ] {
        empty(&game);
        game.begin(&quest, from);
        let on = *game
            .types_at(Position::new(place.0, place.1, place.2))
            .last()
            .unwrap();
        game.apply(item, on, place);
        game.is(&quest, to);
    }
    game.begin(&format!("{society}QuestLine"), 54);
    empty(&game);
    let on = *game
        .types_at(Position::new(32_497, 31_622, 6))
        .last()
        .unwrap();
    game.apply(4840, on, (32_497, 31_622, 6));
    game.is(&format!("{society}TheSpectralStone"), 55);
    assert_eq!(game.carried(4840), 0);

    // Used on something that is anywhere: tool, thing, quest, what it gives.
    game.begin(&format!("{fool}Questline"), 22);
    for (step, item, on, taken, gives) in [
        (22, knife, 3744, format!("{fool}SpecialLeaves"), 3129),
        (21, spoon, 390, format!("{fool}InflammableSulphur"), 124),
        (11, knife, 114, format!("{fool}EmperorBeardShave"), 113),
    ] {
        game.begin(&format!("{fool}Questline"), step);
        for times in [1, 0] {
            empty(&game);
            game.place(cave);
            clear(&game);
            game.put(on, ground);
            game.give(item, 1);
            game.use_type_on(item, on, Position::new(ground.0, ground.1, ground.2));
            assert_eq!(game.carried(gives), times, "{gives}");
            game.is(&taken, 1);
        }
    }
    game.begin(&format!("{ice}Questline"), 21);
    let hour = i64::from(game.world.borrow().time_of_day() / 60);
    let is_night = !(6..18).contains(&hour);
    for (item, on, taken, gives, only) in [
        (spoon, 3920, "SporesMushroom", 7251, None),
        (spoon, 390, "SulphurLava", 7247, None),
        (knife, 7261, "FrostbiteHerb", 7248, Some(true)),
        (knife, 3647, "FlowerCactus", 7245, None),
        (knife, 3753, "FlowerBush", 7249, Some(false)),
        (7286, 7106, "Cure", 7246, None),
    ] {
        empty(&game);
        game.place(cave);
        clear(&game);
        game.put(on, ground);
        game.run("world.players()[1]:set_data('quests.ice_islands.gather_at', 0)");
        game.give(item, 1);
        game.use_type_on(item, on, Position::new(ground.0, ground.1, ground.2));
        let may = only.is_none_or(|night| night == is_night);
        assert_eq!(game.carried(gives), u32::from(may), "{taken}");
    }
    empty(&game);
    let thickest = (32_349, 32_361, 7);
    let on = *game
        .types_at(Position::new(32_349, 32_361, 7))
        .last()
        .unwrap();
    game.apply(knife, on, thickest);
    assert_eq!((game.carried(knife), game.carried(102)), (0, 1));

    // The griffinclaw, closed and in bloom.
    let flower = (32_024, 32_830, 4);
    empty(&game);
    assert!(
        game.has(5687, flower.0, flower.1, flower.2)
            || game.has(5658, flower.0, flower.1, flower.2)
    );
    game.run("local it = world.tile(world.position(32024, 32830, 4)); it = it:item(5687); if it then it:become(5658) end");
    game.apply(4867, 5658, flower);
    game.is("U7_8.DruidOutfits.GriffinclawFlower", 1);
    assert_eq!(game.carried(5937), 1);
    assert!(game.has(5687, flower.0, flower.1, flower.2));
    game.live(60 * 60 * 1000 + 1_000);

    // Beregar: the crack, the rubble, the coal, the bridge and the steam.
    let beregar = "U8_4.TheHiddenCityOfBeregar.";
    empty(&game);
    game.begin(&format!("{beregar}WayToBeregar"), 1);
    let on = *game
        .types_at(Position::new(32_566, 31_338, 9))
        .last()
        .unwrap();
    game.apply(pick, on, (32_566, 31_338, 9));
    assert_eq!(game.position(), Position::new(32_566, 31_338, 10));
    let rubble = (32_619, 31_514, 9);
    let on = *game
        .types_at(Position::new(rubble.0, rubble.1, rubble.2))
        .last()
        .unwrap();
    game.apply(pick, on, rubble);
    assert!(
        game.has(on, rubble.0, rubble.1, rubble.2),
        "it holds the tunnel"
    );
    let bridge = (32_571, 31_508, 9);
    empty(&game);
    for (item, count) in [(5901, 3), (953, 6), (9114, 1), (9115, 2)] {
        game.give(item, count);
    }
    for made in [5770, 7122] {
        let types = game.types_at(Position::new(bridge.0, bridge.1, bridge.2));
        game.apply(3460, *types.last().unwrap(), bridge);
        assert!(
            game.has(made, bridge.0, bridge.1, bridge.2),
            "{made}: {types:?}"
        );
    }
    assert_eq!(
        (game.carried(953), game.carried(5901), game.carried(9115)),
        (0, 0, 0)
    );
    let steam = (32_551, 31_379, 15);
    let on = *game
        .types_at(Position::new(steam.0, steam.1, steam.2))
        .last()
        .unwrap();
    game.apply(pick, on, steam);
    assert!(game.has(1949, 32_551, 31_376, 15) && game.has(5815, 32_550, 31_375, 15));

    // Coal from its pile to the wagon, and from there to the crucible.
    let clear_of = |game: &Game, kind: u16, x: u16| {
        game.run(&format!(
            "local it = world.tile(world.position({x}, 31492, 11)):item({kind})
             if it then it:remove() end"
        ));
    };
    for x in [32_717, 32_699] {
        clear_of(&game, 7131, x);
        clear_of(&game, 7921, x);
    }
    let pile = game.marked(50_118, (32_710, 31_485, 11), 12);
    let on = *game.types_at(pile).last().unwrap();
    game.apply(3457, on, (pile.x, pile.y, pile.z));
    assert!(!game.has(7921, 32_717, 31_492, 11), "without a wagon");
    game.put(7131, (32_717, 31_492, 11));
    game.apply(3457, on, (pile.x, pile.y, pile.z));
    assert!(game.has(7921, 32_717, 31_492, 11));
    if !game.has(7814, 32_699, 31_494, 11) {
        game.put(7814, (32_699, 31_494, 11));
    }
    game.put(7131, (32_699, 31_492, 11));
    game.put(7921, (32_699, 31_492, 11));
    game.apply(3457, 7131, (32_699, 31_492, 11));
    assert!(!game.has(7921, 32_699, 31_492, 11));

    // The three cracks in the ice, each once.
    game.begin(&format!("{ice}Questline"), 3);
    game.begin(&format!("{ice}Mission02"), 1);
    game.begin(&format!("{ice}PickAmount"), 0);
    for (count, (x, y)) in (1..).zip([(32_399, 31_051), (32_394, 31_062), (32_393, 31_072)]) {
        for _ in 0..2 {
            game.world.borrow_mut().set_health(game.player, 100_000);
            let on = if game.has(7185, x, y, 7) { 7185 } else { 7186 };
            game.apply(pick, on, (x, y, 7));
            game.is(&format!("{ice}PickAmount"), count);
        }
        game.place(cave);
        game.live(1_000);
    }
    game.is(&format!("{ice}Questline"), 4);
    game.is(&format!("{ice}Mission02"), 4);

    // The cask in front of witnesses, only as an amazon.
    let service = "U8_1.SecretService.TBIMission06";
    game.begin(service, 1);
    let cask = (32_205, 31_153, 8);
    let on = *game
        .types_at(Position::new(cask.0, cask.1, cask.2))
        .last()
        .unwrap();
    game.apply(crowbar, on, cask);
    game.is(service, 1);
    empty(&game);
    game.give(397, 1);
    game.use_alone(397);
    game.apply(crowbar, on, cask);
    game.is(service, 2);
    game.script("Game.getPlayers()[1]:removeCondition(CONDITION_OUTFIT)");

    // The Thieves Guild: the vines, and the door with its key.
    let guild = "U8_2.TheThievesGuildQuest.Mission06";
    game.touch(32_337, 31_814, 7);
    assert_eq!(game.position(), Position::new(32_336, 31_813, 6));
    game.pull(32_337, 31_814, 6);
    game.now += 2_000;
    game.pull(32_337, 31_814, 6);
    assert_eq!(game.position(), Position::new(32_337, 31_815, 7));
    let door = Position::new(32_359, 32_787, 6);
    game.place(door.offset(0, -1, 0).unwrap());
    game.now += 2_000;
    game.pull(door.x, door.y, door.z);
    assert_eq!(game.position(), door.offset(0, -1, 0).unwrap());
    game.begin(guild, 2);
    empty(&game);
    game.give(7934, 1);
    let on = *game.types_at(door).last().unwrap();
    game.use_type_on(7934, on, door);
    assert_eq!(game.position(), door.offset(0, 1, 0).unwrap());
    assert_eq!(game.carried(7934), 0);
    game.begin(guild, 3);
    game.now += 2_000;
    game.pull(door.x, door.y, door.z);
    assert_eq!(game.position(), door.offset(0, -1, 0).unwrap());

    // Draconia: the way out opens with the levers as they must be.
    assert_eq!(game.enter(32_805, 31_587, 1), (32_803, 31_587, 1));
    for (x, kind) in (32_802..).zip([2772, 2773, 2772, 2773]) {
        if !game.has(kind, x, 31_584, 1) {
            game.run(&format!(
                "local it = world.tile(world.position({x}, 31584, 1))
                it = it:item(2772) or it:item(2773); it:become({kind})"
            ));
        }
    }
    assert_eq!(game.enter(32_805, 31_587, 1), (32_701, 31_639, 6));

    // Koshei: the box opens with every statue looking the right way.
    let statues = [
        (2062, 33_276, 32_444),
        (2062, 33_278, 32_450),
        (2062, 33_284, 32_450),
        (2063, 33_281, 32_442),
        (2063, 33_286, 32_444),
    ];
    let ready = statues.iter().all(|&(kind, x, y)| game.has(kind, x, y, 8));
    game.touch(33_281, 32_447, 8);
    assert_eq!(game.has(167, 33_273, 32_458, 8), ready);
    for (kind, x, y) in statues {
        if !game.has(kind, x, y, 8) {
            game.put(kind, (x, y, 8));
        }
    }
    game.touch(33_281, 32_447, 8);
    assert!(game.has(167, 33_273, 32_458, 8));

    // The dragons of the lair, and their treasure.
    let counter = "U10_80.TheGreatDragonHunt.DragonCounter";
    let kill = |game: &mut Game, name: &str, (x, y, z): (u16, u16, u8)| {
        game.place(Position::new(x, y, z));
        game.script(&format!(
            "local prey = assert(Game.createMonster('{name}', Position({x}, {y}, {z}), true, true))
             doTargetCombatHealth(Player('Tester'), prey, COMBAT_PHYSICALDAMAGE, -99999, -99999)"
        ));
        game.engine.settle(game.now);
        game.live(500);
    };
    let treasure = Position::new(33_039, 32_652, 6);
    game.stand_beside(treasure);
    let lair = game.position();
    kill(&mut game, "Dragon Lord", (lair.x, lair.y, lair.z));
    game.is(counter, 1);
    game.touch(treasure.x, treasure.y, treasure.z);
    game.is(counter, 1);
    game.begin(counter, 50);
    empty(&game);
    game.touch(treasure.x, treasure.y, treasure.z);
    game.is(counter, 0);
    game.is("U10_80.TheGreatDragonHunt.Achievement", 1);

    // The Outlaw Camp: a power ring goes from lever to lever and opens it.
    let has_oven = game.has(2535, 32_623, 32_188, 9) || game.has(2536, 32_623, 32_188, 9);
    game.touch(32_614, 32_173, 9);
    let moved = game.has(2535, 32_623, 32_189, 9) || game.has(2536, 32_623, 32_189, 9);
    assert!(has_oven && moved);
    let wall = |game: &Game| game.has(1271, 32_604, 32_216, 9);
    assert!(wall(&game));
    game.touch(32_594, 32_212, 9);
    assert!(wall(&game), "without a ring");
    game.touch(32_594, 32_212, 9);
    game.put(3050, (32_594, 32_214, 9));
    game.touch(32_594, 32_212, 9);
    assert!(!wall(&game) && game.has(3050, 32_613, 32_220, 10));
    if !game.has(2523, 32_614, 32_209, 10) {
        game.put(2523, (32_614, 32_209, 10));
    }
    assert!(game.has(1270, 32_614, 32_205, 10));
    game.touch(32_616, 32_222, 10);
    assert!(!game.has(1270, 32_614, 32_205, 10) && !game.has(3050, 32_613, 32_220, 10));

    // The horns of Chyllfroest, which thaw a beast only in their season.
    empty(&game);
    game.place(cave);
    clear(&game);
    game.put(20_356, ground);
    game.give(20_357, 1);
    game.use_type_on(20_357, 20_356, Position::new(ground.0, ground.1, ground.2));
    assert!(game.has(20_355, ground.0, ground.1, ground.2));
    game.put(20_358, ground);
    game.give(20_355, 1);
    game.use_type_on(20_355, 20_358, Position::new(ground.0, ground.1, ground.2));

    // The Blue Valley and back.
    for (gate, beside) in [
        ((32_456, 32_290, 7), (32_456, 32_292, 7)),
        ((32_203, 32_303, 6), (32_203, 32_304, 6)),
    ] {
        game.touch(gate.0, gate.1, gate.2);
        assert_eq!(game.position(), Position::new(33_614, 31_494, 7));
        game.touch(33_615, 31_491, 7);
        assert_eq!(game.position(), Position::new(beside.0, beside.1, beside.2));
    }

    // The Shattered Isles: the plans, an egg a day and the barrier.
    game.begin(&format!("{isles}RaysMission3"), 1);
    for (x, y, plan) in [
        (31_978, 32_828, 1),
        (31_982, 32_844, 2),
        (31_992, 32_847, 3),
    ] {
        game.touch(x, y, 2);
        game.is(&format!("{isles}TavernMap{plan}"), 1);
    }
    empty(&game);
    game.touch(31_938, 32_837, 7);
    game.touch(31_938, 32_837, 7);
    assert_eq!(game.carried(6125), 1);
    assert_eq!(game.enter(32_091, 32_576, 8), (32_093, 32_576, 8));
    game.begin(&format!("{isles}TheCounterspell"), 4);
    assert_eq!(game.enter(32_091, 32_576, 8), (32_091, 32_576, 8));

    // Rottin Wood: walls fixed once each, and five traps for the merchants.
    let rottin = "U8_7.RottinWoodAndTheMarriedMen.";
    game.begin(&format!("{rottin}Mission03"), 3);
    empty(&game);
    for (count, (x, y, z)) in (1..).zip([
        (32_647, 32_216, 7),
        (32_660, 32_213, 7),
        (32_644, 32_183, 6),
        (32_660, 32_201, 7),
        (32_652, 32_200, 5),
    ]) {
        for _ in 0..2 {
            let on = *game.types_at(Position::new(x, y, z)).last().unwrap();
            game.apply(3460, on, (x, y, z));
            game.is(&format!("{rottin}RottinStart"), count);
        }
    }
    game.begin(&format!("{rottin}Mission03"), 5);
    empty(&game);
    let floors: Vec<(u16, u16)> = (32_651..=32_668)
        .flat_map(|x| (32_178..=32_190).map(move |y| (x, y)))
        .filter(|&(x, y)| game.types_at(Position::new(x, y, 7)).last() == Some(&10_480))
        .take(5)
        .collect();
    assert_eq!(floors.len(), 5, "places for the traps");
    for &(x, y) in &floors {
        assert_eq!(game.apply(12_186, 10_480, (x, y, 7)), 0);
    }
    assert_eq!(game.position(), Position::new(32_660, 32_193, 7));
    game.live(301_000);
    let (x, y) = floors[0];
    assert!(game.has(12_189, x, y, 7));
    game.touch(x, y, 7);
    game.is(&format!("{rottin}Corpse"), 1);

    // Hidden Threats: the key takes shape in water and opens its doors.
    let threats = "U11_50.HiddenThreats.";
    empty(&game);
    game.place(cave);
    clear(&game);
    game.put(10_113, ground);
    game.give(27_268, 1);
    game.use_type_on(27_268, 10_113, Position::new(ground.0, ground.1, ground.2));
    assert_eq!(game.carried(27_269), 1);
    let on = *game
        .types_at(Position::new(33_025, 32_008, 12))
        .last()
        .unwrap();
    game.apply(27_269, on, (33_025, 32_008, 12));
    game.is(&format!("{threats}CorymWorksDoor01"), 1);

    game.begin(&format!("{threats}Rewards.keyFragment01"), 1);
    game.begin(&format!("{threats}Rewards.keyFragment02"), 1);
    game.begin(&format!("{threats}QuestLine"), 2);
    game.enter(33_079, 32_014, 13);
    game.is(&format!("{threats}QuestLine"), 2);
    game.enter(33_079, 32_017, 13);
    game.is(&format!("{threats}QuestLine"), 3);

    // The strange symbols on the way of stones.
    let children = "U8_54.ChildrenOfTheRevolution.";
    game.begin(&format!("{children}StrangeSymbols"), 0);
    game.begin(&format!("{children}Mission03"), 2);
    game.enter(33_357, 31_123, 5);
    game.is(&format!("{children}Mission04"), 2);

    // The crystal of the sun, the shrine, the vortex and the wax.
    let light = "U8_54.UnnaturalSelection.Mission05";
    game.begin(light, 1);
    game.touch(32_982, 31_431, 1);
    game.is(light, 2);
    let crystal = "U10_70.TheCursedCrystal.";
    game.enter(32_017, 32_917, 10);
    game.is(&format!("{crystal}Questline"), 1);
    let water = game.shallow_water();
    game.put(7804, (water.x, water.y, water.z));
    assert_eq!(game.enter(water.x, water.y, water.z), (31_961, 32_938, 10));
    empty(&game);
    game.place(cave);
    clear(&game);
    game.put(2535, ground);
    game.give(5902, 1);
    game.use_type_on(5902, 2535, Position::new(ground.0, ground.1, ground.2));
    assert_eq!((game.carried(5902), game.carried(9106)), (0, 1));

    // Calassa, only with a helmet for it.
    let sea = (31_914, 32_716, 6);
    assert_ne!(game.enter(sea.0, sea.1, sea.2), (31_914, 32_713, 12));
    game.give(5460, 1);
    assert_eq!(game.enter(sea.0, sea.1, sea.2), (31_914, 32_713, 12));

    // The tree of the Paradox Tower holds its trap under a weight.
    let health = |game: &Game| game.world.borrow().creature(game.player).unwrap().health();
    game.put(3031, (32_502, 31_890, 7));
    game.world.borrow_mut().set_health(game.player, u32::MAX);
    let before = health(&game);
    game.enter(32_497, 31_888, 7);
    assert_eq!(health(&game), before);
    game.near(32_230, 32_276, 9);
    game.run("world.tile(world.position(32502, 31890, 7)):item(3031):remove()");
    game.enter(32_497, 31_888, 7);
    assert!(health(&game) <= before - 200);

    // The Spike: its first lift, and its three hunts.
    let spike = "U10_20.SpikeTaskQuest.";
    assert_ne!(game.enter(32_624, 31_853, 11), (32_243, 32_598, 8));
    let mut world = game.world.borrow_mut();
    let tester = world.creature_mut(game.player).unwrap();
    tester.player_mut().unwrap().premium_until = u32::MAX;
    drop(world);
    assert_eq!(game.enter(32_624, 31_853, 11), (32_243, 32_598, 8));
    for (name, task, x, y, z) in [
        ("Demon Skeleton", "Spike_Upper_Kill_Main", 32_201, 32_526, 8),
        (
            "Crystalcrusher",
            "Spike_Middle_Kill_Main",
            32_201,
            32_547,
            11,
        ),
        ("Drillworm", "Spike_Lower_Kill_Main", 32_201, 32_481, 13),
    ] {
        game.begin(&format!("{spike}{task}"), 0);
        for killed in 1..=7 {
            kill(&mut game, name, (x, y, z));
            game.is(&format!("{spike}{task}"), killed);
        }
    }

    complaints.none();
}

/// What takes more than one player.
#[test]
#[ignore = "needs the content and the map"]
fn medium_quests_for_a_team() {
    let (complaints, _guard) = Complaints::listen();
    let mut game = veteran();
    let team = team(&game);
    let stand = |game: &Game, places: &[(u16, u16, u8)]| {
        for (&member, &(x, y, z)) in team.iter().zip(places) {
            let place = Position::new(x, y, z);
            game.world.borrow_mut().teleport(member, place).unwrap();
            game.engine.settle(game.now);
        }
    };

    // Two hold the walls of the Demon Helmet open.
    let open = |game: &Game| !game.has(1295, 33_211, 31_630, 13);
    stand(&game, &[(33_190, 31_629, 13)]);
    assert!(!open(&game));
    stand(&game, &[(33_190, 31_629, 13), (33_191, 31_629, 13)]);
    assert!(open(&game));
    // Who is in the way as they close is put aside.
    stand(
        &game,
        &[
            (33_190, 31_629, 13),
            (33_191, 31_629, 13),
            (33_211, 31_630, 13),
        ],
    );
    stand(&game, &[(33_190, 31_631, 13)]);
    assert!(!open(&game));
    assert_eq!(game.place_of(team[2]), Position::new(33_211, 31_631, 13));

    // The phantom army: four in its ranks, then five waves of it.
    let children = "U8_54.ChildrenOfTheRevolution.";
    game.run(&format!(
        "for _, it in ipairs(world.players()) do
             it:set_quest('{children}Questline', 19); it:set_quest('{children}Mission05', 1)
         end"
    ));
    let ranks = [
        (33_258, 31_080, 8),
        (33_266, 31_084, 8),
        (33_259, 31_089, 8),
        (33_263, 31_093, 8),
    ];
    let opened = |game: &Game| game.has(1977, 33_265, 31_116, 8);
    stand(&game, &ranks[..3]);
    assert!(!opened(&game));
    stand(&game, &ranks);
    assert!(opened(&game));
    game.enter(33_265, 31_116, 8);
    game.is(&format!("{children}Mission05"), 2);
    let field = [
        (33_265, 31_118, 7),
        (33_266, 31_118, 7),
        (33_267, 31_118, 7),
        (33_268, 31_118, 7),
    ];
    stand(&game, &field);
    for _ in 0..151 {
        for &member in &team {
            game.world.borrow_mut().set_health(member, 1_000_000);
        }
        game.live(1_000);
    }
    assert!(!opened(&game));
    game.is(&format!("{children}Questline"), 20);
    let zalamon = Position::new(33_353, 31_410, 8);
    assert!(game.place_of(team[0]).x.abs_diff(zalamon.x) <= 2);

    complaints.none();
}
