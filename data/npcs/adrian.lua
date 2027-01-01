-- ASSUMED(15.40): his outfit.
npc("Adrian", {
	job = "banker",
	bank = true,
	outfit = { look = 133, head = 57, body = 113, legs = 95, feet = 113 },
	still = true,
	says = {
		"Deposit your money here!",
		"I will take care of all your financial matters with complete confidence.",
	},
	messages = {
		greet = "Welcome to the Tibian bank, adventurer! Deposit your gold or withdraw your money from your {bank account}.",
		farewell = "Farewell.",
		walkaway = "Farewell.",
	},
	answers = {
		{ "name", text = "My name is Adrian." },
		{ "job", text = "I`m the banker here in Targuna. It's my job to manage your bank account and change currencies." },
		{ "shop", text = "I neither sell nor buy anything here. You can visit Aurelia's shop to do so. You can find her in the building over here. I can only assist you with bank related things." },
		{ "time", text = "It is exactly |TIME|." },
		{ "quest", also = { "mission" }, text = "I'm just a banker. But ask around, maybe someone else could need your help." },
		{ "island", text = "If you enjoy the life outside of busy cities, you've come to the right place." },
		{ "main", text = "This is the main continent of Tibia. You can talk to Indigo if you seek a passage for the Mainland." },
		{ "targuna", text = "This is our little island here. We are just a small community, but we have good trade relations with the Thais." },
		{ "thais", text = "Thais is our beautiful capital, ruled by our beloved king Tibianus III." },
		{ "adrian", text = "Yes?" },
		{ "aurelia", text = "My wife Aurelia runs a small shop here in the town. You can buy useful things for your adventures, but also sell things you might not need any longer. You will find her shop in the south of the town." },
		{ "camilla", text = "She is our mayor so to say." },
		{ "indigo", text = "She often sails to Thais. You can find her on her ship at the eastern shore." },
		{ "leonora", text = "She runs the post office here in Targuna. You can find her north of the depot." },
		{ "king", text = "Our king is Tibianus III. He resides in the capital Thais." },
		{ "tibianus", text = "Yes, he's our king. He resides in the capital Thais." },
	},
})
