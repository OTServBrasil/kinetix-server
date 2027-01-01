-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- The API of this server. Scripts see what `environment` holds and nothing
-- else; the bridge builds the old names on top of the same functions.
local native, check = ...

local PLAYER, ITEM = 0, 1
local PHYSICAL = 0 -- kind of damage
local PROTECTED = 1 -- flag of the tiles where nobody fights

-- A script that catches every error would also go on after it was stopped for
-- never ending. Once the server gives up on it, nothing may hold that back.
local try = pcall
do
	local function unless_lost(ok, ...)
		if not ok and native.is_lost() then
			error((...), 0)
		end
		return ok, ...
	end
	local wide_try, resume = xpcall, coroutine.resume
	function pcall(...)
		return unless_lost(try(...))
	end
	function xpcall(...)
		return unless_lost(wide_try(...))
	end
	function coroutine.resume(...)
		return unless_lost(resume(...))
	end
	-- It could take the watch away.
	jit, package.loaded.jit = nil, nil
end

local kinetix = { native = native, check = check, events = {}, hooks = {}, after_loading = {} }

local handlers = {} -- by number: { run, code, file }
local timers = {} -- by number: { run, count, ... }
local listeners = { login = {}, logout = {}, startup = {}, shutdown = {} }
local current -- file being run
local report = { files = 0, broken = {} }
local chunks = {} -- compiled files with something the engine may call, until loading ends

-- What files leave behind piles up faster than Lua would clean it, and the
-- system does not get back all that room later. So it is cleaned every so many
-- files. More often takes longer to load.
local FILES_TO_CLEAN = 250

----------------------------------------------------------------------- checks

local function fail(text, ...)
	error(text:format(...), 3)
end

local function whole(value, name, first, last)
	if type(value) ~= "number" or value % 1 ~= 0 or value < first or value > last then
		error(("%s must be a whole number from %d to %d"):format(name, first, last), 3)
	end
	return value
end

local function place(value, name)
	if type(value) ~= "table" or not (value.x and value.y and value.z) then
		error((name or "position") .. " must be a position", 3)
	end
	return value.x, value.y, value.z
end

local function options(given, known, name)
	if type(given) ~= "table" then
		error(name .. " needs a table of options", 3)
	end
	for option in pairs(given) do
		if not known[option] then
			error(("%s has no option '%s'"):format(name, tostring(option)), 3)
		end
	end
	if type(given.run) ~= "function" then
		error(name .. " needs a function in 'run'", 3)
	end
end

local function each(value)
	if type(value) == "table" and value.x == nil then
		return ipairs(value)
	end
	return ipairs({ value })
end

-------------------------------------------------------------------- handlers

-- Keeps a function for the engine to call. `code` is the one the script
-- wrote, when `run` only prepares its arguments. With `shared`, the function is
-- of a library that calls what the file wrote.
function kinetix.keep(run, code, shared)
	local number = #handlers + 1
	handlers[number] = { run = run, code = code or run, file = current, shared = shared }
	return number
end

function kinetix.run(number, ...)
	return handlers[number].run(...)
end

function kinetix.file()
	return current
end

