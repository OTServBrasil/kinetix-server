-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- Targuna: what its three missions ask for away from who gives them.
local findings, hunts, places = include("quests/findings"), include("quests/hunts"), include("quests/places")
local targuna, tools = include("targuna"), include("tools/quests")
local at = world.position

local POFF, GREEN = "poff", "green magic"

------------------------------------------- what the island teaches

-- Who comes to the village for the first time has five small things to try.
-- They may be done in any order.
-- ASSUMED(15.40): that they begin on arrival, and that any bank, stash and
-- shrine counts.
local VILLAGE = world.region({ areas = {
	{ 31900, 31855, 31985, 31940, 5 }, { 31900, 31855, 31985, 31940, 6 }, { 31900, 31855, 31985, 31940, 7 },
} })

VILLAGE:on_enter(function(creature)
	if not creature:is_player() then
		return
	end
	for _, lesson in pairs(targuna.LESSONS) do
		if creature:quest(lesson) < 1 then
			targuna.begin(creature, lesson)
		end
	end
end)

local function learned(what)
	return function(player)
		if player:quest(targuna.LESSONS[what]) == 1 then
			player:set_quest(targuna.LESSONS[what], 2)
		end
	end
end

on.daily_reward(learned("reward"))
for _, service in ipairs({ "deposit", "withdraw", "stow", "unstow" }) do
	on.served(service, learned(service))
end

---------------------------------------------------------- an ancient enemy

hunts.advance({
	monster = "Lizard Commander",
	within = world.region({ areas = { { 31900, 31900, 31970, 31965, 9 } } }),
	party = true,
	quest = targuna.LIZARDS, from = 1, to = 2,
})

---------------------------------------------------- a long lost treasure

local ARAGONIA = world.region({ areas = { { 33465, 32675, 33565, 32765, 7 } } })

hunts.each({
	monster = { "Pirate Navigator", "Pirate Gunner", "Pirate Cook", "Pirate Quartermaster", "Sea Captain" },
	within = ARAGONIA,
	party = true,
	run = function(player)
		local killed = player:quest(targuna.PIRATES)
		if player:quest(targuna.TREASURE) == 1 and killed < targuna.PIRATES_WANTED then
			player:set_quest(targuna.PIRATES, killed + 1)
		end
	end,
})

-- ASSUMED(15.40): how long until another egg lies there, and the words. The
-- client has the same object without an egg, which is what stays meanwhile.
local EGG, NO_EGG, EGG_AGAIN = 53140, 53141, 60

on.use({
	type = EGG,
	run = function(use)
		local player, place = use.player, use.item:position()
		if not place or not ARAGONIA:contains(place) then
			return false
		end
		local saved = player:quest(targuna.EGGS)
		if player:quest(targuna.TREASURE) ~= 1 or saved >= targuna.EGGS_WANTED then
			player:message("You do not need any more of these eggs.")
		elseif places.turn_for(use.item, NO_EGG, EGG_AGAIN) then
			player:set_quest(targuna.EGGS, saved + 1)
			player:message(("You saved a tortoise egg (%d of %d)."):format(saved + 1, targuna.EGGS_WANTED))
			world.effect(place, POFF)
		end
	end,
})

-- Castles of sand all over the island: who steps on one ruins it.
-- ASSUMED(15.40): that it turns into this heap, and how long until it stands
-- again.
local CASTLE, HEAP, CASTLE_AGAIN = 53071, 53072, 60

on.step_in({
	type = CASTLE,
	run = function(step)
		local player, castle = step.creature, places.find(CASTLE, step.position)
		if not player:is_player() or not castle or not ARAGONIA:contains(step.position) then
			return
		end
		places.turn_for(castle, HEAP, CASTLE_AGAIN)
		player:message("That is not very friendly of you.")
		player:count_toward("Castle Crasher", 10)
	end,
})

-- ASSUMED(15.40): how long the hole stays open.
local SPOT, HOLE, OPEN_FOR = at(31948, 31924, 7), 615, 30
local SAND = 53631

tools.want("shovel", {
	position = SPOT,
	run = function(use, _, tile)
		local sand = tile:item(SAND)
		if not sand or use.player:quest(targuna.TREASURE) < 3 then
			return false
		end
		places.turn_for(sand, HOLE, OPEN_FOR)
		world.effect(SPOT, POFF)
	end,
})

-- Who came by ship is welcomed by the place of the treasure (TibiaWiki).
-- ASSUMED(15.40): from how near.
local BY_THE_SPOT = world.region({ areas = { { SPOT.x - 3, SPOT.y - 3, SPOT.x + 3, SPOT.y + 3, SPOT.z } } })

BY_THE_SPOT:on_enter(function(creature)
	if creature:is_player() then
		targuna.welcome(creature)
	end
end)

findings.add({
	position = at(31944, 31924, 8),
	quest = targuna.TREASURE, from = 3, to = 4,
	gives = { { 53074, 1 } },
	found = "You have found an adventurer backpack.",
	empty = "The chest is empty.",
})

------------------------------------------------------------- burning heat

-- ASSUMED(15.40): the words.
tools.use_on(targuna.TURNIPS, {
	type = 53439,
	run = function(use, ram)
		local player = use.player
		if not player:give_mount(targuna.RAM) then
			player:message("The ram is your friend already.")
			return
		end
		use.item:remove(1)
		player:achieve("A reliable Friend")
		player:say("You tamed the reliable ram.")
		world.effect(ram:position(), GREEN)
	end,
})
