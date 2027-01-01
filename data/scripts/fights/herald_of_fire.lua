-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- The Herald of Fire, at the bottom of the Crimson Court of Targuna. Marks on
-- the ground tell where fire is about to break out. It burns until all three
-- slabs at the tips of the room are pressed; some time later it starts again.
-- Nothing hurts him while he stands in that fire.
-- The marks, the slabs, the words and the times are as seen in the official
-- game.
-- ASSUMED(15.40): up to five at once, as many as the stones before the lever,
-- where they arrive, 20 minutes to win and that the fire never goes out by
-- itself.
local targuna, places = include("targuna"), include("quests/places")
local at = world.position

local HOUR = 60 * 60
local FIRST, WARNS, AGAIN = 2, 4, 14 -- seconds
local MARK, FIRE, GREY, LIT = 53001, 2123, 53095, 53096

local CENTER = at(32496, 32656, 15)
local SLABS = { at(32496, 32649, 15), at(32503, 32656, 15), at(32496, 32663, 15) }

-- Where it burns, from the middle; the same above and below it.
local burns = {}
for down, row in pairs({ [0] = { -3, 0, 3 }, { }, { -4, 4 }, { -2, 2 }, { 0 }, { -5, -2, 2, 5 } }) do
	for _, across in ipairs(row) do
		burns[#burns + 1] = CENTER:offset(across, down)
		if down > 0 then
			burns[#burns + 1] = CENTER:offset(across, -down)
		end
	end
end

-- How often it was put out, how many slabs are pressed, and whether it burns.
local times_out, pressed, on_fire = 0, 0, false

local function slabs_turn(from, into)
	for _, slab in ipairs(SLABS) do
		places.change(from, into, slab)
	end
end

local function take_all(type)
	for _, square in ipairs(burns) do
		places.take(type, square)
	end
end

-- Fire under his feet guards him.
local function guard(boss, place)
	boss:set_immune(places.find(FIRE, place) ~= nil)
end

local function guard_boss(fight)
	if fight.boss and fight.boss:exists() then
		guard(fight.boss, fight.boss:position())
	end
end

local function break_out(room, fight)
	slabs_turn(GREY, LIT)
	for _, square in ipairs(burns) do
		places.put(MARK, square)
	end
	if fight.boss and fight.boss:exists() then
		fight.boss:say("BUUUUUURN!!! Let me show you what real power feels like!")
	end
	room:later(WARNS, function()
		take_all(MARK)
		for _, square in ipairs(burns) do
			places.put(FIRE, square)
		end
		pressed, on_fire = 0, true
		guard_boss(fight)
	end)
end

local function put_out(room, fight)
	on_fire, times_out = false, times_out + 1
	take_all(FIRE)
	guard_boss(fight)
	slabs_turn(GREY, LIT)
	for _, player in ipairs(room.region:players()) do
		player:message("You recover from the scorching heat.")
	end
	if fight.won then
		return
	end
	-- ASSUMED(15.40): that these come every time but the first.
	if times_out > 1 then
		for _, place in ipairs({ CENTER:offset(-4, 0), CENTER:offset(4, -2), CENTER:offset(4, 2) }) do
			room:bring("Cinderflame", place)
		end
		room:bring("Infernoid Minion", CENTER:offset(-5, 1))
	end
	room:later(AGAIN, function()
		if not fight.won then
			break_out(room, fight)
		end
	end)
end

local room = world.boss_room({
	boss = "Herald of Fire", at = at(32497, 32656, 15),
	lever = at(32435, 32653, 15),
	places = world.between(at(32435, 32654, 15), at(32435, 32658, 15)),
	arrives = at(32491, 32656, 15),
	area = { 32488, 32648, 32504, 32664, 15 }, exit = at(32426, 32651, 14),
	wait = HOUR,
	-- Nobody is taken out once it fell, since an update of March 2026.
	time_after = 0,
	began = function(room, fight)
		times_out, pressed, on_fire = 0, 0, false
		room:later(FIRST, function() break_out(room, fight) end)
	end,
	fell = function(_, players)
		for _, player in ipairs(players) do
			local step = player:quest(targuna.HEAT)
			if step == 1 or step == 2 then
				player:set_quest(targuna.HEAT, 3)
			end
		end
	end,
	ended = function()
		on_fire = false
		take_all(MARK)
		take_all(FIRE)
		slabs_turn(LIT, GREY)
	end,
})

on.startup(function() slabs_turn(LIT, GREY) end)

on.step_in({
	position = world.between(at(32488, 32648, 15), at(32504, 32664, 15)),
	run = function(step)
		local fight = room.fight
		if not fight then
			return
		elseif step.creature == fight.boss then
			guard(fight.boss, step.position)
			return
		elseif not on_fire or not step.creature:is_player() then
			return
		end
		local is_slab = false
		for _, slab in ipairs(SLABS) do
			is_slab = is_slab or slab == step.position
		end
		if not is_slab or not places.change(LIT, GREY, step.position) then
			return
		end
		step.creature:say("*click*", step.position)
		pressed = pressed + 1
		if pressed == #SLABS then
			put_out(room, fight)
		end
	end,
})
