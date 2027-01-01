-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- Targuna: the island where who leaves Newhaven arrives, with the three
-- missions of its quest and the ship to the mainland.
local targuna = {
	LIZARDS = "Targuna.Lizards", -- 1 on the way, 2 the commander fell, 3 told Lizzie, 4 thanked by Camilla
	TREASURE = "Targuna.Treasure", -- 1 helping Morla, 2 with her map, 3 marked by Sterling, 4 dug out
	PIRATES = "Targuna.Pirates",
	EGGS = "Targuna.Eggs",
	HEAT = "Targuna.Heat", -- 1 let through the portal, 2 told of the Herald, 3 he fell, 4 thanked
	-- What the island teaches: 1 to be done, 2 done.
	LESSONS = {
		reward = "Targuna.Reward",
		deposit = "Targuna.Deposit",
		stow = "Targuna.Stow",
		unstow = "Targuna.Unstow",
		withdraw = "Targuna.Withdraw",
	},
	WELCOMED = "Targuna.Welcomed", -- 1 once the client showed its welcome
	PASSAGE = "Targuna.Passage", -- 1 once the ship takes it for good
	PIRATES_WANTED = 20,
	EGGS_WANTED = 10,
	TREASURE_LEVEL = 10,
	HEAT_LEVEL = 12,
	MAP = 53158,
	TURNIPS = 53073,
	RAM = "Reliable Ram",
}

-- The first of the missions begins the quest.
function targuna.begin(player, mission)
	player:set_quest("Targuna.Begun", 1)
	player:set_quest(mission, 1)
end

-- "Welcome to the Main Continent", with the map of the world, once.
-- ASSUMED(15.40): that this is the illustrated message TibiaWiki tells of. It
-- is the only window of the official client that fits.
local MAIN_CONTINENT = 13

function targuna.welcome(player)
	if player:quest(targuna.WELCOMED) < 1 then
		player:set_quest(targuna.WELCOMED, 1)
		player:show_lesson(MAIN_CONTINENT)
	end
end

-- The ship from Targuna to Thais: a sail pass, or else gold, opens it for
-- good, both ways. Until then the way there has the price of any other trip.
local PRICE, SAIL_PASS = 5000, 53167

function targuna.sails(player)
	return player:own():quest(targuna.PASSAGE) >= 1
end

local function open(player)
	player:own():set_quest(targuna.PASSAGE, 1)
end

-- What a captain answers to who wants to go: `word` is the place, `to` where
-- it lands, `asks` and `no` what the captain says.
-- ASSUMED(15.40): the words for who did not pay yet.
function targuna.passage(given)
	return {
		given.word,
		when = targuna.sails,
		text = given.asks,
		yes = { travel = given.to },
		no = given.no,
	}, {
		given.word,
		text = given.asks .. " Pay 5,000 gold or hand me a {sail pass} once, and the trips between Targuna and Thais are free for you from then on. Agreed?",
		answers = {
			{
				"yes",
				when = function(player)
					return player:own():carries(SAIL_PASS) >= 1
				end,
				action = function(player)
					if player:own():take(SAIL_PASS, 1) then
						open(player)
					end
				end,
				travel = given.to,
			},
			{
				"yes",
				when = function(player)
					return player:getMoney() + player:getBankBalance() >= PRICE
				end,
				action = function(player)
					if player:removeMoneyBank(PRICE) then
						open(player)
					end
				end,
				travel = given.to,
			},
			{ "yes", text = "You have neither a sail pass nor enough gold. Some of the monsters in and around Targuna carry a pass.", reset = true },
			{ "no", text = given.no, reset = true },
		},
	}
end

-- An answer that sells one thing by talking, for gold carried or in the bank.
-- `may` is asked again, for the talk may have waited.
function targuna.sells(given)
	return {
		"yes",
		run = function(npc, player, _, _, told)
			local sold = (not given.may or given.may(player)) and player:own():buy(given.item, 1, given.price)
			told.npcHandler:resetNpc(npc, player)
			told.npcHandler:say(sold and given.text or given.refusal, npc, player)
			return true
		end,
	}
end

return targuna
