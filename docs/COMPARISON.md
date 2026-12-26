# Our game beside the original

Notes from playing the same skirmish in both on 26 December 2026: Zero Hour 1.04 and Half Past Zero,
Alpine Assault, USA (EU) against an Easy China (APA), $10,000. It records what is
worse, why, and where; what has been fixed since is marked.

How to read it: **seen** was observed on screen, **measured** comes from a bench or a clock, **read**
comes from code or data. The original ran the 1.04 data on TheSuperHackers' build of EA's engine, so
small behaviours may differ from the retail program. It was one match on one map, played to about
10:40 in the original and 5:40 in ours. Screenshots of the original are EA's and stay out of the
repository.

## In short

1. **The map is the worst gap.** A green alpine valley with asphalt and a railway is drawn as a
   brown desert with dirt tracks. The causes are few and known (section 4).
2. **The figures are not the problem.** Cost, build time, hit points, speed and the main weapon
   match 1.04 for nearly the whole roster. What differs is the **power rule in the
   opening** and probably **income**; sight did, and has been put right.
   The rules behind the figures differ more (section 7).
3. **Our models are richer close up than they look in play.** At the default zoom they read as pale
   boxes. The original gets more from outline, contrast, smoke and mess.

## 1. Models, buildings, animations

### Buildings

| | Original (seen) | Ours (seen) |
|---|---|---|
| Outline | Distinct shapes: lattice mast with a big dish, arched hangar, tall chimneys, pylons | Mostly bevelled boxes with flat roofs; Command Center, Barracks and Supply Center look related |
| Ground plate | Cracked, stained concrete with irregular edges and wire fence | Clean, regular slab with a hard edge, lifted off the ground like a tile |
| Surface | Dents, panel lines, ladders, vents, dirt, all in strong contrast | Even grey; the wear exists but vanishes at the default zoom |
| Side colour | Bright stripes along roof edges, chimneys and flags | Teal areas on roofs, which look like fittings rather than a side's colour |
| Life | Dark smoke from War Factory and power plant, large waving flag, big turning dish | Thin pale steam (it exists, but is hard to see), small flag, small dish |
| Supply source | Large fenced yard of containers and crates with corner lamps | A small heap, for a dock and a small pile alike |

### Units

- **Tanks**: the original's have track skirts, hatches, stowage, a clear barrel and green bands. Ours
  are light grey on light sand and hard to tell apart at the default zoom.
- **Collector**: the Chinook is large, swings a net of crates below it, and speeds up, brakes and
  hovers. Ours is a small four-rotor lifter. Its load is not visibly picked up or set down, and it
  starts and stops at once.
- **Bulldozer**: the original's puffs exhaust while it works; no exhaust was seen on ours.
- **Standing about**: the original's soldiers and tanks end up at different angles. Ours came out of
  the factory into a tidy row, all facing the same way.
- **Construction**: ours is not worse. The slab, frame, scaffolding and walls closing in are more
  detailed than the original's.

### Not judged

Infantry animation close up, most of the APA and all of the GLA roster, aircraft, damaged building
states side by side, and superweapons.

## 2. Balance

**Read, all 88 units and buildings:** cost, build time, hit points, speed, and the main weapon's damage,
range and rate of fire are equal, apart from these. The first four look like different ways of
writing the same thing and need a check, not a fix:

