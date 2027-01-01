-- ASSUMED(15.40): how often each attack comes, its speed.
monster("Herald of Fire", {
	description = "Herald of Fire",
	health = 900, experience = 1350, speed = 80,
	outfit = { look = 1931 },
	race = "fire",
	prey = false,

	boss = { number = 2790, rank = "bane" },

	avoids = { "fire", "energy", "poison" },

	says = {
		"ASH AND EMBER PROTECT ME!!!",
		"I will burn you to a crisp!",
		"BUUUUUURN!!!!",
		"THERE IS NO ESCAPING!!!",
		"You're nothing to me!",
		"Let me show you what real power feels like!",
	},

	loot = { -- of 2026, as players counted
		{ "gold coin", count = { 25, 100 } },
		{ "platinum coin" },
		{ "small ruby", chance = 69 },
		{ "infernoid ember", chance = 63 },
		{ "health potion", chance = 56, count = { 5, 5 } },
		{ "mana potion", chance = 55, count = { 5, 5 } },
		{ 52964, chance = 27 }, -- charred mask
		{ 12600, chance = 9.7 }, -- coal
		{ "ratana", chance = 6.2 },
		{ "moonlight rod", chance = 5.3 },
		{ "pair of monk fists", chance = 5.3 },
		{ "wand of dragonbreath", chance = 4.9 },
		{ "battle axe", chance = 3.5 },
		{ "elvish bow", chance = 3.5 },
		{ "battle hammer", chance = 2.7 },
		{ "lesser proficiency catalyst", chance = 1.8 },
	},

	resists = { physical = -10, energy = -5, earth = 10, fire = 30, ice = -10, holy = -10, death = 5 },
	immune = { "invisibility" },

	attacks = {
		{ "melee", damage = { 0, 25 } },
		{ element = "fire", damage = { 5, 25 }, chance = 18, length = 5, effect = "fire area" },
	},

	armor = 5, defense = 5, mitigation = 0.32,
	defenses = {
		{ heals = { 5, 20 }, chance = 15, effect = "blue magic" },
	},
})
