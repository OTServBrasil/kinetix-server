// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! A world with one player and someone who writes down what players are told.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::field_reassign_with_default,
    dead_code
)]

use std::{cell::RefCell, fs, fs::File, path::PathBuf, rc::Rc, sync::Arc};

use kinetix_core::{Position, Spot};
use kinetix_data::{atlas::Atlas, digging::Digging, items::ItemTypes, map::MapBuilder};
use kinetix_game::{Creature, CreatureId, CreatureKind, GameEvent, Player, UseOn, UseOrder, World};
use kinetix_lua::{Audience, Engine, Folders, Report, SharedWorld};

#[derive(Default)]
pub struct Listener(pub RefCell<Vec<GameEvent>>);

impl Audience for Listener {
    fn tell(&self, _: &World, events: Vec<GameEvent>) {
        self.0.borrow_mut().extend(events);
    }
}

thread_local! {
    /// What went wrong in the scripts of this test.
    static FAILURES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// What the small worlds of some tests do not have.
const MISSING_HERE: [&str; 2] = ["there is no town", "among the familiars"];

/// Shows what the server tells and keeps the errors of scripts, which are
/// answered as if nothing was there and would not be noticed otherwise.
struct Told;

impl std::io::Write for Told {
    fn write(&mut self, told: &[u8]) -> std::io::Result<usize> {
        let line = String::from_utf8_lossy(told);
        print!("{line}");
        let expected = MISSING_HERE.iter().any(|missing| line.contains(missing));
        let failed = line.contains("script error") || line.contains("is not known");
        if failed && !expected {
            FAILURES.with_borrow_mut(|failures| failures.push(line.into_owned()));
        }
        Ok(told.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// For tests of what happens when a script fails.
pub fn forgive_scripts() {
    FAILURES.take();
}

impl Drop for Game {
    fn drop(&mut self) {
        let failures = FAILURES.take();
        if !std::thread::panicking() {
            assert!(failures.is_empty(), "{}", failures.join(""));
        }
    }
}

pub struct Game {
    pub world: SharedWorld,
    pub listener: Rc<Listener>,
    pub engine: Engine,
    pub player: CreatureId,
    pub now: u64,
    /// Whether the tester is healed as time goes by, for tests that go to
    /// places where something waits.
    pub is_hardy: bool,
}

pub fn own_scripts() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// The folder with everything the server runs on. The maps and the files of the
/// client are not in the repository, so it may be elsewhere.
pub fn content() -> PathBuf {
    std::env::var_os("KINETIX_DATA").map_or_else(own_scripts, PathBuf::from)
}

/// What ropes and shovels work on, as the server has it.
pub fn digging() -> Digging {
    let list = fs::read_to_string(own_scripts().join("items/digging.toml"));
    Digging::read(&list.unwrap()).unwrap()
}

/// The map of the Cyclopedia, as the server has it.
pub fn atlas() -> Arc<Atlas> {
    let folder = own_scripts().join("systems/cyclopedia-map");
    let file = |name: &str| fs::read_to_string(folder.join(name));
    Arc::new(Atlas::read(|name| file(name).map_err(|error| error.to_string())).unwrap())
}

impl Game {
    pub fn new(world: World, start: Position) -> Self {
        // Script errors show up when a test fails.
        let _ = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(|| Told)
            .try_init();
        FAILURES.take();
        let world = Rc::new(RefCell::new(world));
        let listener = Rc::new(Listener::default());
        let engine = Engine::new(Rc::clone(&world), Rc::clone(&listener) as _).unwrap();
        let mut tester = Player::default();
        tester.character = 7;
        tester.rank = 1;
        tester.level = 20;
        tester.capacity = 1_000_000;
        tester.stamina_minutes = 2_520;
        let mut creature = Creature::new("Tester", start, 100);
        creature.kind = CreatureKind::Player(Box::new(tester));
        let player = world.borrow_mut().add_creature(creature);
        let game = Self {
            world,
            listener,
            engine,
            player,
            now: 1_000,
            is_hardy: false,
        };
        game.engine.settle(game.now);
        game
    }

    pub fn load(&self, folders: &Folders) -> Report {
        let report = self.engine.load(folders).unwrap();
        assert_eq!(report.broken, Vec::<String>::new());
        report
    }

    pub fn run(&self, source: &str) {
        self.engine.run("test", source).unwrap();
    }

    /// Uses the topmost item of a type on a tile.
    pub fn use_at(&mut self, position: Position, type_id: u16, on: UseOn) {
        self.now += 2_000;
        let stack = self.index_of(position, type_id);
        self.use_from(Spot::Tile(position), stack, type_id, on);
    }

    pub fn use_from(&mut self, spot: Spot, stack: u8, type_id: u16, on: UseOn) {
        let order = UseOrder {
            spot,
            stack,
            type_id,
            on,
        };
        self.world
            .borrow_mut()
            .use_item(self.player, order, self.now);
        self.engine.settle(self.now);
    }

    pub fn index_of(&self, position: Position, type_id: u16) -> u8 {
        let types = self.types_at(position);
        let index = types.iter().rposition(|&known| known == type_id);
        u8::try_from(index.unwrap_or_else(|| panic!("no {type_id} among {types:?}"))).unwrap()
    }

    pub fn types_at(&self, position: Position) -> Vec<u16> {
        let world = self.world.borrow();
        let stack = world.stack(position).into_iter().flatten();
        stack.map(|item| item.type_id()).collect()
    }

    pub fn place(&self, position: Position) {
        self.world
            .borrow_mut()
            .teleport(self.player, position)
            .unwrap();
        self.engine.settle(self.now);
    }

    pub fn position(&self) -> Position {
        self.world
            .borrow()
            .creature(self.player)
            .unwrap()
            .position()
    }

    pub fn events(&self) -> Vec<GameEvent> {
        self.listener.0.take()
    }

    /// What the player was told since the last time.
    pub fn told(&self) -> Vec<String> {
        let events = self.events();
        events
            .into_iter()
            .filter_map(|event| match event {
                GameEvent::Told { text, .. } => Some(text.to_string()),
                GameEvent::Refused { reason, .. } => Some(reason.to_string()),
                _ => None,
            })
            .collect()
    }

    /// Lets the world live for a while, as the server does.
    pub fn live(&mut self, milliseconds: u64) {
        let end = self.now + milliseconds;
        loop {
            let next = self.world.borrow().next_due_at();
            let timer = self.engine.next_timer_at();
            let when = next.into_iter().chain(timer).min().unwrap_or(end);
            self.now = self.now.max(when.min(end));
            if self.is_hardy {
                self.world.borrow_mut().set_health(self.player, u32::MAX);
            }
            while self.world.borrow_mut().take_due(self.now) {
                self.engine.settle(self.now);
            }
            self.engine.run_timers(self.now);
            if when > end {
                break;
            }
        }
    }

    /// Lets time pass, running what was left for later.
    pub fn wait(&mut self, milliseconds: u64) {
        self.now += milliseconds;
        self.engine.run_timers(self.now);
    }
}

impl Game {
    /// Uses a tool that lies under the player on the topmost item of a tile.
    pub fn work(&mut self, tool: u16, on: Position) {
        let types = self.types_at(on);
        self.work_on(tool, on, *types.last().unwrap());
    }

    pub fn work_on(&mut self, tool: u16, on: Position, type_id: u16) {
        let here = self.position();
        if !self.types_at(here).contains(&tool) {
            self.lay(tool, 1, here);
        }
        let stack = self.index_of(on, type_id);
        let spot = Spot::Tile(on);
        let on = UseOn::Thing {
            spot,
            stack,
            type_id,
        };
        self.use_at(here, tool, on);
    }

    pub fn lay(&self, type_id: u16, count: u16, at: Position) {
        let mut world = self.world.borrow_mut();
        let item = world.create_item(type_id, count).unwrap();
        world.lay_down(at, item).unwrap();
        drop(world);
        self.engine.settle(self.now);
    }

    pub fn carried(&self, type_id: u16) -> u32 {
        self.world
            .borrow()
            .count_carried(self.player, type_id, None)
    }

    pub fn place_of(&self, id: CreatureId) -> Position {
        self.world.borrow().creature(id).unwrap().position()
    }

    /// Makes every draw of scripts give this, within what was asked.
    pub fn draw(&self, number: u32) {
        self.run(&format!(
            "math.random = function(a, b) return math.max(b and a or 1, math.min(b or a, {number})) end"
        ));
    }
}

impl Game {
    /// On a free tile next to a place.
    pub fn stand_beside(&self, place: Position) {
        let free = self.free_beside(place);
        self.place(free.unwrap_or_else(|| panic!("no free place beside {place}")));
    }

    pub fn free_beside(&self, place: Position) -> Option<Position> {
        let mut around = (0..9).map(|n| {
            let (x, y) = (place.x + n % 3 - 1, place.y + n / 3 - 1);
            Position::new(x, y, place.z)
        });
        around.find(|&at| {
            let world = self.world.borrow();
            let leads = |&id: &u16| {
                let kind = world.item_types().get(id);
                kind.is_some_and(|kind| kind.floor_change.is_some())
            };
            let types = self.types_at(at);
            at != place
                && world.traits(at).has_ground()
                && !world.traits(at).blocks()
                && !types.iter().any(leads)
        })
    }

    /// The first thing of a type within some tiles, on any floor, that one can
    /// get beside.
    pub fn reachable(&self, type_id: u16, from: Position, tiles: u16) -> Position {
        let places = (0..16).flat_map(|z| {
            let row = from.x - tiles..=from.x + tiles;
            row.flat_map(move |x| {
                (from.y - tiles..=from.y + tiles).map(move |y| Position::new(x, y, z))
            })
        });
        let mut found = places.filter(|&at| self.types_at(at).contains(&type_id));
        let found = found.find(|&at| self.free_beside(at).is_some());
        found.unwrap_or_else(|| panic!("no {type_id} to get beside near {from}"))
    }
}

impl Game {
    /// Everything the server runs on. Needs the content and the map.
    pub fn on_the_real_map() -> (Self, Report) {
        Self::on_the_map("otservbr.otbm", Position::new(32_369, 32_241, 7))
    }

    /// The same, on one of the maps by its file.
    pub fn on_the_map(name: &str, start: Position) -> (Self, Report) {
        Self::on_a_day(name, start, |_| ())
    }

    /// The same, with something done to the world before the server starts.
    pub fn on_a_day(
        name: &str,
        start: Position,
        prepare: impl FnOnce(&mut World),
    ) -> (Self, Report) {
        let content = content();
        let read = |path: &str| fs::read(content.join(path)).unwrap();
        let mut types = ItemTypes::from_appearances(&read("items/appearances.dat")).unwrap();
        types.apply_xml(&read("items/items.xml")).unwrap();
        let mut map = MapBuilder::new(&types);
        // The cave of Morla is missing from the main map.
        let cave = (name == "otservbr.otbm").then_some("custom/morlas-cave.otbm");
        for part in [name].into_iter().chain(cave) {
            let part = File::open(content.join("world").join(part)).unwrap();
            map.read(part).unwrap();
        }
        let map = map.finish();
        let mut world = World::new(map, types);
        world.number_items_from(1_000);
        world.digging = digging();
        for looks in ["mounts", "outfits", "familiars"] {
            let list = fs::read_to_string(content.join(format!("items/{looks}.toml")));
            world.wardrobe.read(&list.unwrap()).unwrap();
        }
        prepare(&mut world);
        let game = Self::new(world, start);
        let folders = Folders {
            own: own_scripts(),
            ported: Some(content),
        };
        let report = game.engine.load(&folders).unwrap();
        game.engine.startup(game.now);
        (game, report)
    }
}