- EU Assault APC: 20 damage at 300, against 200 at 200 (the original's first entry is its target designator)
- Howitzer and Rocket Artillery: the wait between shots is written as a cooldown, in the original as a reload
- Terrorist, Bomb Truck: our own blast figures instead of the original's "kill itself" weapon
- Angry Mob: one body with 500 hit points, against a nexus with separate people
- **EU Spy Drone: 200 hit points against 100**. This one was a real difference. **Fixed**

### Sight was wrong for most units

**Fixed:** every unit and building has 1.04's figure, counted from its middle, and a building site shows only the ground
it stands on. What follows is how it was.

We worked sight out from weapon range (range + 60) or used one value for whatever has no weapon (100 for units, 120
for buildings). The original gives each its own
`ShroudClearingRange`. Some of the units that had a `sight` of their own had the wrong figure: the
original's `VisionRange`, which is how far a unit looks for targets. In the original's distance units, without our
added unit radius:

| Sees too little | Ours | 1.04 | | Sees too much | Ours | 1.04 |
|---|---|---|---|---|---|---|
| APA Air Transport | 175 | 600 | | EU Howitzer | 410 | 200 |
| EU Longbow | 260 | 600 | | GLA Rocket Site | 600 | 400 |
| EU Commando | 185 | 500 | | GLA Rocket Artillery | 410 | 300 |
| EU Harvester | 300 | 600 | | APA Bunker | 300 | 200 |
| EU Tech Lab | 120 | 400 | | APA Fighter | 380 | 300 |
| EU Spy Drone | 250 | 500 | | APA Thunderfist, GLA Rocket Buggy, EU Assault APC | 360 | 300 |
| EU Recon Trooper | 160 | 400 | | APA Sunstorm | 410 | 350 |
| APA Crane and Harvester | 100 | 300 | | APA Heavy Tank | 235 | 200 |
| Command centers | 120 | 300 | | | | |
| Rocket infantry, all sides | 235 | 400 | | | | |
| Most tanks and light vehicles | 210 | 300 | | | | |
| Ordinary buildings | 120 | 200 | | | | |

Nearly everything saw too little; artillery saw too far and found its own targets, where in the original
it needs a spotter. (An earlier version of this table reckoned our own figures at the wrong scale.)

### Income is probably too fast

- **Measured, ours:** one collector brings $600 about every 14 s.
- **Measured, original:** $1,800 in 42 s with two Chinooks, so about 28 s a trip each.
- The load is the same (8 boxes, 9.6 s to load, 2.9 s to unload). The rest of the original's trip goes on
  speeding up, braking, lining up and hovering, which ours skips.
- **Not a clean comparison:** the original's Supply Center stood roughly twice as far from the yard.
- **Since then** ours speeds up, brakes and lines up as well (section 7, step 4): 24 s a trip at 300 from the
  dock and 28 s at 600 for the EU's Harvester.

### The computer opponent

- **Measured, ours:** against a player who does nothing, Easy China first does damage at 6:47 and has won
  by 7:44. Seeds 1, 7 and 11 gave the same match to the second, so the seed changes nothing here.
- **Since Easy plays by the original's teams** (section 7, step 2): the first hit comes between 7:20 and 7:29
  on that map (8:25 to 8:29 for Prism and Critical Mass, whose signal comes every 240 s), from 3 to 10 units.
  A player who has built nothing still loses the lone Command Center to them, between 8:16 and 11:09.
- **Seen, original:** Easy China first hit the base at about 8:55, did little and had not followed up by
  10:40. It had lost troops to two of my attacks, so this too is only a hint that ours is harsher.

## 3. Timings

| | Original | Ours | Verdict |
|---|---|---|---|
| Power plant, first building | about 21 s | about 11 s | **Ours twice as fast**; half speed without power since step 4 |
| Bulldozer before any power | slower than its nominal 5 s | 5 s | **Ours faster**; 10 s since step 4 |
| GLA Worker, nominally 3 s | 6 s each, five in a row | 3 s | **Ours twice as fast**; 6 s since step 4 |
| Supply Center | about 16 s | 10-12 s | Ours faster; not explained, perhaps the bulldozer's drive or power |
| War Factory | 15 s | 15 s | Equal |
| Crusader / Aegis | 10 s, then 3.25 s for the door (read) | 10 s | Ours faster; with the door since step 4 |
| First three tanks out | about 3:20 | about 2:48 | Ours earlier, though I did not play both the same way |
| Tanks killing Red Guards | about 40 s a squad | 35-51 s (bench: 3 Aegis v 4) | Equal |
| Three tanks killing a Barracks | about 21 s | 11 s (bench, already in range) | Unclear; the figures match, so the original's may include driving up |
| Aegis against Warlord, alone | not measured | 13 s, the Aegis wins | - |

**Why the opening differs (read).** With no power plant and nothing drawing power, the original counts
the supply ratio as 0, not 1 (`Energy::getEnergySupplyRatio`), and builds at its slowest, half speed. Ours said
"supply covers demand" and built at full speed. The GLA has no exception in the code or the data, and the Workers
timed above confirm it: it builds and trains at half speed all game. Ours does the same since step 4.

## 4. Map textures and artifacts

**Since fixed** (for all official maps): ground colours by terrain type, asphalt and the other road types at
their real widths, the railway, frosted grass and fallen leaves, the scorch blotches, rock with cracks and
ledges on cliffs, a texture for each kind of ground, town and freight yard buildings by what each is on the
map, at its size and turned as it stands there, under snow on winter maps, the train on curved track, the roads with round corners, trees of the original's sizes, the map's own land outside it, a soft edge of sight, black
unexplored ground, and snow on the players' buildings in winter. The table below is what was seen before. Still open: large rock formations.

All on Alpine Assault. Places are given on our map view, with the EU base at the top.

| Where | Original | Ours | Cause (read) |
|---|---|---|---|
| Everywhere | Dark green grass with visible blades | Yellow-brown sand | `terrain.rs` `color`: "grass" is mixed from ochre and dirt, measured on the 2013 alpha's savanna. Every imported map gets that palette, whatever its climate |
| Roads through the town and past both bases | Grey asphalt with a centre line and kerbs | Broad sandy tracks | All road types are drawn as one dirt road (`Layout::from_sim`). This map has 58 pieces of asphalt, 166 of dirt, 12 of gravel, 9 of pavement |
| Railway round the hills and through the middle | Rails, sleepers, level crossings, tunnels, a train | **More dirt road** | A bug: `TrainTrack` (147 pieces) matches the word "track" in the same list. It is also why the map looks crossed by far too many roads |
| Tree-covered hills left and right | Grass with thin, patchy frost | Smooth pure white blobs with soft edges | `GrassLargeType1Snow` contains "snow", so it becomes full snow (`Ground::of`) |
| Cliffs, all hillsides and the ramps | Purple-grey rock with cracks and strata | Smooth dark brown dunes; shaded parts go black | One flat rock colour per vertex, with no rock texture and no cliff mapping |
| Under the autumn trees | Red-brown fallen leaves | The same sand | The "Leaves" grass types are not told apart |
| Ground close up | A texture with its own character for each type | One repeating speckle on all ground; blurred colour steps | Colours sit on a 3-unit grid, one detail texture serves everything, and the original's blend layers are not read |
| Freight yard in the middle | Red loading crane, containers, huts, walls, paved yard | Scattered shanties and a few houses | Buildings a squad can enter become one of our three house types; crane, train and tunnels have no model |
| Town | German town houses, pubs, a school, a petrol station | Tin shanties, as in a desert village | As above: the house type ignores the map's setting |
| Trees | Large, bright yellow and orange, seen from afar | About half as tall beside the buildings, dark red, easily lost | Own size and colours in `terrain/plants.rs` |
| All over open ground | Clean, apart from battle damage | Black blotches like old craters, and wrecks | Our own scorch marks and litter, made for the savanna and laid on every map |
| Outside the map | Never seen | A wide empty brown skirt with a straight cut edge and a ring of boulders | The 120-unit apron and ridge |
| Edge of sight | Soft; unexplored ground is black | Steps and straight edges; unexplored ground still shows faintly | Fog drawn on a 3-unit sheet at 88 % darkness |
| Screen corners | Evenly lit | Darkened a lot, so units near the edge are hard to see | The deliberate "spotlight" look in `docs/STYLE.md` |

Some of this was chosen: `docs/STYLE.md` asks for warm savanna and dark corners after the 2013
footage. That suits desert maps. The fault is that it is laid over alpine, winter and city maps too.

## 5. Other differences noticed

- **Building in the unknown:** ours lets you place a building on ground you have not explored, and the
  red outline gives away what is hidden there. The original refuses.
- **New building sites** gave sight at once in ours. **Fixed.**
- **Minimap:** the original takes orders on it; ours only moves the camera. That is deliberate (`input.rs`).
- **Range in the tooltip:** the Aegis tank says 38 where the figure is 150, so a player cannot compare
  it with anything.
- **Better in ours:** tooltips, game speed and pause, collector count, `+600` over the Supply Center,
  and a wider screen.

## 6. Suggested order

For the maps everything is done but the large rock formations. For the rules see the end of section 7. For the look:
contrast and side colour at the default zoom, darker chimney smoke, a proper supply yard, and a visible load under
the collector.

## 7. The rules, read against the original's source

Read on 26 December 2026 in `vendor/superhackers/GeneralsGameCode`, which says where its fixes depart from
retail, with the 1.04 data. `vendor/ports/GeneralsX` is the same code made to run on Linux and macOS and adds
nothing to the rules. We read how a rule works and write our own; no code is copied. Everything here is **read**
on both sides unless it says otherwise; what has been changed since is marked. Distances are the original's.

### Missing

| What | Original | Ours |
|---|---|---|
| GLA holes | A destroyed GLA building leaves a hole of 500 hit points; after 20 s a free worker rebuilds it | The building is gone |
| Salvage | A vehicle killed by a GLA salvager leaves a crate: up to two better weapons or armour, else a 25% chance of a rank, else $25-75 | None |
| Retaliation | Hit within 200, a human player's idle units within 120 strike back and return | **Done**, without the option to turn it off |
| Poison | Goes on for 3 s after each touch, the same damage every 0.1 s, on infantry; healing stops it | Only while in the cloud, once a second |
| Fire | The Inferno Cannon's shells leave burning ground, three close together a firestorm; what is flamed burns on | None of it |
| Garrison | +33% range, +25% damage | **Done.** Houses, bunkers, the GLA's Tech Lab and the Air Transport; vehicles give nothing there either |
| EU Harvester | Carries eight, drops men by rope | Supplies only |
| EU Sniper | Hidden while still, even shooting; detects at 200 | Neither |

### Different, and it shows

| What | Original | Ours |
|---|---|---|
| Idle and attack-moving units | A human's take only targets already in range and don't follow; the computer's look further | **Done.** The computer's still look 60 beyond their range |
| Ordinary buildings | A human's units leave them alone unless told | **Done**, and turrets, bunkers and the men in a vehicle can be told; only the Rocket Site takes them by itself. A guard spares nothing |
| Artillery | Never fires on its own when idle | **Done**, with the Shadow Tank, the Combat Cycle and planes in the air |
| Hidden units | Rebel, Commando, Agent and Sentry Drone hold their fire while hidden | **Done** |
| Buildings in the line of fire | Block direct shots | Only terrain does |
| Fog | Closes 5 s after the last look | At once |
| Badly damaged units (below 35%) | Slower: riflemen 20 to 10, Humvee 60 to 30, Crusader 30 to 25; most of China's tanks aren't | **Done.** A group goes at the pace of its members when whole; who is damaged falls behind |
| Starting and stopping | Overlord, bulldozers, Nuke Cannon, helicopters take their time, and tracks turn before they drive | **Done**, but for the Overlord's quicker start with nuclear tanks |
| Groups | Each at its own pace, unless in formation | All at the slowest one's |
| Who is inside when it dies | Nothing for houses, bunker and palace, 10% for four carriers, 50% for the Internet Center, death in the rest | Death everywhere but tunnels and the Battle Bus |
| Emptying a garrison | A flash bang kills up to ten, flame and toxin shots two each; bunkers are proof; below 35% a house throws its men out | A flash bang kills one, the others none; bunkers can be emptied |
| Veterans | From elite on 10 hit points a second, after 5 s of peace | **Done** |
| Empty houses | Can be shot down | Can't be harmed |

### Economy

| What | Original | Ours |
|---|---|---|
| A collector's trip, 300 and 600 to the dock | Chinook 24 and 28 s, truck 21 and 36, worker 20 and 44 (modelled from the locomotors, within 2 s; fits the 28 s measured) | **Done:** 24 and 28, 21 and 36, 20 and 45 (measured in the sim). Before: 15.6, 14.1 and 20.5 at 300 |
| How many a dock serves | One while it loads; the maps have 575 docks and not one of the yards that keep others waiting until it has left | The same, and loading takes one box longer than it did |
| Factory doors | Open before the unit is there, and the next one waits: 3.25 s, China 4, GLA 2 | **Done** in the rules; our models don't show them |
| A building site | Starts at one hit point and gains as it is built | **Done.** Nor does anybody learn from knocking one down |
| Building without a power plant | Half speed, the GLA all game (measured) | **Done** |
| Selling | About 6 s, the money at the end | **Done:** it can be shot down meanwhile, and then pays nothing |
| Idle bulldozers | Repair what is damaged within 150 after 5 s | Wait for an order |
| Collectors whose yard is empty | Look within 700, then go home | Cross the whole map |
| Placing a building | Only in sight, on level ground, clear of enemies | Anywhere free, seen or not |

### The computer opponent

The original's is a set of scripts, which we read from the game's own file.

| What | Original | Ours |
|---|---|---|
| Easy's attacks | A signal at about 7:00 and then every 210 s, with small teams of fixed make-up | **Done**, the same in a skirmish. Missions keep the old waves |
| Hard's money | Given $10,000 at about 0:40 and 3:10, $15,000 at 6:30, $20,000 at 12:20 (the GLA less at first) | None |
| Normal and Hard | Attack from about 3:00 every 90 s, or as soon as a first team stands; never weigh the odds | Gather one army until it is half as strong again as what they have seen |
| Ways in | Middle, flank and back, by team | One line to the nearest building |
| Harassing | Hard sends teams after supply trucks | None |
| Sight | Sees everything | Only what it has scouted |
| Powers on Easy | Superweapons only | **Done** |
| Easy's handicap | None in a skirmish; 80% rate of fire and 150% health for the player only in the campaign | **Done**, removed |

It explains what was measured before step 2: our Easy ended an idle player in one push, theirs probes.

### Suggested order

Each step is its own change, with the AI surveys run again after it.

1. **Done. Plain figures and flags:** sight from 1.04, the Spy Drone's hit points, artillery and hidden units that hold their fire, damaged
   speeds, the garrison bonus, veterans' healing, sites that start weak.
2. **Done. Easy:** small attacks at the original's times, no generals' powers, no handicap, and its buildings by the
   original's clock: a turret at 3:20, technology at 13:20, a superweapon at an hour. Its teams are in `opponent.toml`.
   Two differences are left: ours replaces each loss at once where the original waits until the whole team is dead,
   and ours has to find the enemy first. China's two Hackers are left out.
3. **Done. How units behave:** a person's units take only targets in range and in view, leave plain buildings alone
   until told, and strike back together (`avenge.rs`). The computer's are as they were, but for one thing: turrets and
   houses with riflemen in them now count as much to them as units do.
4. **Done. Economy:** acceleration (`pace.rs`), the collector's whole trip, doors, selling (`sale.rs`), and half speed
   without power, timed in the original first. Left in the table above: idle bulldozers, collectors whose dock is
   empty, and where a building may be placed. The GLA's computer now wins four games in five,
   as only the other sides' trips were too short ("Balance" in [ZERO_HOUR.md](ZERO_HOUR.md)).
5. **The GLA:** holes, then salvage.
6. **Garrisons, poison and fire.**
7. **Normal and Hard:** money, waves and ways in.
