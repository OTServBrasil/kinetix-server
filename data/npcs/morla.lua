local targuna = include("targuna")

local ROPE, PRICE = 3003, 50

local function at(step)
	return function(player)
		return player:own():quest(targuna.TREASURE) == step
	end
end

local function is_done(player)
	local own = player:own()
	return own:quest(targuna.TREASURE) == 1 and own:quest(targuna.PIRATES) >= targuna.PIRATES_WANTED
		and own:quest(targuna.EGGS) >= targuna.EGGS_WANTED
end

local function missing(player)
	local own = player:own()
	return ("There is still something to do. Pirates you took care of: %d of %d. Eggs you saved: %d of %d."):format(
		math.min(own:quest(targuna.PIRATES), targuna.PIRATES_WANTED), targuna.PIRATES_WANTED,
		math.min(own:quest(targuna.EGGS), targuna.EGGS_WANTED), targuna.EGGS_WANTED)
end

-- ASSUMED(15.40): her looks, the words when something is missing, after a "no"
-- or without room, and that she hands the map again to who lost it.
npc("Morla", {
	outfit = { look = 197 },
	still = true,
	says = { "Oh a friendly visitor, how nice!" },
	messages = {
		greet = "Oh hello |PLAYERNAME|, what brings you here again?",
		farewell = "Goodbye adventurer!",
		walkaway = "Goodbye adventurer!",
	},
	answers = {
		{ "hi", also = { "hello" }, greets = true, when = at(1), text = "Oh hello, I wasn't expecting anyone so soon ... What has Sterling told you?" },
		{
			"mission",
			also = { "quest", "pirates", "eggs" },
			when = at(1),
			text = {
				"Yes, I indeed have a mission for you though I bet Sterling might have already told you about it.",
				"Please take care of these pirates and collect and save my eggs around the island, did you already complete your objective?",
			},
			answers = {
				{
					"yes",
					when = is_done,
					text = {
						"Thank you so much for taking care of these pirates and collecting these precious eggs. Here take this as a sign of gratitude, I found it laying around in the sand near a rock, it might be useful once you've decrypted it.",
						"I bet Sterling can help you with that, now go and see where this map leads you, take care adventurer |PLAYERNAME|!",
					},
					reset = true,
					action = function(player)
						local own = player:own()
						own:set_quest(targuna.TREASURE, 2)
						own:hand(targuna.MAP, 1)
					end,
				},
				{ "yes", text = missing, reset = true },
				{ "no", text = missing, reset = true },
			},
		},
		{
			"mission",
			also = { "quest", "map" },
			when = function(player)
				return at(2)(player) and player:own():carries(targuna.MAP) == 0
			end,
			text = "Have you lost the old map? I drew a copy of it, here. Bring it to Sterling.",
			action = function(player)
				player:own():hand(targuna.MAP, 1)
			end,
		},
		{ "mission", also = { "quest", "map" }, when = at(2), text = "I bet Sterling can help you with the map, now go and see where it leads you, take care adventurer |PLAYERNAME|!" },
		-- ASSUMED(15.40): for who did not talk to Sterling yet.
		{ "mission", also = { "quest", "pirates", "eggs" }, when = at(0), text = "These pirates make my life so hard ... You should talk to my friend Sterling on Targuna about it." },
		{ "mission", also = { "quest", "pirates", "eggs" }, text = "Thank you again |PLAYERNAME|!, I don't have more to ask from you for the moment. Stay safe!" },
		{
			"map",
			also = { "treasure" },
			when = function(player)
				return player:own():quest(targuna.TREASURE) >= 3
			end,
			text = {
				"He could actually decipher the old map?! I knew he could - obviously ...",
				"Then at least stealing it from the sleeping pirate was worth the risk. Thank you again for helping me and all these eggs. I'm so grateful for everything you've done here for us!",
			},
		},
		{
			"rope",
			also = { "help" },
			text = {
				"Ohh, have you lost the important rope?",
				"Let me help you out, I happen to have some laying around.",
				"Would you like to buy it one rope for 50 gold ?",
			},
			answers = {
				targuna.sells({
					item = ROPE, price = PRICE,
					text = "There you have it, use it wisely adventurer.",
					refusal = "You need 50 gold and some room for the rope.",
				}),
				{ "no", text = "Stay safe!", reset = true },
			},
		},
		{ "name", text = "My name is Morla." },
		{
			"job",
			text = {
				"Funny human ...",
				"I'm a turtle ...",
				"Well you could say my only job is to enjoy my time here and make sure my children stay alive.",
			},
		},
		{
			"travel",
			text = {
				"I'm sure Matilda took good care of your ride to Aragonia. Though sometimes when the current fights against you, the journey can take much longer.",
				"I hope you won't experience that sometime soon.",
			},
		},
		{ "matilda", text = "Matilda is one of Sterlings best friends, they've been friends for as long as I remember." },
		{ "sterling", text = "I owe him so much ... Life hasn't been easy for me, but he was always there for me. As a listener, as a helper - and as a friend." },
		{
			"aragonia",
			text = {
				"I'm here to stay, ever since seeing the light of days on this island, I knew that I will never want to leave.",
				"The current pirate situation unfortunately makes it even harder to stay, but it's not just me that's affected. All these turtle eggs need me and you too as their safeguard in difficult times.",
			},
		},
		{ "targuna", text = "Sometimes I miss having peace and more of a silent environment that I call home, right?. It used to be just like that here on Aragonia not too long ago, when the pirates weren't all over the place ..." },
	},
})
