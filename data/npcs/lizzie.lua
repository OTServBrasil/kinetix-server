local targuna = include("targuna")

local TEMPLE, TEMPLE_ICON = Position(31936, 31862, 7), 19

local function at(step)
	return function(player)
		return player:own():quest(targuna.LIZARDS) == step
	end
end

local function greets(step, text)
	return { "hi", also = { "hello" }, greets = true, when = at(step), text = text }
end

-- ASSUMED(15.40): her outfit, and the words while the commander lives or after
-- a "no".
npc("Lizzie", {
	outfit = { look = 138, head = 115, body = 100, legs = 101, feet = 116 },
	still = true,
	says = { "Where did I leave my research papers?" },
	messages = {
		greet = "Hello there |PLAYERNAME|, how can I help you today?",
		farewell = "Goodbye!",
		walkaway = "Goodbye!",
	},
	answers = {
		greets(0, "Hey there. I need your help urgently, we have to {save} Targuna!"),
		greets(1, "There you are! How's our {mission} doing?"),
		greets(2, "There you are! How's our {mission} doing?"),
		{
			"save",
			also = { "mission", "quest", "lizards" },
			when = at(0),
			text = {
				"Finally! I need your help here adventurer.",
				"My research suggests there is an ancient lizard group, which poses a real threat to us here on Targuna. We need to put a stop to that NOW! Are you ready?",
			},
			yes = {
				text = {
					"I finally found someone to help me, seriously thank you!",
					"Though we must start now, the lizards won't wait for us! I've marked the {temple} entrance on your map.",
				},
				reset = true,
				when = at(0),
				action = function(player)
					local own = player:own()
					targuna.begin(own, targuna.LIZARDS)
					own:mark_map(TEMPLE, TEMPLE_ICON, "Hidden Lizard Temple")
				end,
			},
			no = "Come back when you are ready. But don't wait too long!",
		},
		{ "mission", also = { "quest", "lizards" }, when = at(1), text = "The lizards are still down there! Enter the {temple} in the north of Targuna and put an end to their commander." },
		{
			"mission",
			also = { "quest", "lizards" },
			text = {
				"Thank you for finally putting an end to this ancient lizard clan hidden inside the temple here on Targuna.",
				"Make sure to visit {Camilla} at her office, if you haven't already. And if you're in for more trouble then I'd suggest talking to {Sterling} and {Emiliana}.",
			},
			action = function(player)
				local own = player:own()
				if own:quest(targuna.LIZARDS) == 2 then
					own:set_quest(targuna.LIZARDS, 3)
				end
			end,
		},
		{ "name", text = "It's Lizzie, with double z." },
		{ "lizzie", text = "That's the name, I bet you are here for the {lizards}." },
		{ "job", text = "Well, short and simple - I research many types of {lizards}." },
		{ "temple", text = "There's an underground temple at the north part of Targuna - be careful out there." },
		{ "ship", also = { "indigo", "captain" }, text = "The boat on the south side of this island can bring you to Thais and back to Targuna. You should talk to the Captain whenever you're ready for the Tibian Mainland." },
		{
			"pirates",
			text = {
				"Nothing in this world will bring me close to any of these dangerous pirates on Aragonia.",
				"But if we're talking about Sterling, well then I have another opinion ...",
			},
		},
		{ "turtle", text = { "What turtle?", "I do research on lizards." } },
		{ "postal", also = { "post" }, text = "If there's ever a need to send a letter or a parcel, Leonora has you covered. Her office is in the northern part of the island." },
		{ "mayor", text = "The mayor was elected unanimously, Camilla does such a great job of representing our island and us as citizens." },
		{ "bank", text = "Adrian has been doing all of our finances for quite some time now. The bank can be found right next to us, you can spot it easily with the sign next to it." },
		{ "shop", text = "The shop is right here, you can resupply and freshen up before heading into battle, Aurelia will take care of all these needs." },
		{
			"travel",
			text = {
				"We have a few main travel options here, you can travel with Captain Indigo to Thais or use the turtle to travel to Aragonia.",
				"Though I keep forgetting the turtle's name ... What was it again, arrg!",
			},
		},
		{ "matilda", text = "Isn't that the turtle with which you can travel to Aragonia? Not sure, I should talk to my dear Sterling about that after my research." },
		{ "aragonia", text = "That pirate island?! I wouldn't want to mess with them, no thank you!" },
		{
			"newhaven",
			text = {
				"Oh I loved that island, though it has been quite some time since my last visit. Though I heard about a tragedy that occurred inside their main mine.",
				"Some words are telling stories about corruption, others about ghosts ...",
			},
		},
		{
			"targuna",
			text = {
				"What a beautiful place it has become over the years.",
				"Especially after we constructed more buildings and opened more stores and offices, in order to make sure that every visitor has their need fulfilled.",
			},
		},
		{ "adrian", text = "At the bank you can deposit your well earned money, withdraw from your already existing fortune and even make transactions for other things in the tibian world." },
		{ "aurelia", text = "Aurelia is taking care of all supplies that come in on a regular basis from Thais. She sells these in her shop south of the depot." },
		{ "camilla", text = "Our mayor Camilla can be found in the upper levels of the depot. Once you're done with my mission you can make a report on my research and your findings." },
		{
			"emiliana",
			text = {
				"Isn't she the imbuement expert?!",
				"I heard she made quite the fortune with that and then settled down here on Targuna. I bet she has a lot to tell.",
			},
		},
		{ "leonora", text = "Leonora runs the post office here in Targuna. Everything related to parcels and letters can be done in the post office." },
		{ "sterling", text = "He's great, I always enjoyed the after hours while fishing on the beach in the south. You can really talk about a lot with him, he's always open for adventures." },
	},
})