function kinetix.listen(event, run, code)
	local list = listeners[event]
	list[#list + 1] = kinetix.keep(run, code)
end

function kinetix.can_run(number)
	return not handlers[number].waiting
end

-- One bad script must not keep the others from hearing the event.
local function each_of(list, event, ...)
	local answer = true
	for _, number in ipairs(list) do
		if not handlers[number].waiting then
			native.next_script()
			local ok, result = try(handlers[number].run, ...)
			if not ok then
				native.next_script()
				native.log("error", ("script error in %s: %s"):format(event, tostring(result)))
			elseif result == false then
				answer = false
			end
		end
	end
	return answer
end

local function all(event, ...)
	return each_of(listeners[event], event, ...)
end

for event in pairs(listeners) do
	kinetix.events[event] = kinetix.keep(function(...)
		return all(event, ...)
	end)
end

kinetix.events.timer = kinetix.keep(function(number)
	local timer = timers[number]
	timers[number] = nil
	if timer then
		timer.run(unpack(timer, 1, timer.count))
	end
	return true
end)

-- Quests live in the scripts of Canary; the bridge replaces these.
function kinetix.hooks.quest(_, name)
	error(("the quest '%s' is not loaded"):format(tostring(name)), 3)
end
kinetix.hooks.set_quest = kinetix.hooks.quest

-- What scripts of this server hear first, from `on.death` and `on.advance`.
local before = {}

-- What happens to creatures. Each has one answer, given by the bridge.
for _, event in ipairs({ "say", "cast", "think", "born", "hurt", "dying", "death", "advance", "region", "echo", "explored", "gained", "daily_reward", "served", "period", "heard", "party", "parted", "buying", "sold", "packet", "named", "pit", "room_choice", "attacked", "struck", "stepped", "sunk" }) do
	kinetix.events[event] = kinetix.keep(function(...)
		if before[event] then
			before[event](...)
		end
		local run = kinetix.hooks[event]
		if run then
			return run(...)
		end
	end)
end

-- Runs a function after some milliseconds. The number returned cancels it.
function kinetix.after(delay, run, ...)
	if type(run) ~= "function" then
		fail("a function is expected to run later")
	end
	local number = native.start_timer(delay)
	timers[number] = { run = run, count = select("#", ...), ... }
	return number
end

function kinetix.cancel(number)
	local known = timers[number] ~= nil
	timers[number] = nil
	return known
end

-- Runs a function again and again. An error does not stop the next times.
function kinetix.every(delay, run, code)
	local number = kinetix.keep(run, code)
	local function again()
		kinetix.after(delay, again)
		if kinetix.can_run(number) and run() == false then
			-- Told to stop.
			handlers[number].waiting = true
		end
	end
	kinetix.listen("startup", function()
		kinetix.after(delay, again)
	end, function() end)
end

-- Runs a function every day at an hour. A function in its place tells the
-- hour, the minute and the second once the server started.
function kinetix.daily(hour, minute, second, run, code)
	local number = kinetix.keep(run, code)
	local function schedule()
		if type(hour) == "function" then
			hour, minute, second = hour()
		end
		local now = os.time()
		local at = os.date("*t", now)
		at.hour, at.min, at.sec, at.isdst = hour, minute, second, nil
		local when = os.time(at)
		if when <= now then
			at.day = at.day + 1
			when = os.time(at)
		end
		kinetix.after((when - now) * 1000, function()
			schedule()
			if kinetix.can_run(number) then
				run(os.time())
			end
		end)
	end
	kinetix.listen("startup", schedule, function() end)
end

------------------------------------------------------------------- positions

local Position = {}
Position.__index = Position

function Position.__eq(one, other)
	return one.x == other.x and one.y == other.y and one.z == other.z
end

function Position.__tostring(self)
	return ("(%d, %d, %d)"):format(self.x, self.y, self.z)
end

local function position(x, y, z)
	return x and setmetatable({ x = x, y = y, z = z }, Position)
end

function Position:offset(x, y, z)
	return position(self.x + x, self.y + y, self.z + (z or 0))
end

-- By direction: north, east, south, west, south-west, south-east, north-west
-- and north-east.
local steps = {
	[0] = { 0, -1 }, { 1, 0 }, { 0, 1 }, { -1, 0 }, { -1, 1 }, { 1, 1 }, { -1, -1 }, { 1, -1 },
}

-- The next position in a direction.
function Position:ahead(direction)
	local step = steps[direction] or error("there is no such direction", 2)
	return self:offset(step[1], step[2])
end

-- Tiles between two positions of a floor; nothing across floors.
function Position:distance(other)
	if self.z == other.z then
		return math.max(math.abs(self.x - other.x), math.abs(self.y - other.y))
	end
end

---------------------------------------------------------------------- objects

local function class(number, members)
	native.set_finder(number, function(_, name)
		local member = members[name]
		if member == nil then
			error(("there is no '%s' here"):format(tostring(name)), 2)
		end
		return member
	end)
	return members
end

local function facts(members, ask, names)
	for name in names:gmatch("%S+") do
		members[name] = function(self)
			return ask(self, name)
		end
	end
end

local Player = class(PLAYER, {})
facts(Player, native.creature, [[
	name health max_health mana max_mana level experience vocation soul magic_level
	capacity free_capacity free_places rank character premium_until is_premium last_login rewards
	direction speed
]])

function Player:exists()
	return native.creature(self, "name") ~= nil
end

function Player:is_player()
	return native.creature(self, "character") ~= nil
end

function Player:is_item()
	return false
end

function Player:position()
	return position(native.creature_position(self))
end

-- Whether it is in a copy of a hunt or of the room of a boss.
function Player:in_instance()
	return native.in_instance(self)
end

-- Where it is on the map that everyone sees, also from inside of a copy.
function Player:true_position()
	return position(native.true_position(self))
end

-- Goes in the copy of the hunt whose edge it is close to, or tells why not.
function Player:enter_instance()
	return native.enter_instance(self)
end

function Player:leave_instance()
	return native.leave_instance(self)
end

-- Shows the window where a player chooses how it looks.
function Player:open_wardrobe()
	native.open_wardrobe(self)
end

function Player:set_vocation(vocation)
	native.set_vocation(self, whole(vocation, "vocation", 0, 10))
end

-- The same for someone still learning: what was trained counts again as the
-- new vocation learns, with other levels for the same effort.
function Player:retrain(vocation)
	native.retrain(self, whole(vocation, "vocation", 0, 10))
end

-- Kinds: event, failure, look, status, login, loot, trade, report...
function Player:message(text, kind)
	local ok, reason = native.tell(self, kind or "event", text)
	return ok or fail("%s", reason)
end

-- Tells why something is not possible.
function Player:refuse(text)
	return native.tell(self, "failure", text)
end

-- Puts a mark on the map of its client. `icon` is the number of the drawing.
function Player:mark_map(at, icon, text)
	native.mark_map(self, at.x, at.y, at.z, icon, text or "")
end

-- Words over its head, or over another place, that are no chat. With `only`,
-- nobody but that player sees them.
function Player:say(text, at, only)
	return native.say(self, text, "scene", at, only)
end

function Player:teleport(to)
	return native.teleport(self, place(to))
end

-- Whether zones and houses let it be there; if not, also the reason.
function Player:may_go(to)
	return native.may_go(self, place(to))
end

-- Climbs with a rope from a tile, or pulls up who or what is below a hole.
-- False if there is nothing to do with a rope there.
function Player:use_rope(at)
	return native.use_rope(self, place(at))
end

-- The same from the tile where it stands; if not, also the reason.
function Player:climb_rope()
	return native.climb_rope(self)
end

-- Opens a pile or searches the sand. False if a shovel does nothing to it.
function Player:dig(item)
	return native.dig(self, item)
end

-- Whether it may change what stands on a tile; guests of a house may not.
function Player:may_change(at)
	return native.may_change(self, place(at))
end

function Player:turn(direction)
	return native.turn(self, direction)
end

-- Gives items: a type and an amount, or a list of them. All or nothing;
-- returns the items, or nothing and the reason.
function Player:give(what, count)
	if type(what) ~= "table" then
		what = { { what, count or 1 } }
	end
	return native.give(self, what)
end

-- Gives items of a type. What the player cannot carry lies at its feet. Vials
-- and the like are filled with the `fluid` of that number.
function Player:hand(kind, count, fluid)
	if fluid then
		local handed = true
		for _ = 1, count or 1 do
			local given = native.give(self, { { kind, 1 } })
			if given then
				handed = given[1]:become(kind, fluid) and handed
			else
				local item = native.create(kind, fluid)
				handed = item ~= nil and native.lay_down(item, place(self:position())) and handed
			end
		end
		return handed
	end
	local given = native.give(self, { { kind, count or 1 } })
	if given then
		return true
	end
	local item = native.create(kind, count or 1)
	return item ~= nil and (native.lay_down(item, place(self:position())))
end

-- Takes items of a type: all or nothing. `filled` is the number of the fluid it
-- must have, 0 for an empty one.
function Player:take(kind, count, filled)
	return native.take(self, kind, count or 1, filled)
end

function Player:carries(kind, filled)
	return native.carried(self, kind, filled)
end

function Player:worn(slot)
	return native.worn(self, slot)
end

-- One more time of what an achievement asks for. The bridge knows them.
function Player:count_toward(achievement, goal)
	local run = kinetix.hooks.counted
	return run ~= nil and run(self, achievement, goal)
end

-- One of the different things an achievement asks for.
function Player:collect_toward(achievement, part, goal)
	local run = kinetix.hooks.collected
	return run ~= nil and run(self, achievement, part, goal)
end

-- How far a quest is, by its name in the list of Canary, such as
-- "U8_0.TheIceIslands.Questline"; zero if it did not begin. The scripts of
-- Canary and the quest log read and change the same.
function Player:quest(name)
	return kinetix.hooks.quest(self, name)
end

function Player:set_quest(name, value)
	return kinetix.hooks.set_quest(self, name, whole(value, "value", 0, 2 ^ 31 - 1))
end

-- Whether it has any value in a quest, even zero, which `quest` cannot tell.
function Player:has_begun(name)
	return kinetix.hooks.has_begun(self, name)
end

-- Gives { name = value } for free: nothing goes back, and no achievement comes.
function Player:grant_quests(values)
	for name, value in pairs(values) do
		whole(value, tostring(name), 0, 2 ^ 31 - 1)
	end
	kinetix.hooks.grant_quests(self, values)
end

-- As if it never began. The doors of a quest open to whoever has any value.
function Player:forget_quest(name)
	return kinetix.hooks.set_quest(self, name, -1)
end

function Player:gain_experience(amount)
	return native.add_experience(self, whole(amount, "amount", 0, 2 ^ 53))
end

-- Takes health away, whatever protects the player.
function Player:hurt(amount)
	native.hurt(self, PHYSICAL, whole(amount, "amount", 0, 2 ^ 31))
end

-- Number of the outfit it shows now, which a disguise changes.
function Player:look()
	local outfit = native.outfit(self)
	return outfit and outfit.lookType
end

-- Type of the item it looks like now, 0 for who looks like a creature.
function Player:look_item()
	local outfit = native.outfit(self)
	return outfit and outfit.lookTypeEx or 0
end

-- Whether it may ride a mount, by its name: it owns the mount and has premium
-- if that asks for it. Nobody rides one that the server took off its list.
function Player:has_mount(name)
	for _, mount in ipairs(native.looks("mounts")) do
		if mount.name == name then
			return native.has_mount(self, mount.number)
		end
	end
	return false
end

-- Makes it look like a monster for some seconds.
function Player:disguise(monster, seconds)
	return kinetix.hooks.disguise(self, monster, whole(seconds, "seconds", 1, 86400))
end

-- Keeps the player from speaking for some seconds; zero ends it. False for
-- those of the staff, who cannot be silenced.
function Player:silence(seconds)
	return native.silence(self, "everywhere", whole(seconds, "seconds", 0, 2 ^ 31))
end

-- Seconds left until it may speak again.
function Player:silent_for()
	return native.silent_for(self, "everywhere")
end

-- { which one of what the engine tells }
local FUNDS = { task = 1, bounty = 2, elite = 3, soulseals = 4 }

local function fund_of(name)
	return FUNDS[name] or fail("there are no '%s' points: there are task, bounty, elite and soulseals", tostring(name))
end

-- What the player has of the task board: its "task", "bounty" or "elite"
-- points, or its "soulseals".
function Player:points(name)
	return (select(fund_of(name), native.task_funds(self))) or 0
end

function Player:give_points(name, amount)
	fund_of(name)
	amount = whole(amount, "amount", 1, 2 ^ 32 - 1)
	if name == "task" then
		native.give_task_points(self, amount, false)
	else
		native.change_task_fund(self, name, amount)
	end
end

-- Takes all of them or none, and tells which.
function Player:take_points(name, amount)
	fund_of(name)
	amount = whole(amount, "amount", 1, 2 ^ 32 - 1)
	if name == "task" then
		return native.take_task_points(self, amount, false)
	end
	return native.change_task_fund(self, name, -amount)
end

-- Gives more weekly tasks, or takes them.
function Player:expand_tasks(expanded)
	native.expand_tasks(self, expanded ~= false)
end

-- Puts what the open deliveries ask for in the stash, and tells how many
-- items it was.
function Player:stock_deliveries()
	return native.stock_deliveries(self)
end

-- What scripts keep about the player. It is saved together with the items.
function Player:data(name)
	return native.data(self, name)
end

function Player:set_data(name, value)
	local done = native.set_data(self, name, value)
	kinetix.tell_kept(self, name)
	return done
end

local Item = class(ITEM, {})
facts(Item, native.item, "type count action_id unique_id weight size capacity free_places")

function Item:exists()
	return native.item(self, "type") ~= nil
end

function Item:is_player()
	return false
end

function Item:is_item()
	return true
end

function Item:name()
	local kind = self:type()
	return kind and native.type(kind, "name")
end

function Item:position()
	return position(native.item_position(self))
end

function Item:carrier()
	return native.item_carrier(self)
end

function Item:contents()
	return native.item_contents(self)
end

-- Turns into another type, keeping everything else about it.
function Item:become(kind, count)
	local ok, reason = native.become(self, kind, count)
	return ok, reason
end

-- Puts it on a tile, wherever it is now.
function Item:move_to(position)
	return native.lay_down(self, place(position))
end

function Item:remove(count)
	return native.remove(self, count)
end

function Item:attribute(name)
	return native.attribute(self, name)
end

function Item:set_attribute(name, value)
	return native.set_attribute(self, name, value)
end

local Tile = {}
Tile.__index = Tile

-- The first item of a type, from the top down.
function Tile:item(kind)
	local x, y, z = place(self.position)
	local types = native.tile_types(x, y, z)
	for index = #types, 1, -1 do
		if types[index] == kind then
			return native.tile_item(x, y, z, index)
		end
	end
end

-- Types of its items, from the ground up.
function Tile:types()
	return native.tile_types(place(self.position))
end

function Tile:is_house()
	local x, y, z = place(self.position)
	return native.tile_is(x, y, z, "house")
end

function Tile:items()
	return native.tile_items(place(self.position))
end

function Tile:creatures()
	return native.tile_creatures(place(self.position))
end

-- What lies on top, creatures aside, or nothing but the ground.
function Tile:top_item()
	local x, y, z = place(self.position)
	local index = native.tile_top(x, y, z, true)
	return index and native.tile_item(x, y, z, index)
end

-- "ground", "blocked", "walled" (by what does not move), "avoided" or "opaque".
function Tile:is(what)
	local x, y, z = place(self.position)
	return native.tile_is(x, y, z, what)
end

function Tile:is_protected()
	return bit.band(native.tile_flags(place(self.position)), PROTECTED) ~= 0
end

-- Whether it leads to another floor, as stairs do.
function Tile:changes_floor()
	for _, kind in ipairs(self:types()) do
		if native.type(kind, "floor_change") then
			return true
		end
	end
	return false
end

-- Whether someone could stand there.
function Tile:is_free()
	local x, y, z = place(self.position)
	return native.tile_is(x, y, z, "ground") and not native.tile_is(x, y, z, "blocked")
end

--------------------------------------------------------------------- world

local world = {}

function world.position(x, y, z)
	return position(whole(x, "x", 0, 65535), whole(y, "y", 0, 65535), whole(z, "z", 0, 15))
end

function world.tile(at)
	if native.tile_exists(place(at)) then
		return setmetatable({ position = position(place(at)) }, Tile)
	end
end

-- Whether an item type can be eaten.
function world.is_food(kind)
	return native.is_food(whole(kind, "kind", 1, 65535))
end

-- Whether it is night in the game, from six to six.
function world.is_night()
	local minutes = native.time_of_day()
	return minutes < 6 * 60 or minutes >= 18 * 60
end

-- Creates an item on a tile.
function world.create(kind, count, at)
	local x, y, z = place(at)
	local item = native.create(kind, count or 1)
	if not item then
		return nil, "there is no such type"
	end
	local ok, reason = native.lay_down(item, x, y, z)
	if ok then
		-- It may have joined a pile that was there.
		return native.item_renewed(item) or world.tile(at):item(kind)
	end
	return nil, reason
end

-- Brings a monster to a tile, or beside it if there is no room.
function world.monster(name, at)
	local x, y, z = place(at)
	return native.create_monster(name, x, y, z, nil, true)
end

-- Hour and minute of the day in the game.
function world.clock()
	local minutes = native.time_of_day()
	return math.floor(minutes / 60), minutes % 60
end

-- An effect goes by its number, or by the name spells give it.
function world.effect(at, effect, only)
	local x, y, z = place(at)
	if type(effect) == "string" then
		effect = kinetix.effects[effect] or error(("there is no effect '%s'"):format(effect), 2)
	end
	native.effect(x, y, z, effect, only)
end

function world.sound(at, sound, only)
	local x, y, z = place(at)
	native.sound(x, y, z, sound, only)
end

world.players = native.players
-- The types of training dummies, with how much each teaches: 100 is the
-- common one.
world.dummies = native.dummies
world.name = native.world_name

-- Names of the creature and of the boss of the day.
function world.boosted()
	local names = native.boosted_names()
	return names[1], names[2]
end
world.player_named = native.player_named

function world.data(name)
	return native.data(nil, name)
end

function world.set_data(name, value)
	return native.set_data(nil, name, value)
end

-- What of the world starts with a name, as { name, value } in no order.
function world.data_like(start)
	local list = {}
	for _, name in ipairs(native.data_names(nil, start)) do
		list[#list + 1] = { name = name, value = native.data(nil, name) }
	end
	return list
end

---------------------------------------------------------------------- events

local environment -- what scripts see, below
local on = {}
local marks = { "position", "unique_id", "action_id", "type" }

local function answer(event, given, number, name)
	local asked = false
	for _, mark in ipairs(marks) do
		if given[mark] ~= nil then
			for _, key in each(given[mark]) do
				asked = true
				if not native.answer(event, mark, key, number, given.far or false) then
					error(("%s: another script answers for %s %s"):format(name, mark, tostring(key)), 3)
				end
			end
		end
	end
	if not asked then
		error(name .. " needs a position, unique_id, action_id or type", 3)
	end
end

local on_use = { position = 1, unique_id = 1, action_id = 1, type = 1, far = 1, run = 1 }

-- `run` receives what is used, by whom and on what. Returning false leaves the
-- item to its common use, such as opening.
function on.use(given)
	options(given, on_use, "on.use")
	local run = given.run
	local number = kinetix.keep(function(player, item, _, _, _, target, x, y, z)
		return run({
			player = player,
			item = item,
			target = target,
			at = target and position(x, y, z) or nil,
		}) ~= false
	end, run)
	answer("use", given, number, "on.use")
end

local on_step = { position = 1, unique_id = 1, action_id = 1, type = 1, run = 1 }

local function step(event)
	return function(given)
		options(given, on_step, "on." .. event)
		local run = given.run
		local number = kinetix.keep(function(creature, item, x, y, z, from_x, from_y, from_z)
			run({
				creature = creature,
				item = item,
				position = position(x, y, z),
				from = position(from_x, from_y, from_z),
			})
			return true
		end, run)
		answer(event, given, number, "on." .. event)
	end
end

on.step_in = step("step_in")
on.step_out = step("step_out")

-- A player lays something on an item of a type: `event.player`, `event.moved`,
-- on `event.item`.
function on.laid(given)
	options(given, on_step, "on.laid")
	local run = given.run
	answer("laid", given, kinetix.keep(function(player, moved, item, x, y, z)
		run({ player = player, moved = moved, item = item, position = position(x, y, z) })
		return true
	end, run), "on.laid")
end

-- A player takes an item of a type from a tile: `event.player`, `event.moved`,
-- from `event.position`.
function on.lifted(given)
	options(given, on_step, "on.lifted")
	local run = given.run
	answer("lifted", given, kinetix.keep(function(player, moved, _, x, y, z)
		run({ player = player, moved = moved, position = position(x, y, z) })
		return true
	end, run), "on.lifted")
end

local sinks = {}

-- A player throws something where it is lost, as into water: `event.player`, the
-- `event.type` of what it was, `event.count` and `event.position`.
function on.sunk(run)
	if type(run) ~= "function" then
		fail("on.sunk needs a function")
	end
	sinks[#sinks + 1] = kinetix.keep(run)
end

function before.sunk(player, kind, count, x, y, z)
	if #sinks > 0 then
		each_of(sinks, "sunk", { player = player, type = kind, count = count, position = position(x, y, z) })
	end
end

-- A player puts on an item of a type, or takes it off: `event.player`,
-- `event.item` and the number of the slot.
for name, event in pairs({ worn = "worn", taken_off = "taken_off" }) do
	on[name] = function(given)
		options(given, { type = 1, run = 1 }, "on." .. name)
		local run = given.run
		answer(event, given, kinetix.keep(function(player, item, slot)
			run({ player = player, item = item, slot = slot })
			return true
		end, run), "on." .. name)
	end
end

local advances, deaths = {}, {}
local skill_names = { [0] = "fist", "club", "sword", "axe", "distance", "shielding", "fishing", [13] = "magic" }

-- Runs as a player gets better: { player, skill, from, to }. The skill is
-- "level", "magic", "sword" and the like.
function on.advance(run)
	if type(run) ~= "function" then
		fail("on.advance needs a function")
	end
	advances[#advances + 1] = kinetix.keep(run)
end

function before.advance(player, skill, from, to)
	if #advances > 0 and to > from then
		each_of(advances, "advance", { player = player, skill = skill and skill_names[skill] or "level", from = from, to = to })
	end
end

local rewards = {}

-- Runs once a player has taken its daily reward: which of the seven it was,
-- from one, and how many days in a row it has taken one, as in
-- `run(player, day, streak)`.
function on.daily_reward(run)
	if type(run) ~= "function" then
		fail("on.daily_reward needs a function")
	end
	rewards[#rewards + 1] = kinetix.keep(run)
end

function before.daily_reward(player, day, streak)
	each_of(rewards, "daily_reward", player, day, streak)
end

local services = { deposit = {}, withdraw = {}, stow = {}, unstow = {} }

-- Runs once the bank or the stash has served a player, as in `run(player)`.
-- `service` is "deposit" or "withdraw" for the bank, and "stow" or "unstow"
-- for the stash.
function on.served(service, run)
	if not services[service] then
		fail("on.served needs 'deposit', 'withdraw', 'stow' or 'unstow'")
	elseif type(run) ~= "function" then
		fail("on.served needs a function")
	end
	table.insert(services[service], kinetix.keep(run))
end

function before.served(player, service)
	each_of(services[service], "served", player)
end

-- Runs as monsters with a name, or with one of several, die: { creature,
-- corpse, killer, worst, position }. The killer gave the last blow, and `worst`
-- hurt it the most; either may be a summon, or nobody.
function on.death(given)
	options(given, { monster = 1, run = 1 }, "on.death")
	if given.monster == nil then
		fail("on.death needs the name of a 'monster'")
	end
	local number = kinetix.keep(given.run)
	for _, name in each(given.monster) do
		local key = tostring(name):lower()
		deaths[key] = deaths[key] or {}
		table.insert(deaths[key], number)
	end
end

function before.death(creature, corpse, killer, worst)
	local key = next(deaths) and native.monster_key(creature)
	local list = key and deaths[key]
	if list then
		each_of(list, "death", {
			creature = creature, corpse = corpse, killer = killer, worst = worst,
			position = position(native.creature_position(creature)),
		})
	end
end

local births = {}

-- Runs as monsters with a name, or with one of several, come to the world:
-- `run(monster)`. What they do from then on is told with `monster:when`.
function on.born(given)
	options(given, { monster = 1, run = 1 }, "on.born")
	if given.monster == nil then
		fail("on.born needs the name of a 'monster'")
	end
	local number = kinetix.keep(given.run)
	for _, name in each(given.monster) do
		local key = tostring(name):lower()
		births[key] = births[key] or {}
		table.insert(births[key], number)
	end
end

function before.born(creature)
	local key = next(births) and native.monster_key(creature)
	local list = key and births[key]
	if list then
		each_of(list, "born", creature)
	end
end

-- What products of the store with a `script` do, by its name: `refuses(player)`
-- answers why the player cannot have it, or nothing, and `run(player, count)`
-- gives it once it is paid. If that answers with a text, or fails, the coins go
-- back; so it must look at everything that could go wrong before it gives
-- anything.
local products = {}

function on.purchase(given)
	options(given, { name = 1, refuses = 1, run = 1 }, "on.purchase")
	local name, refuses = given.name, given.refuses
	if type(name) ~= "string" or (refuses ~= nil and type(refuses) ~= "function") then
		fail("on.purchase needs a 'name', and a function if there is 'refuses'")
	elseif products[name] then
		fail("on.purchase: another script sells '%s'", name)
	end
	products[name] = given
end

local function reason(answer)
	return type(answer) == "string" and answer or nil
end

kinetix.events.sells = kinetix.keep(function(name)
	return products[name] ~= nil
end)

kinetix.events.wanted = kinetix.keep(function(player, name)
	local refuses = products[name].refuses
	return refuses and reason(refuses(player))
end)

kinetix.events.purchase = kinetix.keep(function(player, name, count)
	return reason(products[name].run(player, count))
end)

local trips = {}

-- Runs once an NPC has taken a player somewhere: `run(player, npc, to)`, with
-- the name of the NPC.
function on.trip(run)
	if type(run) ~= "function" then
		fail("on.trip needs a function")
	end
	trips[#trips + 1] = kinetix.keep(run)
end

kinetix.packets = {} -- by their number

-- For who changed the client: answers a packet that the official one does not
-- send, by its first byte. `run(player, message)` reads it as the scripts of
-- Canary do: message:getByte(), getU16(), getU32() and getString().
function on.packet(opcode, run)
	if type(opcode) ~= "number" or opcode < 0 or opcode > 255 or type(run) ~= "function" then
		fail("on.packet needs a number up to 255 and a function")
	elseif kinetix.packets[opcode] then
		fail("on.packet: another script answers the packet %d", opcode)
	end
	kinetix.packets[opcode] = kinetix.keep(run)
end

local returns = {}
local COMES_BACK = 0x0F -- the packet of the button

-- Runs as a player who is not dead closes the window that tells it is, which
-- some quests show: `run(player)`.
function on.come_back(run)
	if type(run) ~= "function" then
		fail("on.come_back needs a function")
	end
	returns[#returns + 1] = kinetix.keep(run)
end

local choices = {}
local CHOOSES = 0x6E -- the packet of the window with the vocations
-- By how the client numbers them: knight, paladin, sorcerer, druid and monk.
local CHOSEN = { 4, 3, 1, 2, 9 }

-- Runs as a player confirms a vocation in the window that lesson 2 opens:
-- `run(player, vocation)`. The client may send it at any time: the script has
-- to check who may choose.
function on.choose_vocation(run)
	if type(run) ~= "function" then
		fail("on.choose_vocation needs a function")
	end
	choices[#choices + 1] = kinetix.keep(run)
end

function before.packet(player, opcode, rest)
	if opcode == COMES_BACK then
		each_of(returns, "come_back", player)
	elseif opcode == CHOOSES then
		local vocation = CHOSEN[rest:byte()]
		if vocation then
			each_of(choices, "choose_vocation", player, vocation)
		end
	end
end

function kinetix.tell_trip(player, npc, to)
	if kinetix.hooks.travelled then
		kinetix.hooks.travelled(player, npc)
	end
	each_of(trips, "trip", native.as_class(player, PLAYER), npc, position(to.x, to.y, to.z))
end

local kept = {}

-- Runs as something kept about a player who is here changes, whoever changed
-- it: `run(player, value)`.
function on.kept(name, run)
	if type(name) ~= "string" or type(run) ~= "function" then
		fail("on.kept needs a name and a function")
	end
	kept[name] = kept[name] or {}
	table.insert(kept[name], kinetix.keep(run))
end

function kinetix.tell_kept(owner, name)
	if owner and kept[name] and native.creature(owner, "character") then
		each_of(kept[name], "kept", native.as_class(owner, PLAYER), native.data(owner, name))
	end
end

-- Only known once the monsters are there.
function kinetix.check_monsters()
	for event, names in pairs({ death = deaths, born = births }) do
		for name in pairs(names) do
			if not native.monster_kind(name, "name") then
				native.log("warn", ("on.%s: there is no monster '%s'"):format(event, name))
			end
		end
	end
	-- Only the kinds that are asked for tell of it.
	for name in pairs(births) do
		native.heed_kind(name, "born")
	end
end

for _, event in ipairs({ "login", "logout", "startup", "shutdown" }) do
	on[event] = function(run)
		if type(run) ~= "function" then
			fail("on.%s needs a function", event)
		end
		kinetix.listen(event, run)
	end
end

function on.every(seconds, run)
	kinetix.every(whole(seconds, "seconds", 1, 86400) * 1000, run)
end

-- `on.daily(6, 30, run)`, or the name of the setting that has the hour:
-- `on.daily("globalServerSaveTime", run)`.
function on.daily(hour, minute, run)
	if type(hour) == "string" then
		local name = hour
		run = minute
		if type(run) ~= "function" then
			fail("on.daily needs a function")
		end
		return kinetix.daily(function()
			local text = tostring(environment.setting(name))
			local h, m, s = text:match("^(%d+):(%d+):?(%d*)$")
			h, m, s = tonumber(h), tonumber(m), tonumber(s) or 0
			if not h or h > 23 or m > 59 or s > 59 then
				error(("the setting '%s' is no hour: %s"):format(name, text), 0)
			end
			return h, m, s
		end, nil, nil, run)
	end
	kinetix.daily(whole(hour, "hour", 0, 23), whole(minute, "minute", 0, 59), 0, run)
end

--------------------------------------------------------------------- loading

-- What scripts of this server may use. They have no way to files or to the
-- system: a script is only about the game.
environment = {
	on = on,
	world = world,
	after = kinetix.after,
	cancel = kinetix.cancel,
	log = {
		error = function(text) native.log("error", text) end,
		warn = function(text) native.log("warn", text) end,
		info = function(text) native.log("info", text) end,
	},
	kind = function(number, fact) return native.type(number, fact) end,
	time = os.time,
	date = os.date,
	assert = assert, error = error, ipairs = ipairs, next = next, pairs = pairs,
	pcall = pcall, select = select, tonumber = tonumber, tostring = tostring,
	type = type, unpack = unpack, math = math, string = string, table = table, bit = bit,
}
environment.__index = environment
kinetix.environment = environment

function kinetix.compile(path, name)
	local source, reason = native.read(path)
	if not source then
		return nil, reason
	end
	return loadstring(source, "@" .. name)
end

-- Runs a file and counts it. An error only leaves that file out.
function kinetix.run_file(chunk, reason, name, scope)
	report.files = report.files + 1
	local ok = chunk ~= nil
	if ok then
		if scope then
			setfenv(chunk, scope)
		end
		local before, kept = current, #handlers
		current = name
		native.next_script()
		ok, reason = try(chunk)
		current = before
		if #handlers > kept then
			chunks[name] = chunk
		end
	end
	if not ok then
		table.insert(report.broken, tostring(reason))
	end
	if report.files % FILES_TO_CLEAN == 0 then
		collectgarbage()
	end
	return ok
end

-- `lib` holds what scripts share; they ask for it with `include`.
function kinetix.load(folder)
	local shared = {}
	environment.include = function(name)
		if shared[name] == nil then
			local chunk, reason = kinetix.compile(folder .. "/lib/" .. name .. ".lua", "lib/" .. name .. ".lua")
			if not chunk then
				error(reason, 2)
			end
			setfenv(chunk, setmetatable({}, environment))
			shared[name] = chunk() or true
		end
		return shared[name]
	end
	-- What an owner chooses for a system: `system("achievements/rules")` reads
	-- `systems/achievements/rules.toml`.
	environment.system = function(name)
		if type(name) ~= "string" or name:find("..", 1, true) then
			error("system needs the name of a file, such as 'achievements/rules'", 2)
		end
		return native.read_settings(folder .. "/systems/" .. name .. ".toml", false)
	end
	for _, path in ipairs(native.files(folder .. "/scripts")) do
		local name = path:sub(#folder + 2)
		local chunk, reason = kinetix.compile(path, name)
		kinetix.run_file(chunk, reason, name, setmetatable({}, environment))
	end
end

-- For tests and tools.
function kinetix.run_source(name, source, for_canary)
	local chunk, reason = loadstring(source, "@" .. name)
	if not chunk then
		error(reason, 0)
	end
	if not for_canary then
		setfenv(chunk, setmetatable({}, environment))
	end
	chunk()
end

-- What names stand for things that do not exist yet; set by the bridge.
function kinetix.unknown()
	return nil
end

function kinetix.renamed() end

-- Ends loading: keeps scripts that need what does not exist from starting.
function kinetix.finish()
	local ready, waiting, needed = 0, {}, {}
	local handled = {}
	for _, handler in ipairs(handlers) do
		if handler.file and not handler.shared then
			handled[handler.file .. ":" .. check.lines(handler.code)] = true
		end
	end
	local memory, outside = {}, {}
	collectgarbage()
	for number, handler in ipairs(handlers) do
		if handler.file then
			local lacks = {}
			local chunk = chunks[handler.file]
			local function names_of(code)
				local names = check.names(code)
				if chunk then
					outside[handler.file] = outside[handler.file] or check.outside(chunk)
					kinetix.renamed(names, outside[handler.file])
				end
				return names
			end
			kinetix.unknown(names_of(handler.code), lacks)
			-- The functions of the file it may call, except other handlers.
			if chunk and (handler.shared or check.has_upvalues(handler.code)) then
				if not memory[handler.file] then
					local names = {}
					for lines, code in pairs(check.functions(chunk)) do
						if not handled[handler.file .. ":" .. lines] then
							kinetix.unknown(names_of(code), names)
						end
					end
					memory[handler.file] = names
				end
				for name in pairs(memory[handler.file]) do
					lacks[name] = true
				end
			end
			if next(lacks) then
				local list = {}
				for name in pairs(lacks) do
					needed[name] = (needed[name] or 0) + 1
					list[#list + 1] = name
				end
				table.sort(list)
				handler.waiting = true
				local reason = handler.file .. " needs " .. table.concat(list, ", ")
				waiting[#waiting + 1] = reason
				native.keep_waiting(number, reason)
			else
				ready = ready + 1
			end
		end
		handler.code = nil
	end
	chunks = {}
	for _, run in ipairs(kinetix.after_loading) do
		run()
	end
	local missing = {}
	for name, count in pairs(needed) do
		missing[#missing + 1] = { name, count }
	end
	table.sort(missing, function(one, other)
		if one[2] == other[2] then
			return one[1] < other[1]
		end
		return one[2] > other[2]
	end)
	return {
		files = report.files,
		broken = report.broken,
		ready = ready,
		waiting = waiting,
		missing = missing,
	}
end

kinetix.position = position
kinetix.members = { creature = Player, item = Item, tile = Tile, world = world }
return kinetix
