local targuna = include("targuna")

local PLATINUM, EXPERIENCE = 3035, 1500

local function at(step)
	return function(player)
		return player:own():quest(targuna.LIZARDS) == step
	end
end

-- ASSUMED(15.40): her outfit, and the words after a "no".
npc("Camilla", {
	outfit = { look = 140, head = 79, body = 94, legs = 79, feet = 95 },
	still = true,
	messages = {
		greet = "Greetings my friend!",
		farewell = "Farewell!",
		walkaway = "Farewell!",
	},
	answers = {
		{
			"mission",
			also = { "quest" },
			when = at(3),
			text = {
				"What mission? The hidden temple?! Ohh my, they were hiding inside the temple ruins on Targuna? How many you say?! How could we be so blind ...",
				"Now tell me |PLAYERNAME|, did you put an end to their commander?",
			},
			yes = {
				text = {
					"Ohh ... Wow, these lizards ... I'm glad you could put an end to it, I don't want to think about what could've happened if this problem had gone under our radar.",
					"Thank you! There's a gift as a sign of gratitude for all you've done. I'm sure you'll find some interesting things in Aurelia's shop.",
				},
				reset = true,
				when = at(3),
				action = function(player)
					local own = player:own()
					own:set_quest(targuna.LIZARDS, 4)
					own:hand(PLATINUM, 2)
					own:gain_experience(EXPERIENCE)
				end,
			},
			no = "Stay safe adventurer |PLAYERNAME|!",
		},
		{
			"mission",
			also = { "quest" },
			when = at(4),
			text = {
				"What mission? I really didn't order anything this time again ...",
				"That doesn't mean that I'm not grateful for your saving actions here on Targuna, but we and I have to focus on other things now.",
				"Stay safe adventurer |PLAYERNAME|!",
			},
		},
		-- ASSUMED(15.40): what she says before that.
		{ "mission", also = { "quest" }, text = "What mission? I really didn't order anything this time again ..." },
		{ "enemy", text = "We don't have any real enemies here. There's a tribe of lizards in the north of this island but they leave us alone." },
		{ "name", text = "I am Camilla." },
		{ "job", text = "I am the {mayor} of this isle." },
		{
			"mayor",
			text = {
				"Well, mayor is perhaps a bit of an exaggeration. Targuna is very small, after all. ...",
				"Nevertheless, I take care of important matters, represent the village in Thais if necessary, and try to ensure that everyone here is doing well and that there are no disputes.",
			},
		},
		{ "news", text = "Nothing new from the north." },
		{ "king", text = "Tibianus III is our king. He resides in the capital Thais." },
		{ "isle", text = "We call our small island {Targuna}." },
		{ "sell", text = "You should visit Aurelia's shop if you wish to sell or buy something." },
		{
			"aragonia",
			text = {
				"A beautiful island, just like ours. Though it has a serious pirate problem.",
				"Maybe you should talk to {Sterling} about that.",
			},
		},
		{ "targuna", text = "This is our small island here, our safe haven. Not many things of interest here for an adventurer, I assume." },
		{ "thais", text = "Thais is our capital city, on the main continent. Captain Indigo offers a passage, if you want to go there. You can find her on her ship east of here." },
	},
})
