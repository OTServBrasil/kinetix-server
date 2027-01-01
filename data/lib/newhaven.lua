-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- Newhaven: the island where new characters choose what to be, and learn to
-- fight before they sail away for good.
local towns = include("towns")
local at = world.position

-- "Welcome to the Main Continent", with the map of the world.
-- ASSUMED(15.40): the official client has it, but does not tell that it is
-- shown to who arrives on Targuna.
local MAIN_CONTINENT = 13

local newhaven = {
	TOWN = towns.NEWHAVEN,
	LEAVES_AT = 8, -- the level that opens the ferry house
	QUEST = "Newhaven.Welcome", -- 1 from the choice on, 2 once gone
	GOBLINS = "Newhaven.Goblins", -- 1 on the hunt, 2 with enough of them, 3 thanked
	KILLED = "Newhaven.GoblinsKilled",
	WANTED = 20,
	BOOK = "Newhaven.Book", -- 1 looking for it, 2 brought
}

-- The islet of the temple, with water all around.
local ISLET = { from = at(32532, 32511, 7), to = at(32539, 32517, 7) }

-- By vocation: the most its magic level grows to there (tibia.com, manual).
local MOST_MAGIC = { 20, 20 }

function newhaven.is_on_islet(player)
	local place = player:position()
	return place.z == ISLET.from.z and place.x >= ISLET.from.x and place.x <= ISLET.to.x
		and place.y >= ISLET.from.y and place.y <= ISLET.to.y
end

-- Whether it still has to choose what to be.
function newhaven.may_choose(player)
	return player:vocation() == 0 and player:town() == newhaven.TOWN and newhaven.is_on_islet(player)
end

function newhaven.limit_magic(player)
	player:limit_magic(MOST_MAGIC[player:vocation()])
end

-- There is no way back from any of these: its town is another one.
function newhaven.leave(player, town)
	player:set_town(town)
	player:limit_magic()
	if player:quest(newhaven.QUEST) == 1 then
		player:set_quest(newhaven.QUEST, 2)
	end
	player:teleport(world.town(town).temple)
	world.effect(player:position(), "teleport")
	if town == towns.TARGUNA then
		player:show_lesson(MAIN_CONTINENT)
	end
end

return newhaven
