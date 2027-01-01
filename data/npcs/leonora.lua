-- ASSUMED(15.40): her outfit.
npc("Leonora", {
	outfit = { look = 136, head = 114, body = 86, legs = 87, feet = 95 },
	still = true,
	says = {
		"Welcome to the post office!",
		"If you need help with letters or parcels, just ask me. I can explain everything.",
	},
	shop = {
		{ "label", buy = 1 },
		{ "letter", id = 3505, buy = 8 },
		{ "letter", id = 3505, buy = 5, needs = { Storage.Quest.U7_24.ThePostmanMissions.Rank, 1 } },
		{ "parcel", id = 3503, buy = 15 },
		{ "parcel", id = 3503, buy = 10, needs = { Storage.Quest.U7_24.ThePostmanMissions.Rank, 1 } },
	},
	messages = {
		greet = "Welcome to my post office! I can sell you parcels and the like.",
		farewell = "Good bye, adventurer.",
		walkaway = "Good bye, adventurer.",
		trade = "Here. Don't forget that you need to buy a label too if you want to send a parcel. Always write the name of the receiver in the first line and make sure you enter it correctly.",
	},
	answers = {
		{ "name", text = "My name is Leonora." },
		{ "job", text = "I am running this post office." },
		{ "help", text = "With our mail system you can send letters and parcels to other Tibians. I can either explain how letters and parcels work or sell them to you if you ask me for a {trade}." },
		{ "offer", text = "I sell parcels and letters. Ask me for a {trade} if you're interested. I can also explain how the mail system works." },
		{ "post", text = "Of course, just browse through my wares." },
		{ "depot", text = "Each major city has at least one depot. Just step in front of one of the lockers and you can store items inside. Your mail will also arrive there. It doesn't matter which depot you stored it in - you can retrieve all your items from any depot in any city!" },
		{ "time", text = "It is |TIME|." },
		{ "targuna", text = "That's the name of this small island here. It has been inhabited for quite some time, but we have always remained a rather small community." },
		{ "tibia", text = "This is the world we live in." },
		{ "adrian", text = "He runs the bank here in Targuna. You can find him south of the depot. He is also Aurelia's husband." },
		{ "aurelia", text = "Aurelia has a shop south of the depot. She sells all kinds of useful things and also buys goods. She is also married to Adrian." },
		{ "camilla", text = "She's basically our mayor. Well, maybe that's a bit of an exaggeration for such a small village. But she takes care of everything important." },
		{
			"indigo",
			text = {
				"Indigo is a captain of the Royal Tibia Line. You can find her on her ship east of here. She can take you to the capital city of Thais. ...",
				"And ... between you and me, I think she has some kind of secret. But I haven't yet figured out what it could be. There's something about her that is ... mysterious.",
			},
		},
	},
})
