local targuna = include("targuna")

local EXPERIENCE, PRICE = 5000, 1000
local CRIMSON_COURT = 12 -- the floor of her other place, behind the portal

local function at(step)
	return function(player)
		return player:own():quest(targuna.HEAT) == step
	end
end

local function is_below(player)
	return player:getPosition().z == CRIMSON_COURT
end

local function greets(step, text, when)
	return {
		"hi", also = { "hello" }, greets = true, text = text,
		when = function(player)
			return at(step)(player) and (not when or when(player))
		end,
	}
end

-- Whether it may get the turnips again: who gave them to the ram may not.
local function lost_them(player)
	local own = player:own()
	return at(4)(player) and own:carries(targuna.TURNIPS) == 0 and not own:has_mount(targuna.RAM)
end

local GO_UP = "Go upstairs, open the door and walk through the portal, I will hand you more information once we're inside."
local TASK = {
	"Right, so I gathered some information. We currently are at an upper level of the Crimson Court, down below are at least two more areas, though I haven't scouted anything related to the Herald yet.",
	"Your task is to do exactly that, find out where the Herald resides and defeat him to end his reign of terror once and for all.",
}

-- She stands in her house and behind the portal.
-- ASSUMED(15.40): her outfit, and the words for who is not of level 12 yet,
-- after a "no" or about lost turnips.
npc("Emiliana", {
	outfit = { look = 141, head = 97, body = 94, legs = 113, feet = 95 },
	still = true,
	says = {
		"Well, well how do I go about it?!",
		"What makes these fire walls disappear?",
		"What are these weird plates down there?",
		"Take care and drink enough water. That heat can kill.",
	},
	messages = {
		greet = "Well well well, if that isn't the glorious |PLAYERNAME|!",
		farewell = "Good bye!",
		walkaway = "Good bye!",
	},
	answers = {
		greets(0, "Hey, I really need your help on an important {mission} urgently."),
		greets(1, "Great that you're here, we need to move quickly!"),
		greets(2, "Great that you're here, we need to move quickly!"),
		greets(3, { "Hey adventurer |PLAYERNAME|! Is it just me or has it gotten hotter in here, anyways ...", "Tell me about your {mission}." }),
		{
			"mission",
			also = { "quest", "help" },
			when = function(player)
				return at(0)(player) and player:getLevel() < targuna.HEAT_LEVEL
			end,
			text = "This one is too dangerous for you. Come back once you have reached level 12.",
		},
		{
			"mission",
			also = { "quest", "help" },
			when = at(0),
			text = "Ah yes, finally someone's ready for a real challenge. Are you willing to help me defeat the yet unknown danger inside the portal upstairs?",
			yes = {
				text = "Great! Here's what I need you to do: " .. GO_UP,
				reset = true,
				when = at(0),
				action = function(player)
					targuna.begin(player:own(), targuna.HEAT)
				end,
			},
			no = "Well, then I have to wait for someone else.",
		},
		{
			"mission",
			also = { "quest", "help" },
			when = function(player)
				return is_below(player) and (at(1)(player) or at(2)(player))
			end,
			text = TASK,
			action = function(player)
				player:own():set_quest(targuna.HEAT, 2)
			end,
		},
		{
			"mission",
			also = { "quest", "help" },
			when = function(player)
				return at(1)(player) or at(2)(player)
			end,
			text = GO_UP,
		},
		{
			"mission",
			also = { "quest", "help" },
			when = at(3),
			text = {
				"I can feel it already, the Herald has been defeated by your very own hands.",
				"I can't tell you how happy I am that my wicked portal won't be the beginning of a tragedy. Here this is for you, take it as a sign of gratitude for your hard work. Would you like to have it now?",
			},
			yes = {
				text = {
					"Well there you go, let me gift you this as form of my gratitude for your help. Maybe the lonely ram on Targuna wouldn't mind taking a bite or two ...",
					"Anyways, I'll see you around.",
				},
				reset = true,
				when = at(3),
				action = function(player)
					local own = player:own()
					own:set_quest(targuna.HEAT, 4)
					own:hand(targuna.TURNIPS, 1)
					own:gain_experience(EXPERIENCE)
				end,
			},
			no = "Just tell me when you want to have it.",
		},
		{
			"mission",
			also = { "quest", "turnip", "lose", "lost" },
			when = lost_them,
			text = "Have you lost the turnips I gave you? I can sell you another bunch for 1000 gold. Would you like to have it?",
			answers = {
				targuna.sells({
					item = targuna.TURNIPS, price = PRICE, may = lost_them,
					text = "Well there you go. Take better care of them this time!",
					refusal = "You need 1000 gold and some room for the turnips.",
				}),
				{ "no", text = "As you wish.", reset = true },
			},
		},
		{
			"mission",
			also = { "quest", "help", "turnip" },
			text = {
				"That's everything for now, I don't need your help with any mission currently.",
				"Thank you so much for your service, I'm sure you'll find a good use for my gift.",
			},
		},
		{ "name", text = "Nice to meet you |PLAYERNAME|, the name's Emiliana." },
		{ "job", text = "I used to teach imbuing all around the tibian world, maybe someday you will meet up with Alibinius at Thais. Imbuement is such a powerful thing if done correctly." },
		{
			"lizards",
			text = {
				"We once had a lizard problem at the north of the island, but I think it has been there for quite some time now ...",
				"Maybe you could ask Lizzie about it, he's been researching them for some time now.",
			},
		},
		{ "ship", text = "The bigger ship in the east belongs to our Captain Indigo" },
		{
			"pirates",
			text = {
				"Who? Sterling?!",
				"Well I'd say that's not a real pirate, though if you're talking about these pesky pirates on Aragonia, then wow these are definitely pirates to be scared of.",
				"I wouldn't want to be around them.",
			},
		},
		{ "postal", text = "Leonora is responsible for all our parcel and letter service here on Targuna, you can find her at her office just north of us." },
		{ "mayor", text = "The mayor of Targuna has historically been residing in the upper floors and room of the depot in the middle of the Island, so if there's ever a need to visit Camilla at her office, you'll know exactly where to look." },
		{ "bank", text = "At the bank you can find Adrian, he will surely take care of all your financial needs like depositing, withdrawing and other costly topics." },
		{ "shop", text = "Selling and buying supplies is all taken care off by our dearest Aurelia. You can find her at the south east side of Targuna, basically right south of my house." },
		{
			"travel",
			text = {
				"I'd say you got two options, one reasonable and another one not as much. You could even travel with Matilda to Aragonia and see what the pirates are up to ... or.",
				"You could be sane and travel to Thais with Captain Indigo and get to see the beauty of the Tibian mainland, your choice I suppose ...",
			},
		},
		{ "captain", text = "Our beloved Captain Indigo is the only way to travel to mainland from here, therefore she is the only connection for other resources, supplies and things alike. You can find and sell supplies at Aurelia's shop just south of my home." },
		{
			"imbuement",
			text = {
				"Having the option to imbue astral power into your gear making it stronger, more potent and fitting for your style really can make a night and day difference.",
				"You should try it out for yourself someday as well.",
			},
		},
		{ "adrian", text = "Having Adrian as our financial advisor and helper here is surely nothing short of a blessing, so whenever you find yourself having little fortune in your pockets, pay him a visit and make sure you deposit it." },
		{ "aurelia", text = "Aurelia has a little shop just south of me, so whenever you might need new supplies or want to sell some stuff, I'd suggest paying her a visit." },
		{ "camilla", text = "Our precious mayor Camilla takes care of every official request and everything representative in and around Targuna. She's rather new here, though we couldn't be better off with anyone else." },
		{
			"indigo",
			text = {
				"She owns the boat on the east of Targuna, which can take you straight to Thais, whenever you so desire. I heard if you hand her a ticket you get your ride free of charge.",
				"I tell you, that's a deal!",
			},
		},
		{ "emiliana", text = "That's my name, what's up?" },
		{ "leonora", text = "Everybody has to use the post office and so do we here on Targuna. Leonora takes care of all the work, by making it able to send and receive parcels, letters and many other things." },
		{
			"lizzie",
			text = {
				"She told me about her research on ancient lizard groups ...",
				"May sound interesting at first, but I wouldn't want to hear that again, I'll tell you that!",
			},
		},
		{ "matilda", text = "Isn't that his turtle? She once got me to Aragonia and back for free. I definitely wasn't the smoothest ride, but I won't complain for that price ..." },
		{
			"sterling",
			text = {
				"He's not a real pirate honestly, I think part-time seems more fitting here, nevertheless he's a nice pirate to have around.",
				"If you ever feel the need to travel to Aragonia, you should talk to him about it.",
			},
		},
		{
			"aragonia",
			text = {
				"That pirate island, yeah. Not going to be there anytime soon and I'd advise you to do the same, if you still want to leave alive.",
				"Those pirates are more dangerous than they might seem.",
			},
		},
		{ "newhaven", text = "I've never been there, although I've heard many of our residents used to be frequent visitors." },
		{ "targuna", text = "Such a pleasant little island, it's the perfect place to enjoy my peace and finally go after my hobbies again after travelling around Tibia for quite some time." },
	},
})
