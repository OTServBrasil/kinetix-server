// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! Every room of a boss behind a lever, on the real map.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

mod ancient_tombs;
mod beregar;
mod bigfoots_burden;
#[path = "../common/mod.rs"]
mod common;
mod cults_of_tibia;
mod dangerous_depths;
mod deeds;
mod deeplings;
mod demon_oak;
mod dream_courts;
mod dreamers_challenge;
mod elemental_spheres;
mod fairy_treasure;
mod feaster_of_souls;
mod ferumbras_ascension;
mod first_dragon;
mod forgotten_knowledge;
mod grave_danger;
mod gravedigger;
mod grimvale;
mod heart_of_destruction;
mod hero_of_rathleton;
mod hive;
mod hunting_lairs;
mod inquisition;
mod kilmaresh;
mod lions_rock;
mod lone_bosses;
mod make_believe;
mod new_frontier;
mod newhaven;
mod odd_quests;
mod oramond;
mod percht_queen;
mod pits_of_inferno;
mod rookie_guard;
mod roshamuul;
mod rotten_blood;
mod secret_library;
mod short_quests;
mod soul_war;
mod svargrond_arena;
mod targuna;
mod threatened_dreams;
mod upper_roshamuul;
mod world_changes;
mod world_chests;
mod world_events;
mod world_items;
mod world_monsters;
mod world_passages;
mod wrath;
mod yalahar;

use std::sync::{Arc, Mutex};

use common::Game;
use kinetix_core::{Position, Spot};
use kinetix_game::{Creature, CreatureKind, MoveOrder, Player, UseOn};
use kinetix_lua::Report;
use tracing::subscriber::DefaultGuard;

const HALL: Position = Position::new(32_369, 32_241, 7);
const FRIENDS: [&str; 4] = ["Ann", "Bob", "Cid", "Dora"];

const TEAM: &str = "local team = {}
    for index, name in ipairs({ 'Tester', 'Ann', 'Bob', 'Cid', 'Dora' }) do team[index] = world.player_named(name) end
    local me = team[1]
    local function at(x, y, z) return world.position(x, y, z) end
\n";

