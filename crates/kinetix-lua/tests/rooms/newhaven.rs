// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! Newhaven: from the choice of the vocation to the ferry that never returns.

use super::*;
use kinetix_data::spawns;
use kinetix_game::GameEvent;

const PHYSICAL: &str = "COMBAT_PHYSICALDAMAGE";
const CHOOSES: u8 = 0x6E;
const SHOWS_LESSON: u8 = 0xDC;
const HELPERS: &str = "
    local function is(x, y, z) assert(me:position() == at(x, y, z), tostring(me:position())) end
    local function has(kind, amount) assert(me:carries(kind) == amount, kind .. ' x' .. me:carries(kind)) end
    local function quest(name, value) assert(me:quest(name) == value, name .. ' is ' .. me:quest(name)) end ";

fn at(x: u16, y: u16, z: u8) -> Position {
    Position::new(x, y, z)
}

/// Someone new, on the islet of the temple.
pub(super) fn arrive() -> Game {
    let game = start_with_no_quests();
    let places = std::fs::read_to_string(common::content().join("world/otservbr-npc.xml"));
    let places = spawns::read(&places.unwrap()).unwrap();
    game.world.borrow_mut().settle_npcs(&places);
    game.act(
        "for slot = 1, 10 do local item = me:worn(slot) if item then item:remove(item:count()) end end
        me:hand(2854) me:retrain(0) me:set_town(33)",
    );
    {
        let mut world = game.world.borrow_mut();
        let player = world.creature_mut(game.player).unwrap();
        let player = player.player_mut().unwrap();
        player.capacity = 10_000_000;
        player.level = 1;
        player.experience = 0;
    }
    game.place(at(32_536, 32_514, 7));
    game
}

impl Game {
    pub(super) fn act(&self, source: &str) {
        self.fight(&format!("{HELPERS}{source}"));
    }

    fn choose(&self, number: u8) {
        let _ = self
            .engine
            .receive(self.player, CHOOSES, &[number], self.now);
        self.engine.settle(self.now);
    }

    pub(super) fn talk_to(&mut self, near: Position, words: &[&str]) -> String {
        let free = self.free_beside(near).unwrap();
        self.place(free);
        self.events();
        let mut answers = String::new();
        for &word in ["hi"].iter().chain(words).chain(&["bye"]) {
            self.world.borrow_mut().address(self.player, word, true);
            self.engine.settle(self.now);
            self.live(4_000);
            for event in self.events() {
                match event {
                    GameEvent::Answered { text, .. } => {
                        answers.push_str(&text);
                        answers.push(' ');
                    }
                    GameEvent::Sent { message, .. } if message.first() == Some(&SHOWS_LESSON) => {
                        answers.push_str(&format!("[lesson {}] ", message[1]));
                    }
                    _ => {}
                }
            }
        }
        answers
    }

