local targuna = include("targuna")

local SPOT, CROSS, EXPERIENCE = Position(31948, 31924, 7), 4, 3000

local function at(step)
	return function(player)
		return player:own():quest(targuna.TREASURE) == step
	end
end

local function has_map(player)
	return player:own():quest(targuna.TREASURE) == 2 and player:own():carries(targuna.MAP) >= 1
end

local LOOKS_FOR_HELP = "Ahoyyy there, you might be just who I'm looking for. I need some help on an {adventure} ..."

local function greets(step, text)
	return { "hi", also = { "hello" }, greets = true, when = at(step), text = text }
end

-- ASSUMED(15.40): his outfit, and the words for who is not of level 10 yet,
-- without the map or after a "no".
npc("Sterling", {
	outfit = { look = 151, head = 78, body = 94, legs = 114, feet = 115, addons = 2 },
	still = true,
	says = {
		"How does my hat look?",
		"No need to fear my turtle Matilda, she doesn't bite.",
		"Arrrr, are you ready for some adventures overseas?",
	},
	messages = {
		greet = "Ahoyyy there traveller, what brings you to me?",
		farewell = "Goodbye!",
		walkaway = "Goodbye!",
	},
	answers = {
		greets(0, LOOKS_FOR_HELP),
		greets(1, "Ahoyyy there, back from your {quest} I see."),
		greets(2, "Ahoyyy there, back from your {quest} I see."),
		{
			"adventure",
			also = { "mission", "quest" },
			when = function(player)
				return at(0)(player) and player:getLevel() < targuna.TREASURE_LEVEL
			end,
			text = "You need some more experience for this one. Come back once you have reached level 10.",
		},
		{
			"adventure",
			also = { "mission", "quest" },
			when = at(0),
			text = {
				"I do have something that's been bothering me as of late. On the closest island, Aragonia, some pirates crash landed.",
				"Ever since they arrived, these pirates have been wreaking havoc on the surrounding islands and capturing wild turtles, including Targuna itself. Could you help me and this island by taking care of this threat with that?",
			},
			yes = {
				text = "Thank you adventurer! In order to travel to Aragonia just sit down on the back of my turtle Matilda here and enjoy the ride - free of charge of course!",
				reset = true,
				when = at(0),
				action = function(player)
					targuna.begin(player:own(), targuna.TREASURE)
				end,
			},
			no = "Well, if you change your mind, you know where to find me.",
		},
		{
			"quest",
			also = { "mission", "adventure", "map" },
			when = has_map,
			text = {
				"Oh, would you look at that, you really helped us out here. I'm glad to see you alive and well!",
				"Did Morla hand you anything for your service?",
			},
			yes = {
				text = {
					"Thank you for bringing me that map. If I see that correctly the X that marks the spot seems to be here on Targuna.",
					"Let me mark it for you, don't wait too long to grab it. I'd be a shame if you were too late ...",
				},
				reset = true,
				when = has_map,
				action = function(player)
					local own = player:own()
					if own:take(targuna.MAP, 1) then
						own:set_quest(targuna.TREASURE, 3)
						own:gain_experience(EXPERIENCE)
						own:mark_map(SPOT, CROSS, "Treasure")
					end
				end,
			},
			no = "Then you should talk to her once more.",
		},
		{ "quest", also = { "mission", "adventure" }, when = at(1), text = "The pirates are still on Aragonia. Take care of them and talk to Morla, she lives in the south of the island." },
		{ "quest", also = { "mission", "adventure", "map" }, when = at(2), text = "Did Morla not hand you anything? Then you should talk to her once more." },
		{ "quest", also = { "mission", "adventure" }, when = at(3), text = "I marked the spot on your map. All you need now is a shovel!" },
		{ "quest", also = { "mission", "adventure" }, text = "Thank you for your service but I don't have another mission for you." },
		{ "name", text = "The name's Sterling, at your service." },
		{ "sterling", text = "That's my name, what can I help you with?" },
		{
			"job",
			text = {
				"Well, depends on who dares to ask me ...",
				"For some I'd say part-time hobby pirate and for others I'd say owner of the Turtle Travel Agency. So if there's ever a need for you to get from one place to another, we might have a deal.",
			},
		},
		{ "turtle", text = "Such majestic creatures. I have the pleasure of owning multiple them. With my turtles you can travel from Targuna to Aragonia and vice versa. You only need to walk on their back and enjoy the ride, no need to pay." },
		{
			"lizards",
			text = {
				"Ever since moving here these ruins on the north of Targuna seem to get more and more attraction from all kinds of evil forces.",
				"Maybe someone should do something about that, just to be sure we are safe around here.",
				"Maybe you should talk to {Lizzie}, if you haven't already.",
			},
		},
		{
			"ship",
			also = { "travel" },
			text = {
				"Technically we have 3 different ships or rather ways of travel",
				"On the south we have a smaller route where Anna from Newhaven often brings in new adventurers, on the east we have Captain Indigo connecting our small island to the Thais Peninsula and obviously we have my dear Matilda right next to us.",
				"With her you can travel to Aragonia and back, but be warned dangerous pirates are residing on that island.",
			},
		},
		{ "pirates", text = "I think my outift looks pretty realistic, though I know where you can find some real pirates that aren't so friendly ..." },
		{ "bank", text = "The bank is run by Adrian, I'm sure he can help you with anything related to financial matters." },
		{ "shop", text = "You can find the shop at the south east part of Targuna, you will find Aurelia there. I heard she got plenty of useful items for any matter in stock." },
		{ "mayor", text = "Someone has to make desicions. Fortunately for us Camilla was ready and has been doing a great job so far. You can find her upstairs of the depot in the middle of the town." },
		{ "postal", also = { "post" }, text = "Since where here in Targuna are quite far away from the main land, we often find ourself connecting to others via post. Visit Leonora just north of the depot for that matter." },
		{
			"outfit",
			text = {
				"Mhm? What outfit, I'm the real pirate Sterling ...",
				"Well, okay you got me, it's obviously still Sterling, but the pirate part might be a bit over the top. It's only a part-time hobby pirate.",
			},
		},
		{ "adrian", text = "A good guy, he's been running the bank here on Targuna for quite some time now. So if you need any financial advice, you can find him just south of us." },
		{ "aurelia", text = "Aurelia moved to Targuna not too long ago, but she's certainly made a name for herself by supplying us with everything we need. So if there's ever a need for some new supply, I'm sure she will have you covered." },
		{ "camilla", text = "Camilla is the mayor of this beautiful town, she was elected unanimously. She been taking great care of it and we as a town are expecting much more visitors soon." },
		{
			"indigo",
			text = {
				"Our Captain Indigo connects us to Thais and therefore it's whole peninsula, though it takes some time and financial resources to travel that far.",
				"But I hear she's having a discount when you hand her a special ticket. Sounds interesting, maybe I should do some more travelling ...",
				"You can find her on the east of the island, you can't overlook her ship.",
			},
		},
		{
			"emiliana",
			text = {
				"She's your friendly wizard in the neighborhood, if I remember correctly she made a name for herself with perfecting the art of imbuing items for years. Some say she made quite the fortune with that. Nowadays she often won't look outside for days ...",
				"Last time I saw her she said something about a portal, maybe you should talk to her some time soon.",
			},
		},
		{ "leonora", text = "Leonora takes care of our postal matters, so if there's ever a need to send a package or letter she can help you. She's residing her post shop in her house just north east of us, just north of Emiliana." },
		{ "lizzie", text = "She's known for her deep and respected research on lizards and their clan behaviour after bigger ancient group were forced to diverge into smaller groups, that each has their own rules and rituals." },
		{
			"matilda",
			text = {
				"Matilda is a precious girl, she's been with me for the better part of my life. She's deeply truly trustworthy companion and travel partner. If you ever need a ride, possibly to Aragonia we got you covered.",
				"Just hop on her back and let her do the working.",
			},
		},
		{
			"aragonia",
			text = {
				"It used to be a resort for fishermen and part-time pirates, but ever since these pirates crash landed there, they make nothing but trouble ...",
				"Because of them the island isn't safe for tourists and should be avoided. That is if you're not interested in an adventure.",
			},
		},
		{ "newhaven", text = "What do you know about it, I haven't been there for so long. I wonder if Anna still gives her boat lessons, and whether these dangerous goblins still inhabit part of the island." },
		{
			"targuna",
			text = {
				"Targuna is cute island in the middle of nowhere, it really does have something idyllic. Only a few adventurers and travellers here and there.",
				"Albeit those pesky pirates in the surrounding islands and those lizards at the north could become a danger in the future.",
			},
		},
	},
})