/// What the server complains of while it is kept.
#[derive(Clone, Default)]
struct Complaints(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Complaints {
    fn write(&mut self, told: &[u8]) -> std::io::Result<usize> {
        eprint!("{}", String::from_utf8_lossy(told)); // seen if the test fails
        self.0.lock().unwrap().extend_from_slice(told);
        Ok(told.len())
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
            .with_max_level(tracing::Level::WARN)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        (complaints, tracing::subscriber::set_default(subscriber))
    }

    fn take(&self) -> String {
        let told = std::mem::take(&mut *self.0.lock().unwrap());
        String::from_utf8_lossy(&told).into_owned()
    }
}

/// The same as `start`, without the quests that everyone is given.
fn start_with_no_quests() -> Game {
    let game = start();
    game.check(
        "local function forget(from, prefix)
            for name, value in pairs(from) do
                if type(value) == 'table' then forget(value, prefix .. name .. '.') else me:forget_quest(prefix .. name) end
            end
        end
        forget(system('free-quests/free-quests').quests, '')",
    );
    game
}

/// Five players that any room lets in, far from all of them.
fn start() -> Game {
    start_on("otservbr.otbm", HALL)
}

fn start_on(map: &str, hall: Position) -> Game {
    let (game, report) = Game::on_the_map(map, hall);
    with_friends(game, &report, hall)
}

fn with_friends(mut game: Game, report: &Report, hall: Position) -> Game {
    let left_out = report.broken.iter().chain(&report.waiting);
    let left_out: Vec<_> = left_out
        .filter(|it| {
            [
                "fights/",
                "quests",
                "tools/",
                "scripts/items",
                "scripts/objects",
                "scripts/floors",
                "scripts/world",
                "events",
            ]
            .iter()
            .any(|part| it.contains(part))
        })
        .collect();
    assert!(left_out.is_empty(), "{left_out:#?}");
    let mut team = vec![game.player];
    for (character, name) in (8..).zip(FRIENDS) {
        let mut player = Player::default();
        player.character = character;
        player.stamina_minutes = 2_520;
        let mut creature = Creature::new(name, hall, 100);
        creature.kind = CreatureKind::Player(Box::new(player));
        team.push(game.world.borrow_mut().add_creature(creature));
    }
    for (vocation, &id) in (1..).zip(&team) {
        let mut world = game.world.borrow_mut();
        let player = world.creature_mut(id).unwrap().player_mut().unwrap();
        player.level = 1_000;
        player.rank = 1;
        player.premium_until = u32::MAX / 2;
        world.equip(id, Vec::new());
        world.set_vocation(id, 1 + (vocation - 1) % 4);
        drop(world);
        assert!(game.engine.login(id, game.now));
    }
    game.wait(3_000);
    game
}

impl Game {
    fn check(&self, source: &str) {
        self.run(&format!("{TEAM}{source}"));
        self.engine.settle(self.now);
    }

    fn pass(&mut self, seconds: u32) {
        for _ in 0..seconds {
            self.wait(1_000);
        }
    }

    /// Everyone to level 1000 again: a kill gives experience, which sets it anew.
    fn raise(&self) {
        for name in std::iter::once("Tester").chain(FRIENDS) {
            let mut world = self.world.borrow_mut();
            let id = world.player_named(name).unwrap();
            world.creature_mut(id).unwrap().player_mut().unwrap().level = 1_000;
        }
    }

    /// The clock goes on for the scripts, at once and with nothing in between.
    fn later(&self, seconds: u32) {
        self.fight("string.of_ours = string.of_ours or function() end");
        let source = format!(
            "string.real_time = string.real_time or os.time
            string.ahead = (string.ahead or 0) + {seconds}
            os.time = function(at) return at and string.real_time(at) or string.real_time() + string.ahead end
            getmetatable(getfenv(string.of_ours)).time = os.time"
        );
        self.engine.run_old("the clock", &source).unwrap();
    }

    /// Uses the lever, or what lies on top if none does.
    fn pull(&mut self, lever: Position) {
        let there = self.types_at(lever);
        let known = there.iter().find(|&&it| it == 2_772 || it == 2_773);
        let top = known.or(there.last()).copied();
        let top = top.unwrap_or_else(|| panic!("no lever at {lever}"));
        self.use_at(lever, top, UseOn::Itself { window: 1 });
    }

    /// Uses something the player carries, wherever it is, as a hotkey does.
    fn use_carried(&mut self, item: u16, on: UseOn) {
        self.now += 2_000;
        self.use_from(Spot::Body(0), 0, item, on);
    }

    /// The same, on something that lies on a tile.
    fn use_with(&mut self, item: u16, place: Position, type_id: u16) {
        let on = UseOn::Thing {
            spot: Spot::Tile(place),
            stack: self.index_of(place, type_id),
            type_id,
        };
        self.use_carried(item, on);
    }

    /// Lays something under the player and throws it on a tile.
    fn throw_down(&mut self, type_id: u16, to: Position) {
        let here = self.position();
        self.lay(type_id, 1, here);
        let order = MoveOrder {
            from: Spot::Tile(here),
            stack: self.index_of(here, type_id),
            type_id,
            to: Spot::Tile(to),
            count: 1,
        };
        let world = &self.world;
        world.borrow_mut().move_item(self.player, order, self.now);
        self.engine.settle(self.now);
        self.live(500);
    }

    /// Something a script tells, as a number.
    fn number(&self, source: &str) -> i64 {
        self.check(&format!("me:set_data('test.answer', {source})"));
        let world = self.world.borrow();
        let player = world.creature(self.player).unwrap().player().unwrap();
        match player.data.get("test.answer") {
            Some(&kinetix_core::Data::Whole(number)) => number,
            other => unreachable!("{other:?}"),
        }
    }
}

/// Pulls the lever of every fourth room and sees who and what is in there.
fn pull_every_fourth(first: i64) {
    let mut game = start();
    game.check(
        "for _, one in ipairs(team) do
            one:set_max_health(1000000)
            one:set_health(1000000)
            one:set_quest('U11_80.TheSecretLibrary.LiquidDeath.Questline', 6)
            one:set_quest('U8_2.ElementalSpheres.QuestLine', 1)
            one:set_quest('U10_94.HeartOfDestruction.Charges', 5)
            one:set_quest('U9_1.TheRookieGuard.Mission12', 11)
            for name, value in pairs({ Questline = 1, DragonCounter = 200, ChestCounter = 5, SecretsCounter = 3, GelidrazahAccess = 1 }) do
                one:set_quest('U11_02.TheFirstDragon.' .. name, value)
            end
            for _, area in ipairs({ 'roots', 'putrefactory', 'pillars', 'core' }) do
                one:set_data('rotten_blood.charges.' .. area, 100)
            end
            local taints = { 'Murcion', 'Chagorz', 'Ichgahal', 'Vemiath' }
            one:set_data('rotten_blood.taints', { bosses = taints, changed = time() })
            taints = { \"Goshnar's Malice\", \"Goshnar's Hatred\", \"Goshnar's Spite\", \"Goshnar's Cruelty\", \"Goshnar's Greed\" }
            one:set_data('soul_war.taints', { bosses = taints, changed = time() })
        end
        for index, item in ipairs({ 946, 947, 942, 948 }) do assert(team[index]:give(item)) end",
    );
    let (complaints, _guard) = Complaints::listen();
    let mut wrong = Vec::new();
    let rooms = game.number("#world.boss_rooms()");
    assert!(rooms > 80, "{rooms} rooms");
    for index in (first..=rooms).step_by(4) {
        // These three are on a map of their own; `levers.rs` goes there.
        let apart = "({ ['Mimar Haffar'] = 1, ['Maior Domus'] = 1, Phosphorus = 1 })";
        let apart = format!("{apart}[world.boss_rooms()[{index}]:name()] or 0");
        let door = format!("world.boss_rooms()[{index}].door and 1 or 0"); // no lever
        if game.number(&apart) == 1 || game.number(&door) == 1 {
            continue;
        }
        let room = format!("local room = world.boss_rooms()[{index}]\n");
        game.raise();
        // The lever is beside the first place, wherever the map put it.
        game.check(&format!(
            "{room}local found = room.lever or room.alone or room.lock
            local first = room.places[1]
            for x = -5, 5 do for y = -5, 5 do
                local tile = not found and world.tile(at(first.x + x, first.y + y, first.z))
                for _, item in ipairs(tile and tile:items() or {{}}) do
                    if item:action_id() ~= 0 and item:action_id() == room.action_id
                        or item:unique_id() ~= 0 and item:unique_id() == room.unique_id then
                        found = tile.position
                    end
                end
            end end
            assert(found, 'no lever: ' .. room:name())
            me:set_data('test.name', room:name())
            me:set_data('test.x', found.x) me:set_data('test.y', found.y) me:set_data('test.z', found.z)
            -- Whoever pulls it stands beside it.
            local places = {{ unpack(room.places) }}
            if room:name() ~= 'Lord of the Elements' then
                table.sort(places, function(one, other) return one:distance(found) < other:distance(found) end)
            end
            me:set_data('test.far', room.alone and 99 or places[1]:distance(found))
            for number, one in ipairs(team) do
                one:teleport(places[number] or at(32369, 32241, 7))
                -- The free quests come later and go past the arena of Chazorai.
                one:set_quest('U8_54.TheNewFrontier.Questline', 25)
                local hunting = include('quests/hunting_tasks')
                for _, boss in ipairs(hunting.bosses) do hunting.set(one, boss.quest, 1) end
                for _, quest in ipairs({{ 'MissionTiquandasRevenge', 'MissionDemodras', 'LugriNecromancers', 'BudrikMinos', 'PirateTask', 'GreenDjinnTask', 'BlueDjinnTask' }}) do hunting.set(one, quest, 1) end
            end"
        ));
        let part = |game: &Game, name: &str| game.number(&format!("me:data('test.{name}')"));
        let lever = Position::new(
            part(&game, "x").try_into().unwrap(),
            part(&game, "y").try_into().unwrap(),
            part(&game, "z").try_into().unwrap(),
        );
        complaints.take();
        let before = game.told().join(" / ");
        assert!(!before.contains("to wait"), "{index}: {before}");
        if game.number("me:data('test.far')") > 1 {
            game.check(&format!("{room}room:pull(me)"));
        } else if game.number(&format!("world.boss_rooms()[{index}].key or 0")) > 0 {
            let key = game.number(&format!("world.boss_rooms()[{index}].key"));
            let key = u16::try_from(key).unwrap();
            game.check(&format!("me:hand({key})"));
            let lock = *game.types_at(lever).last().unwrap();
            game.use_with(key, lever, lock);
            game.check(&format!(
                "assert(me:carries({key}) == 0, 'the key is whole')"
            ));
        } else {
            game.pull(lever);
        }
        if game.number(&format!(
            "world.boss_rooms()[{index}].difficulty and 1 or 0"
        )) == 1
        {
            game.check(&format!("{room}room:pull(me, 1)"));
        }
        let told = game.told().join(" / ");
        game.pass(1);
        let seen = game.engine.run(
            "a room",
            &format!(
                "{TEAM}{room}local name = room:name()
            local wait = room.trial and 0 or me:boss_wait_left(name)
            local inside = room.region:players()
            assert(room.fight, wait .. ' ' .. name .. ' did not begin')
            assert(#inside == math.min(5, #room.places), name .. ': inside are ' .. #inside)
            assert(not room.at or room.fight.boss:exists(), name .. ' is not there')
            assert((wait > 0) == (room.wait ~= 0), name .. ': the wait')
            assert(room:is_taken())"
            ),
        );
        if let Err(error) = seen {
            wrong.push(format!("{index}: {error} | {told}"));
        }
        for _ in 0..41 {
            game.check("for _, one in ipairs(team) do one:set_health(one:max_health()) end");
            game.pass(1);
        }
        let ends = game.engine.run(
            "a room",
            &format!(
            "{TEAM}{room}local name = room:name()
            assert(#room.region:monsters() > 0 or name == 'Lord of the Elements', name .. ': the room is empty')
            room:empty()
            assert(not room.fight)
            assert(#room.region:players() == 0, name .. ': someone stayed')
            assert(#room.region:monsters() == 0, name .. ': monsters stayed')
            assert(me:position():distance(room.exit) <= 1, name .. ': ' .. tostring(me:position()))"
        ),
        );
        if let Err(error) = ends {
            wrong.push(format!("{index}: {error}"));
        }
        game.pass(1);
        let complained = complaints.take();
        if !complained.is_empty() {
            wrong.push(format!("{index}: {complained}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[ignore = "needs the content and the map"]
fn every_lever_takes_the_team_in_1() {
    pull_every_fourth(1);
}

#[test]
#[ignore = "needs the content and the map"]
fn every_lever_takes_the_team_in_2() {
    pull_every_fourth(2);
}

#[test]
#[ignore = "needs the content and the map"]
fn every_lever_takes_the_team_in_3() {
    pull_every_fourth(3);
}

#[test]
#[ignore = "needs the content and the map"]
fn every_lever_takes_the_team_in_4() {
    pull_every_fourth(4);
}

#[test]
#[ignore = "needs the content and the map"]
fn a_room_refuses_and_lets_out_who_does_not_belong() {
    const LEVER: Position = Position::new(33_637, 32_562, 13);
    let mut game = start();
    let place = "local room = world.boss_room_of('Faceless Bane')
        me:teleport(room.places[1])
        team[2]:teleport(room.places[2])\n";
    let has = |told: &[String], text: &str| {
        assert!(told.iter().any(|it| it.contains(text)), "{text}: {told:?}");
    };
    let friend = game.world.borrow().player_named("Ann").unwrap();
    let level = |game: &Game, level| {
        let mut world = game.world.borrow_mut();
        let player = world.creature_mut(friend).unwrap().player_mut().unwrap();
        player.level = level;
    };
    game.check(place);
    level(&game, 249);
    game.told();
    game.pull(LEVER);
    has(&game.told(), "All players need to be level 250 or higher.");
    level(&game, 250);
    game.pull(LEVER);
    game.check("assert(#world.boss_room_of('Faceless Bane').region:players() == 2)");
    // The room is taken for whoever comes next.
    game.check(
        "local room = world.boss_room_of('Faceless Bane')
        team[3]:teleport(room.places[1])
        room:pull(team[3])
        team[3]:teleport(at(32369, 32241, 7))",
    );
    has(
        &game.told(),
        "There's already someone fighting with Faceless Bane.",
    );
    // Back into the same fight; the room of another one leads out.
    assert!(game.engine.login(friend, game.now));
    game.check(
        "local room = world.boss_room_of('Faceless Bane')
        assert(#room.region:players() == 2)
        team[4]:teleport(room.arrives[1])",
    );
    let other = game.world.borrow().player_named("Cid").unwrap();
    assert!(game.engine.login(other, game.now));
    game.check(
        "local room = world.boss_room_of('Faceless Bane')
        assert(team[4]:position():distance(room.exit) <= 1, tostring(team[4]:position()))
        local boss = room.region:monsters('Faceless Bane')[1]
        boss:set_immune(false)
        boss:hurt(boss:health())",
    );
    game.pass(1);
    has(
        &game.told(),
        "The Faceless Bane has been defeated. You have 60 seconds to leave the room.",
    );
    game.pass(61);
    game.check(
        "local room = world.boss_room_of('Faceless Bane')
        assert(#room.region:players() == 0 and not room.fight)",
    );
    game.check(place);
    game.told();
    game.pull(LEVER);
    let told = game.told();
    has(&told, "You have to wait ");
    has(&told, "to face Faceless Bane again!");
    // Those without a number do not share one wait.
    game.check(
        "me:start_boss_wait('The Ravager', 60)
        assert(me:boss_wait_left('The Ravager') > 0 and me:boss_wait_left('The Primal Menace') == 0)",
    );
}

#[test]
#[ignore = "needs the content and the map"]
fn the_four_levers_call_the_lord_of_the_elements() {
    let mut game = start();
    game.check(
        "local room = world.boss_room_of('Lord of the Elements')
        for index, place in ipairs(room.places) do team[index]:teleport(place) end
        room:pull(me)",
    );
    let told = game.told();
    assert!(
        told.iter()
            .any(|it| it.contains("one player of each vocation")),
        "{told:?}"
    );
    game.check(
        "local room = world.boss_room_of('Lord of the Elements')
        for index, item in ipairs({ 946, 947, 942, 948 }) do
            team[index]:set_quest('U8_2.ElementalSpheres.QuestLine', 1)
        end
        room:pull(me)
        assert(#room.region:players() == 0, 'without the items')
        for index, item in ipairs({ 946, 947, 942, 948 }) do assert(team[index]:give(item)) end
        room:pull(me)
        assert(#room.region:players() == 4)",
    );
    for (x, y) in [
        (33_273, 31_840),
        (33_262, 31_840),
        (33_262, 31_831),
        (33_273, 31_831),
    ] {
        game.check("assert(#world.creatures_named('Lord of the Elements') == 0)");
        let lever = Position::new(x, y, 12);
        game.stand_beside(lever);
        game.pull(lever);
    }
    game.check(
        "assert(#world.creatures_named('Lord of the Elements') == 1)
        assert(world.tile(at(33275, 31836, 12)):item(5072) and world.tile(at(33268, 31828, 12)):item(5071))
        for _, one in ipairs(world.creatures_named('Lord of the Elements')) do one:vanish() end",
    );
    game.pass(301);
    let told = game.told();
    assert!(
        told.iter().any(|it| it.contains("You have 5 minutes")),
        "{told:?}"
    );
    game.pass(300);
    game.check(
        "assert(#world.boss_room_of('Lord of the Elements').region:players() == 0)
        assert(not world.tile(at(33275, 31836, 12)):item(5072) and world.tile(at(33273, 31840, 12)):item(2772))",
    );
}

#[test]
#[ignore = "needs the content and the map"]
fn the_skirmish_is_won_or_lost_by_the_commanders() {
    let mut game = start();
    let begin = "local room = world.boss_room_of('Drume')
        me:start_boss_wait('Drume', 1)
        room:begin({ me }, room.arrives)
        assert(#room.region:monsters('Lion Commander') == 3 and #room.region:monsters('Usurper Commander') == 3)\n";
    let fall = "for _, one in ipairs(world.boss_room_of('Drume').region:monsters('%')) do
            one:hurt(one:health())
        end";
    game.check(begin);
    game.check(&fall.replace('%', "Usurper Commander"));
    game.pass(1);
    game.check(
        "assert(#world.creatures_named('Drume') == 1 and #world.creatures_named('Kesar') == 1)
        world.boss_room_of('Drume'):empty()",
    );
    game.check(begin);
    game.check(&fall.replace('%', "Lion Commander"));
    game.pass(1);
    let told = game.told();
    assert!(
        told.iter().any(|it| it.contains("You lost the skirmish.")),
        "{told:?}"
    );
    game.check("assert(me:position():distance(at(32453, 32503, 7)) <= 1)");
}

#[test]
#[ignore = "needs the content and the map"]
fn what_happens_in_the_rooms_as_time_goes() {
    let mut game = start();
    let (complaints, _guard) = Complaints::listen();
    let begin = |boss: &str| {
        format!(
            "local room = world.boss_room_of(\"{boss}\")
            for _, one in ipairs(team) do one:teleport(at(32369, 32241, 7)) end
            room:begin({{ me }}, room.arrives)\n"
        )
    };
    let pass = |game: &mut Game, seconds| {
        for _ in 0..seconds {
            game.check("me:set_health(me:max_health())");
            game.pass(1);
        }
    };
    game.check(&begin("Ravenous Hunger"));
    game.check(
        "local leiden = world.creatures_named('Leiden')[1]
        assert(leiden:health() <= leiden:max_health() / 2 + 1)",
    );
    game.check(&begin("The False God"));
    game.check("assert(world.tile(at(33158, 31910, 15)):item(25300), 'no wall')");
    pass(&mut game, 32);
    game.check(
        "assert(#world.creatures_named('Minotaur Idol') == 2)
        assert(not world.tile(at(33158, 31910, 15)):item(25300))",
    );
    game.check(&begin("The Source Of Corruption"));
    game.check("me:teleport(at(33030, 31910, 14))");
    pass(&mut game, 32);
    game.check("assert(#world.creatures_named('Dark Soul') == 1, 'dark souls ' .. #world.creatures_named('Dark Soul'))");
    game.check(&begin("The Armored Voidborn"));
    game.check("assert(world.tile(at(33135, 31856, 15)):item(6116) and world.tile(at(33140, 31860, 15)):item(6117), 'no torches')");
    game.check(&begin("Sir Nictros"));
    pass(&mut game, 17);
    game.check(
        "local nictros = world.creatures_named('Sir Nictros')[1]
        assert(nictros:position():distance(at(33426, 31437, 13)) <= 8, tostring(nictros:position()))
        assert(#world.creatures_named('Sir Baeloc') == 1)",
    );
    game.check(&begin("The Unwelcome"));
    pass(&mut game, 21);
    game.check("assert(#world.creatures_named('Brother Worm') == 1, 'worms ' .. #world.creatures_named('Brother Worm'))");
    // Every one of the week, whatever is today.
    game.check(
        "local room
        for _, one in ipairs(world.boss_rooms()) do
            room = one.region:contains(at(32208, 32048, 14)) and one or room
        end
        me:set_data('test.count', 0)
        for _, name in ipairs({ 'Plagueroot', 'Maxxenius', 'Alptramun', 'Malofur Mangrinder', 'Izcandar the Banished' }) do
            room.boss = name
            room:begin({ me }, room.arrives)
            assert(room.fight.boss:exists(), name)
        end",
    );
    pass(&mut game, 16);
    game.check("assert(#world.creatures_named('The Heat of Summer') == 3, 'heats ' .. #world.creatures_named('The Heat of Summer'))");
    let complained = complaints.take();
    assert!(complained.is_empty(), "{complained}");
}

/// Stands beside something and uses it.
fn touch(game: &mut Game, x: u16, y: u16, z: u8, kind: u16) {
    let place = Position::new(x, y, z);
    game.stand_beside(place);
    game.pass(1);
    game.use_at(place, kind, UseOn::Itself { window: 1 });
}

const FIRE: &str = "COMBAT_FIREDAMAGE";

/// Begins a fight with the whole team, or with some of it.
const FIGHTS: &str = "local function begin(name, count)
        local room, some = world.boss_room_of(name), {}
        assert(room, name)
        for index = 1, count or 1 do some[index] = team[index] end
        for _, one in ipairs(team) do one:set_health(one:max_health()) one:end_boss_wait(name) end
        local arrivals = {}
        for index in ipairs(some) do arrivals[index] = room.arrives[index] or room.arrives[1] end
        room:begin(some, arrivals)
        return room
    end
    local function only(name)
        local all = {}
        for _, one in ipairs(world.creatures_named(name)) do
            if one:health() > 0 then all[#all + 1] = one end
        end
        assert(#all == 1, #all .. ' of ' .. name)
        return all[1]
    end
    local function none(name) assert(#world.creatures_named(name) == 0, 'there is a ' .. name) end
    local function near(one, share, by)
        local is = one:health() / one:max_health() * 100
        assert(math.abs(is - share) <= (by or 1), one:name() .. ' is at ' .. is)
    end
\n";

impl Game {
    fn fight(&self, source: &str) {
        let whole = format!("{TEAM}{FIGHTS}{source}");
        if let Err(error) = self.engine.run("a fight", &whole) {
            panic!("{source}\n{error}");
        }
        self.engine.settle(self.now);
    }

    /// Someone hits the only monster of a name, for some of its health.
    fn hit(&mut self, name: &str, percent: u32, element: &str) {
        self.hit_as("Tester", name, percent, element);
    }

    fn hit_as(&mut self, who: &str, name: &str, percent: u32, element: &str) {
        let source = format!(
            "for _, one in ipairs(Game.getSpectators(Player('{who}'):getPosition(), false, false, 30, 30, 30, 30)) do
                if one:isMonster() and one:getName():lower() == (\"{name}\"):lower() and one:getHealth() > 0 then
                    local amount = math.floor(one:getMaxHealth() * {percent} / 100)
                    return doTargetCombatHealth(Player('{who}'), one, {element}, -amount, -amount, 0, ORIGIN_SPELL)
                end
            end
            error([[there is no {name}]])"
        );
        self.engine.run_old("a blow", &source).unwrap();
        self.engine.settle(self.now);
        // What a blow brings about comes right after it.
        self.wait(100);
    }
}

/// Lets time pass, and nobody dies.
fn stand(game: &mut Game, seconds: u32) {
    for _ in 0..seconds {
        game.check("for _, one in ipairs(team) do one:set_health(one:max_health()) end");
        game.pass(1);
    }
}

fn quiet(complaints: &Complaints) {
    let complained = complaints.take();
    assert!(complained.is_empty(), "{complained}");
}

fn was_told(game: &Game, text: &str) {
    let told = game.told();
    assert!(told.iter().any(|it| it.contains(text)), "{text}: {told:?}");
}
