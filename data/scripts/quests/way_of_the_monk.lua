-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- The Way of the Monk: the shrines of the Merudri and the way to the Blue
-- Valley.
local findings, places = include("quests/findings"), include("quests/places")
local shrines = include("quests/merudri_shrines")
local at = world.position

local WAY = "U14_15.TheWayOfTheMonk."
local COUNT = WAY .. "ShrinesCount"
local NOT_YET = "The Three-Fold Path dictates the order of the shrines to visit and when to do this. "
	.. "This is either not the time for this shrine or you are not yet experienced enough to prepare "
	.. "yourself for the gifts of the Merudri."
local HONOURED = "You honour the ways of the Merudri at the shrine of %s."

-- They burn for a while after each prayer.
local OUT, LIT, BURNS_FOR = 50242, 50244, 30

local function light(shrine)
	local place = shrine:position()
	world.effect(place, "fire attack")
	if shrine:type() == LIT or shrine:become(LIT) then
		after(BURNS_FOR * 1000, function()
			places.change(LIT, OUT, place)
		end)
	end
end

-- Those of other vocations are given experience alone.
local FIRST_MONK, OTHERS_LEARN = 9, 300

for number, shrine in ipairs(shrines) do
	on.use({
		position = { at(unpack(shrine.at)), shrine.also_at and at(unpack(shrine.also_at)) },
		run = function(use)
			local player = use.player
			light(use.item)
			if player:quest(COUNT) ~= number or player:level() < shrine.level then
				player:message(NOT_YET)
				return
			end
			local is_monk = player:vocation() >= FIRST_MONK
			findings.take(player, {
				gives = is_monk and shrine.item and { { shrine.item, 1 } } or {},
				found = HONOURED:format(shrine.name),
				taken = function()
					player:set_quest(COUNT, number + 1)
					if is_monk and shrine.spell then
						player:learn(shrine.spell)
					end
					local experience = shrine.experience or (is_monk and 0 or OTHERS_LEARN)
					player:gain_experience(experience)
				end,
			})
		end,
	})
end

-- The four of Dawnport.
for _, shrine in ipairs({
	{ at(32046, 31861, 5), "DawnportFirstShrine" },
	{ at(32082, 31879, 5), "DawnportSecondShrine" },
	{ at(32048, 31888, 6), "DawnportThirdShrine" },
	{ at(32067, 31915, 6), "DawnportFourthShrine" },
}) do
	on.use({
		position = shrine[1],
		run = function(use)
			local player = use.player
			light(use.item)
			if player:quest(WAY .. shrine[2]) >= 1 then
				player:message(NOT_YET)
				return
			end
			player:set_quest(WAY .. shrine[2], 1)
			player:gain_experience(50)
			player:message(HONOURED:format("Darkness"))
		end,
	})
end

-- The ways to the Blue Valley. It takes everyone back to where they came from.
local CAME_FROM = "blue-valley-destination"
local gates = {
	peninsula = { at = at(32456, 32290, 7), beside = at(32456, 32292, 7) },
	adventurer = { at = at(32203, 32303, 6), beside = at(32203, 32304, 6) },
}
local valley = { at = at(33615, 31491, 7), beside = at(33614, 31494, 7) }

local function travel(player, to)
	player:teleport(to.beside)
	world.effect(to.at, "energy hit")
	world.effect(to.beside, "energy hit")
end

for name, gate in pairs(gates) do
	on.use({
		position = gate.at,
		run = function(use)
			use.player:set_data(CAME_FROM, name)
			travel(use.player, valley)
		end,
	})
end

on.use({
	position = { valley.at, at(33601, 31468, 7), at(33605, 31468, 7) },
	run = function(use)
		travel(use.player, gates[use.player:data(CAME_FROM)] or gates.peninsula)
	end,
})
