// Kinetix Server - Copyright (C) 2026 Lucas Giovanni
// SPDX-License-Identifier: GPL-2.0-only

//! The scripts of Canary on the real map. Needs its folder:
//!
//! `cargo test --release -p kinetix-lua --test datapack -- --ignored`
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

mod common;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use common::{Game, own_scripts};
use kinetix_core::{Attribute, Data, Position};
use kinetix_data::{items::ItemTypes, map::BaseMap};
use kinetix_game::{UseOn, World};
use kinetix_lua::Folders;

const ITSELF: UseOn = UseOn::Itself { window: 0 };
const BACKPACK: u16 = 2854;

/// Position of the first door of a type with nothing special about it.
fn plain_door(game: &Game, type_id: u16) -> Position {
    let world = game.world.borrow();
    let mut places = (32_000..33_200)
        .flat_map(|x| (31_600..32_400).map(move |y| Position::new(x, y, 7)))
        .filter(|&at| world.marks_at(at).any(|marks| marks.type_id == type_id));
    places.next().unwrap()
}

#[test]
#[ignore = "needs the content and the map"]
fn levers_chests_doors_and_depots_work() {
    let (mut game, report) = Game::on_the_real_map();
    assert!(report.broken.len() < 5, "{:#?}", report.broken);
    assert!(report.ready > 900, "{}", report.ready);
    game.run(&format!("assert(world.players()[1]:give({BACKPACK}))"));
    game.told();

    dawnport_lever(&mut game);
    sewer_lever(&mut game);
    chest(&mut game);
    door(&mut game);
    depot(&game);
}

/// Whoever steps in front of a locker is told what is in the depot.
fn depot(game: &Game) {
    const COIN: u16 = 3_031;
    let before_locker = Position::new(32_332, 31_778, 5);
    let mut world = game.world.borrow_mut();
    world.equip(game.player, Vec::new());
    let inside = world.depot_box(game.player, 1).unwrap();
    for (type_id, count) in [(BACKPACK, 1), (COIN, 100), (COIN, 40)] {
        let item = world.create_item(type_id, count).unwrap();
        world.put_inside(inside, item).unwrap();
    }
    assert!(world.add_stashed(game.player, 3_030, 7));
    drop(world);
    game.place(before_locker);
    let told = game.told();
    let text = "Your depot contains 141 items using 3 out of 2000 available slots. \
                Your stash contains 7 items.";
    let times = told.iter().filter(|it| *it == text).count();
    assert_eq!(times, 1, "{told:?}");
}

fn dawnport_lever(game: &mut Game) {
    let (lever, bridge) = (
        Position::new(32_107, 31_901, 7),
        Position::new(32_106, 31_903, 7),
    );
    game.place(Position::new(32_107, 31_902, 7));
    assert!(game.types_at(bridge).contains(&4_598));
    game.use_at(lever, 9_125, ITSELF);
    assert!(game.types_at(bridge).contains(&5_769), "the bridge is up");
    assert!(game.types_at(lever).contains(&21_290));
    game.wait(8_000);
    game.use_at(lever, 9_125, ITSELF);
    assert!(game.types_at(bridge).contains(&4_598), "and down again");
}

fn sewer_lever(game: &mut Game) {
    let lever = Position::new(32_098, 32_204, 8);
    let bridge = Position::new(32_100, 32_205, 8);
    let start = game.types_at(bridge);
    game.place(Position::new(32_098, 32_205, 8));
    let (left, right) = (2_772, 2_773);
    let first = if game.types_at(lever).contains(&left) {
        left
    } else {
        right
    };
    game.use_at(lever, first, ITSELF);
    assert_ne!(game.types_at(bridge), start);
    game.use_at(lever, left + right - first, ITSELF);
    assert_eq!(game.types_at(bridge)[0], start[0]);
}

