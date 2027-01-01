-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- Targuna: the turtles to Aragonia and back, the temple of the lizards and the
-- Crimson Court behind the portal of Emiliana.
local passages, places, targuna = include("quests/passages"), include("quests/places"), include("targuna")
local at = world.position

-------------------------------------------------------------- the turtles

-- Both ways are free for everyone. They land one step away from the other
-- turtle, which would take them back.
passages.open({ position = at(31924, 31904, 7), to = at(33478, 32731, 7), effect = "water splash" })
passages.open({ position = at(33478, 32729, 7), to = at(31924, 31906, 7), effect = "water splash" })

--------------------------------------------------- the hidden lizard temple

-- Out of the room of the commander. ASSUMED(15.40): where it leads, beside the
-- stairs to the temple.
passages.open({ position = at(31941, 31928, 9), to = at(31936, 31865, 7) })

-- The statues cure poison.
on.use({
	type = { 53067, 53068, 53069, 53070 },
	run = function(use)
		local player = use.player
		if player:is_ill("poison") then
			player:cure("poison")
			world.effect(player:position(), "green magic")
		end
	end,
})

--------------------------------------------------------- the crimson court

-- The door to the portal. It never stays open: each walks through by itself.
local DOOR = at(31961, 31898, 5)

local function is_let_in(player)
	return player:quest(targuna.HEAT) >= 1
end

on.use({
	position = DOOR,
	run = function(use)
		local player = use.player
		if not is_let_in(player) then
			player:message("The door seems to be sealed against unwanted intruders.")
			return
		end
		player:teleport(DOOR:offset(player:position().x < DOOR.x and 1 or -1, 0))
	end,
})

passages.open({
	position = at(31962, 31897, 5),
	to = at(32414, 32689, 12),
	may = function(player)
		return is_let_in(player), "You should talk to Emiliana first."
	end,
})
passages.open({ position = at(32414, 32691, 12), to = at(31962, 31898, 5) })

-- To the lever and back.
passages.open({ position = at(32424, 32652, 14), to = at(32434, 32652, 15) })

local WAY_BACK, FORCEFIELD = at(32432, 32652, 15), 1949

-- Walls of fire across the halls, each on a strip of burnt ground. Once all
-- four slabs are pressed they are all out for a while. The slabs, the walls and
-- the words are as seen in the official game; the map has neither the fire nor
-- the slabs lit.
-- ASSUMED(15.40): for how long they are out, and that slabs pressed by someone
-- who gave up are lit again.
local FIRE, GREY, LIT = 2123, 53095, 53096
local OUT_FOR, GIVEN_UP = 2 * 60, 10 * 60

local SLABS = { at(32399, 32658, 14), at(32414, 32621, 14), at(32438, 32627, 14), at(32447, 32664, 14) }

-- From one corner to the other.
local WALLS = {
	{ at(32414, 32635, 14), at(32416, 32641, 14) },
	{ at(32426, 32664, 14), at(32428, 32672, 14) },
	{ at(32427, 32651, 14), at(32429, 32653, 14) },
	{ at(32431, 32640, 14), at(32433, 32642, 14) },
	{ at(32438, 32642, 14), at(32440, 32645, 14) },
	{ at(32440, 32652, 14), at(32442, 32656, 14) },
}

local burning = {} -- every square with fire, found as the server starts
local pressed, turn = 0, 0

-- Lights everything again in that many seconds, unless something else happens
-- to the walls before.
local function light_in(seconds)
	turn = turn + 1
	local this = turn
	after(seconds * 1000, function()
		if turn ~= this then
			return
		end
		pressed = 0
		for _, slab in ipairs(SLABS) do
			places.change(GREY, LIT, slab)
		end
		for _, square in ipairs(burning) do
			places.put(FIRE, square)
		end
	end)
end

on.startup(function()
	for _, slab in ipairs(SLABS) do
		places.change(GREY, LIT, slab)
	end
	for _, wall in ipairs(WALLS) do
		for _, square in ipairs(world.between(wall[1], wall[2])) do
			local tile = world.tile(square)
			if tile and not tile:is("walled") then
				burning[#burning + 1] = square
				places.put(FIRE, square)
			end
		end
	end
	-- The map sends whoever leaves right onto the forcefield that takes them in.
	local portal = places.find(FORCEFIELD, WAY_BACK)
	if portal then
		portal:lead_to(at(32426, 32652, 14))
	end
end)

on.step_in({
	position = SLABS,
	run = function(step)
		local player, slab = step.creature, step.position
		if not player:is_player() or not places.change(LIT, GREY, slab) then
			return
		end
		player:say("*click*", slab)
		pressed = pressed + 1
		if pressed < #SLABS then
			return light_in(GIVEN_UP)
		end
		for _, square in ipairs(burning) do
			places.take(FIRE, square)
		end
		player:say("The fire walls have been extinguished for now, use that advantage while it lasts.", slab)
		light_in(OUT_FOR)
	end,
})
