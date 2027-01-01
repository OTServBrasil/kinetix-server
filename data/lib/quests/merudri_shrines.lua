-- Kinetix Server - Copyright (C) 2026 Lucas Giovanni
-- SPDX-License-Identifier: GPL-2.0-only

-- The shrines of The Way of the Monk, in the order to visit them. The masters
-- of the Merudri read their names here.
return {
	-- On Targuna since 2026. The old one, south of Thais, is where the masters
	-- still send to.
	{ name = "Guidance", at = { 32454, 32292, 7 }, also_at = { 31931, 31866, 7 }, level = 6, item = 50267 },
	{ name = "Tranquility", at = { 32323, 32380, 6 }, level = 20, item = 50271, experience = 2500 },
	{ name = "Respect", at = { 32410, 31272, 3 }, level = 30, spell = "Mystic Repulse", experience = 5000 },
	{ name = "Legacy", at = { 32610, 31634, 7 }, level = 40, item = 50269, experience = 10000 },
	{ name = "Empathy", at = { 32532, 31569, 13 }, level = 50, item = 50273, experience = 15000 },
	{ name = "Harmony", at = { 32966, 32649, 8 }, level = 70, item = 50274, experience = 30000 },
	{ name = "Power", at = { 32890, 32352, 15 }, level = 100, item = 50272, experience = 60000 },
	{ name = "Knowledge", at = { 33369, 31155, 8 }, level = 110, spell = "Forceful Uppercut", experience = 75000 },
	{ name = "Serenity", at = { 32778, 31525, 9 }, level = 150, item = 50268, experience = 150000 },
	{ name = "Eternity", at = { 33842, 31622, 3 }, level = 275, spell = "Focus Harmony", experience = 500000 },
}
