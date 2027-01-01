-- One of the flames that help the Herald of Fire.
-- ASSUMED(15.40): all of it but how it looks.
monster("Cinderflame", {
	health = 50, experience = 0, speed = 80,
	outfit = { item = 2131 },
	race = "fire",
	prey = false,

	avoids = { "energy", "poison" },

	resists = { energy = -10, fire = 30, ice = -15, death = 5 },

	attacks = {
		{ element = "fire", damage = { 5, 15 }, chance = 25, radius = 1, effect = "fire area" },
	},

	armor = 2, defense = 5, mitigation = 0.12,
})