/// A chest with a bag, a key and cookies; it gives them once.
fn chest(game: &mut Game) {
    let (key, cookie) = (2_970, 3_598);
    let chest = Position::new(32_648, 31_905, 3);
    let beside = (0..9).map(|n| Position::new(chest.x + n % 3 - 1, chest.y + n / 3 - 1, 3));
    let free = |&at: &Position| {
        let world = game.world.borrow();
        world.traits(at).has_ground() && !world.traits(at).blocks()
    };
    let mut beside = beside;
    let beside = beside.find(free).unwrap();
    game.place(beside);
    game.told();
    game.use_at(chest, 2_472, ITSELF);
    let told = game.told();
    assert!(told[0].starts_with("You have found a bag"), "{told:?}");
    game.use_at(chest, 2_472, ITSELF);
    assert_eq!(game.told(), ["The chest is empty."]);
    let world = game.world.borrow();
    assert_eq!(world.count_carried(game.player, cookie, None), 27);
    assert_eq!(world.count_carried(game.player, key, None), 1);
    let player = world.creature(game.player).unwrap().player().unwrap();
    let mut done = player.data.names("storage.");
    assert!(done.any(|name| player.data.get(name) == Some(&Data::Whole(1))));
}

fn door(game: &mut Game) {
    let at = plain_door(game, 1_629);
    game.place(at);
    let mark = |game: &Game, id: i64| {
        let mut world = game.world.borrow_mut();
        let index = usize::from(game_index(&world, at, 1_629));
        let door = world.point_at(at, index).unwrap();
        let door = world.hold(&door).unwrap();
        world.set_attribute(door, "action_id", Some(Attribute::Number(id)));
    };
    mark(game, 1_001);
    game.told();
    game.use_at(at, 1_629, ITSELF);
    assert_eq!(game.told(), ["It is locked."]);
    mark(game, 0);
    game.use_at(at, 1_629, ITSELF);
    assert!(game.types_at(at).contains(&1_630), "open");
    game.use_at(at, 1_630, ITSELF);
    assert!(game.types_at(at).contains(&1_629), "closed");
    assert_ne!(game.position(), at, "with no one inside");
}

fn game_index(world: &World, at: Position, type_id: u16) -> u8 {
    let index = world
        .marks_at(at)
        .position(|marks| marks.type_id == type_id);
    u8::try_from(index.unwrap()).unwrap()
}

/// Not a test: lists what the scripts of Canary still ask for.
#[test]
#[ignore = "needs the content and the map"]
fn what_scripts_wait_for() {
    let content = common::content();
    let read = |path: &str| fs::read(content.join(path)).unwrap();
    let mut types = ItemTypes::from_appearances(&read("items/appearances.dat")).unwrap();
    types.apply_xml(&read("items/items.xml")).unwrap();
    let world = World::new(BaseMap::default(), types);
    let game = Game::new(world, Position::new(32_369, 32_241, 7));
    let folders = Folders {
        own: own_scripts(),
        ported: Some(content),
    };
    let report = game.engine.load(&folders).unwrap();
    for reason in report.broken.iter().chain(&report.waiting) {
        println!("{reason}");
    }
    println!("{:?}\n{:?}", report.missing, report.unheard);
}