    pub(super) fn grow_to(&self, level: u32) {
        self.world
            .borrow_mut()
            .creature_mut(self.player)
            .unwrap()
            .player_mut()
            .unwrap()
            .level = level;
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn a_vocation_is_chosen_once_and_only_on_the_islet() {
    let game = arrive();
    let (complaints, _guard) = Complaints::listen();
    // The way to the village is closed until then.
    game.act("me:teleport(at(32538, 32514, 7)) assert(me:position().x < 32542) assert(me:vocation() == 0)");
    for wrong in [0, 6, 255] {
        game.choose(wrong);
    }
    let _ = game.engine.receive(game.player, CHOOSES, &[], game.now);
    game.act("assert(me:vocation() == 0) quest('Newhaven.Welcome', 0)");
    // Nor does it work from anywhere else, or for who lives elsewhere.
    game.act("me:teleport(at(32545, 32514, 7))");
    game.choose(1);
    game.act("assert(me:vocation() == 0) me:teleport(at(32536, 32514, 7)) me:set_town(8)");
    game.choose(1);
    game.act("assert(me:vocation() == 0) me:set_town(33)");
    game.choose(2);
    game.act(
        "assert(me:vocation() == 3) quest('Newhaven.Welcome', 1)
        has(3350, 1) assert(me:find(35562)) has(3562, 1) has(21470, 100) has(266, 7)",
    );
    // For good.
    game.choose(1);
    game.act("assert(me:vocation() == 3) has(3267, 0) has(3350, 1)");
    game.act("me:teleport(at(32538, 32514, 7)) is(32544, 32514, 7)");
    assert_eq!(complaints.take(), "");
}

#[test]
#[ignore = "needs the content and the map"]
fn each_vocation_gets_its_own_gear() {
    let (complaints, _guard) = Complaints::listen();
    for (number, vocation, gear) in [
        (1, 4, [3_267, 3_412, 3_355]),
        (3, 1, [21_348, 21_400, 3_562]),
        (4, 2, [21_350, 21_400, 3_559]),
        (5, 9, [50_166, 3_552, 3_562]),
    ] {
        let game = arrive();
        complaints.take();
        game.choose(number);
        game.act(&format!("assert(me:vocation() == {vocation})"));
        for kind in gear {
            game.act(&format!("has({kind}, 1)"));
        }
        assert_eq!(complaints.take(), "");
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn the_village_gives_two_missions_and_a_way_out() {
    let mut game = arrive();
    let (complaints, _guard) = Complaints::listen();
    game.choose(1);

    let gustavo = at(32_560, 32_488, 7);
    let told = game.talk_to(gustavo, &["goblins", "goblins"]);
    assert!(told.contains("take down twenty"), "{told}");
    assert!(told.contains("still 20 left"), "{told}");
    game.act("quest('Newhaven.Goblins', 1)");
    // They count together, and what is not of the clan does not.
    let kill = |game: &mut Game, name: &str| {
        game.act(&format!("world.monster('{name}', me:position())"));
        game.hit(name, 100, PHYSICAL);
        game.live(200);
    };
    game.place(at(32_563, 32_481, 7)); // out of the village
    for _ in 0..10 {
        kill(&mut game, "Muglex Clan Footman");
    }
    kill(&mut game, "Rat");
    for _ in 0..9 {
        kill(&mut game, "Muglex Clan Assassin");
    }
    game.act("quest('Newhaven.GoblinsKilled', 19) quest('Newhaven.Goblins', 1)");
    kill(&mut game, "Muglex Clan Assassin");
    game.act("quest('Newhaven.Goblins', 2)");
    let told = game.talk_to(gustavo, &["mission", "mission"]);
    assert!(told.contains("take this ring"), "{told}");
    game.act("quest('Newhaven.Goblins', 3) has(52732, 1)");

    let (viola, chest) = (at(32_571, 32_507, 7), at(32_614, 32_419, 7));
    let look = |game: &mut Game| {
        game.place(at(32_614, 32_420, 7));
        game.use_at(chest, 2_472, UseOn::Itself { window: 1 });
        game.live(300);
    };
    look(&mut game);
    game.act("has(51977, 0)");
    let told = game.talk_to(viola, &["mission", "yes"]);
    assert!(told.contains("I saw a ghost take it"), "{told}");
    let told = game.talk_to(viola, &["mission", "yes"]);
    assert!(told.contains("You do not have it"), "{told}");
    look(&mut game);
    look(&mut game);
    game.act("has(51977, 1)");
    let told = game.talk_to(viola, &["mission", "yes", "mission"]);
    assert!(told.contains("Take my scarf"), "{told}");
    game.act("quest('Newhaven.Book', 2) has(51977, 0) has(3572, 1)");

    // The ferry house opens at level 8, and so does the passage.
    let gate = |game: &mut Game| {
        game.live(1_000);
        game.use_at(at(32_556, 32_497, 7), 51_778, UseOn::Itself { window: 1 });
        game.live(300);
        game.position().x
    };
    game.grow_to(7);
    game.place(at(32_557, 32_497, 7));
    assert_eq!(gate(&mut game), 32_557);
    let anna = at(32_552, 32_497, 7);
    let told = game.talk_to(anna, &["passage", "yes"]);
    assert!(told.contains("not ready"), "{told}");
    game.act("assert(me:town() == 33)");
    game.grow_to(8);
    game.place(at(32_557, 32_497, 7));
    assert_eq!(gate(&mut game), 32_555);
    assert_eq!(gate(&mut game), 32_557);
    // The client opens its map of the main continent.
    let told = game.talk_to(anna, &["passage", "yes"]);
    assert_eq!(told.matches("[lesson 13]").count(), 1, "{told}");
    game.act("assert(me:town() == 34) quest('Newhaven.Welcome', 2) assert(me:position():distance(world.town(34).temple) <= 1)");
    // The ship is paid once.
    game.act("me:hand(53167, 1)");
    let told = game.talk_to(at(31_973, 31_892, 6), &["thais", "yes"]);
    game.act("is(32310, 32210, 6)");
    assert!(!told.contains("[lesson"), "{told}");
    assert_eq!(complaints.take(), "");
}

#[test]
#[ignore = "needs the content and the map"]
fn the_seagull_takes_only_those_without_a_vocation() {
    let mut game = arrive();
    let (complaints, _guard) = Complaints::listen();
    let seagull = at(32_535, 32_512, 7);
    game.talk_to(seagull, &["rookgaard", "yes", "no"]);
    game.act("assert(me:town() == 33)");
    game.talk_to(seagull, &["rookgaard", "yes", "sure"]);
    game.act("assert(me:town() == 3 and me:vocation() == 0) assert(me:position():distance(world.town(3).temple) <= 1)");
    // Nobody chooses a vocation there.
    game.choose(1);
    game.act("assert(me:vocation() == 0)");

    let mut game = arrive();
    game.choose(1);
    game.talk_to(seagull, &["rookgaard", "yes", "sure"]);
    game.act("assert(me:town() == 33)");
    assert_eq!(complaints.take(), "");
}
