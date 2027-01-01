-- An Infernoid Soul that helps the Herald of Fire.
-- ASSUMED(15.40): all of it but how it looks.
monster("Infernoid Minion", {
	health = 95, experience = 0, speed = 92,
	outfit = { look = 242 },
	race = "fire",
	prey = false,

	avoids = { "energy", "poison" },

	resists = { energy = -10, fire = 30, ice = -15, death = 5 },

	attacks = {
		{ "melee", damage = { 0, 25 } },
		{ element = "fire", damage = { 5, 20 }, chance = 18, range = 5, effect = "fire attack", missile = "fire" },
	},

	armor = 2, defense = 5, mitigation = 0.12,
})