/// Names told as `kind("Name"` at the start of a line, in every file below.
fn told_as(kind: &str, folder: &std::path::Path, names: &mut Vec<String>) {
    let start = format!("{kind}(\"");
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            told_as(kind, &path, names);
        } else if path.extension().is_some_and(|it| it == "lua") {
            let text = fs::read_to_string(&path).unwrap();
            let told = text.lines().filter_map(|line| {
                let (_, rest) = line.split_once(&start)?;
                rest.split_once('"').map(|(name, _)| name.to_owned())
            });
            names.extend(told);
        }
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn monsters_drop_what_can_be_taken_and_call_who_exists() {
    // What the right item is was not found yet; the last is never opened.
    const KNOWN: [(&str, u16); 3] = [
        ("Zamulosh", 22_555),
        ("Thawing Dragon Lord", 7_741),
        ("Mechanical Fighter", 4_849),
    ];
    let (game, _) = Game::on_the_real_map();
    let world = game.world.borrow();
    let mut names = Vec::new();
    told_as("monster", &own_scripts().join("monsters"), &mut names);
    assert!(names.len() > 1_700, "{}", names.len());

    let mut wrong = Vec::new();
    for name in &names {
        let Some(kind) = world.monster_kind(name) else {
            wrong.push(format!("{name} is not there"));
            continue;
        };
        for drop in &kind.loot {
            let taken = world.item_types().get(drop.type_id);
            let known = KNOWN.contains(&(name.as_str(), drop.type_id));
            if !known && !taken.is_some_and(|it| it.takeable) {
                wrong.push(format!("{name} drops {}, never taken", drop.type_id));
            }
        }
        for calling in &kind.callings {
            if world.monster_kind(&calling.name).is_none() {
                wrong.push(format!("{name} calls {}, unknown", calling.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
#[ignore = "needs the content and the map"]
fn nobody_gets_rich_between_two_shops() {
    const GOLD: u16 = 3_031;
    let (game, _) = Game::on_the_real_map();
    let world = game.world.borrow();
    let mut names = Vec::new();
    told_as("npc", &own_scripts().join("npcs"), &mut names);
    let kinds = names.iter().filter_map(|name| world.npc_kind(name));
    let goods: Vec<_> = kinds
        // Gives things away to who tries the server; it stands nowhere.
        .filter(|kind| kind.currency == GOLD && &*kind.name != "Test Server")
        .flat_map(|kind| kind.goods.iter().map(move |good| (&kind.name, good)))
        .collect();
    assert!(goods.len() > 11_000, "{}", goods.len());

    let mut best = std::collections::HashMap::new();
    for (buyer, good) in goods.iter().filter(|(_, good)| good.offer > 0) {
        let most = best.entry(good.type_id).or_insert((good.offer, *buyer));
        if good.offer > most.0 {
            *most = (good.offer, *buyer);
        }
    }
    let mut wrong = Vec::new();
    for (seller, good) in goods.iter().filter(|(_, good)| good.price > 0) {
        if let Some((offer, buyer)) = best.get(&good.type_id)
            && *offer > good.price
        {
            let (item, price) = (good.type_id, good.price);
            wrong.push(format!("{item}: {price} at {seller}, {offer} at {buyer}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The prices of what each NPC trades: what players pay and what they get.
type Shops = BTreeMap<String, BTreeMap<u16, [BTreeSet<u32>; 2]>>;

fn note_prices(shops: &mut Shops, name: &str, type_id: u16, prices: [u32; 2]) {
    let shop = shops.entry(name.to_lowercase()).or_default();
    let known = shop.entry(type_id).or_default();
    for (known, price) in known.iter_mut().zip(prices) {
        if price > 0 {
            known.insert(price);
        }
    }
}

#[test]
#[ignore = "needs the content and the map"]
fn shops_are_as_the_official_client_tells() {
    // They trade by talking, without a window. Cillia stands nowhere.
    const TALKERS: [&str; 6] = ["cillia", "hjaern", "jorge", "lucius", "minzy", "ruprecht"];
    // The client does not tell of them: the first ones are from the wiki, the
    // rest are ours and stand nowhere.
    const UNTOLD: [&str; 13] = [
        "andrew lyze",
        "buddel",
        "elgar",
        "archery",
        "archery rook",
        "battlemart",
        "canary",
        "imbuement assistant",
        "rashid of island",
        "runtel blackspark",
        "test server",
        "the lootmonger",
        "zuma magehide",
    ];
    // Official NPCs that are not here yet.
    const MISSING: usize = 26;

    let (game, _) = Game::on_the_real_map();
    let world = game.world.borrow();
    let mut names = Vec::new();
    told_as("npc", &own_scripts().join("npcs"), &mut names);
    let mut ours = Shops::new();
    // Some have one name in several places, and the client knows only that.
    let mut everyone = BTreeSet::new();
    for kind in names.iter().filter_map(|name| world.npc_kind(name)) {
        everyone.insert(kind.name.to_lowercase());
        for good in kind.goods.iter() {
            let prices = [good.price, good.offer];
            note_prices(&mut ours, &kind.name, good.type_id, prices);
            // Kevin makes mail cheaper with the first rank he gives.
            if let (3503 | 3505, Some((_, rank))) = (good.type_id, &good.needs) {
                assert_eq!(*rank, 1, "{}", kind.name);
            }
        }
    }
    let file = fs::read(common::content().join("items/appearances.dat")).unwrap();
    let mut official = Shops::new();
    for sale in kinetix_data::sales::read(&file).unwrap() {
        note_prices(
            &mut official,
            &sale.npc,
            sale.type_id,
            [sale.price, sale.offer],
        );
    }

    let mut wrong = Vec::new();
    let mut missing = 0;
    for (name, goods) in &official {
        if TALKERS.contains(&name.as_str()) {
            continue;
        }
        if !everyone.contains(name) {
            missing += 1;
            continue;
        }
        let shop = ours.remove(name).unwrap_or_default();
        let types: BTreeSet<_> = goods.keys().chain(shop.keys()).collect();
        for type_id in types {
            let (told, has) = (goods.get(type_id), shop.get(type_id));
            if told != has {
                wrong.push(format!("{name}, {type_id}: {has:?} and not {told:?}"));
            }
        }
    }
    let untold = ours.keys().filter(|name| !UNTOLD.contains(&name.as_str()));
    wrong.extend(untold.map(|name| format!("{name} is no trader")));
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(missing <= MISSING, "{missing}");
}

/// Which creatures the bestiary holds and which of them can be a prey, as the
/// official client 15.40 lists them. Kept as one number, for the list itself is
/// not ours to share.
#[test]
#[ignore = "needs the content and the map"]
fn the_bestiary_holds_what_the_official_client_lists() {
    const BEASTS: usize = 845;
    const PREYS: usize = 641;
    const SUM: u32 = 158119353;

    let (game, _) = Game::on_the_real_map();
    let world = game.world.borrow();
    let beasts: Vec<_> = (0..=u16::MAX)
        .filter_map(|race| world.beast(race).map(|kind| (race, kind.preyable)))
        .collect();
    let sum = beasts.iter().fold(0_u32, |sum, &(race, preyable)| {
        let part = u32::from(race) * 2 + u32::from(preyable);
        sum.wrapping_mul(31).wrapping_add(part)
    });
    let preys = beasts.iter().filter(|(_, preyable)| *preyable).count();
    assert_eq!((beasts.len(), preys, sum), (BEASTS, PREYS, SUM));
}

/// An item that promises to make better a spell nobody knows does nothing.
#[test]
#[ignore = "needs the content and the map"]
fn items_make_better_spells_that_exist() {
    let content = common::content();
    let read = |path: &str| fs::read(content.join(path)).unwrap();
    let mut types = ItemTypes::from_appearances(&read("items/appearances.dat")).unwrap();
    types.apply_xml(&read("items/items.xml")).unwrap();
    let (game, _) = Game::on_the_real_map();
    let world = game.world.borrow();
    let (mut count, mut wrong) = (0, BTreeSet::new());
    for notes in (1..=u16::MAX).filter_map(|id| types.notes(id)) {
        for augment in &notes.augments {
            count += 1;
            let known = kinetix_data::proficiency::Augment::named(&augment.what).is_some();
            if augment.amount.is_some() && (!known || world.spell_named(&augment.spell).is_none()) {
                wrong.insert((augment.spell.clone(), augment.what.clone()));
            }
        }
    }
    assert!(count > 100, "{count}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
