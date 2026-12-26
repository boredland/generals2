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
   match 1.04 for nearly the whole roster. What differs is **sight**, the **power rule in the
   opening**, and probably **income**.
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
- **EU Spy Drone: 200 hit points against 100**. This one looks like a real difference

### Sight is wrong for most units

We work sight out from weapon range (`crates/g2-sim/src/fog.rs`, `sight`) or use one value for all
buildings. The original gives each its own `ShroudClearingRange`. In the original's distance units,
without our added unit radius:

| Sees too little | Ours | 1.04 | | Sees too much | Ours | 1.04 |
|---|---|---|---|---|---|---|
| EU Recon Trooper | 250 | 400 | | EU Howitzer | 500 | 200 |
| EU Commando | 275 | 500 | | GLA Rocket Artillery | 500 | 300 |
| EU Harvester | 300 | 600 | | GLA Rocket Buggy | 450 | 300 |
| EU Longbow | 350 | 600 | | APA Thunderfist | 450 | 300 |
| EU Spy Drone | 250 | 500 | | APA Fighter | 470 | 300 |
| APA Air Transport | 265 | 600 | | APA Heavy Tank | 325 | 200 |
| Rocket infantry, all sides | 325 | 400 | | GLA Rocket Site | 600 | 400 |
| EU Tech Lab | 300 | 400 | | Most ordinary buildings | 300 | 200 |

The effect: scouting with infantry, the collector or drones is weaker than it should be, and artillery
finds its own targets, where in the original it needs a spotter.

### Income is probably too fast

- **Measured, ours:** one collector brings $600 about every 14 s.
- **Measured, original:** $1,800 in 42 s with two Chinooks, so about 28 s a trip each.
- The load is the same (8 boxes, 9.6 s to load, 2.9 s to unload). The rest of the original's trip goes on
  speeding up, braking, lining up and hovering, which ours skips.
- **Not a clean comparison:** the original's Supply Center stood roughly twice as far from the yard.
  Repeat with equal distances before changing anything.

### The computer opponent

- **Measured, ours:** against a player who does nothing, Easy China first does damage at 6:47 and has won
  by 7:44. Seeds 1, 7 and 11 gave the same match to the second, so the seed changes nothing here.
- **Seen, original:** Easy China first hit the base at about 8:55, did little and had not followed up by
  10:40. It had lost troops to two of my attacks, so this too is only a hint that ours is harsher.

## 3. Timings

| | Original | Ours | Verdict |
|---|---|---|---|
| Power plant, first building | about 21 s | about 11 s | **Ours twice as fast** |
| Bulldozer before any power | slower than its nominal 5 s | 5 s | **Ours faster** |
| Supply Center | about 16 s | 10-12 s | Ours faster; not explained, perhaps the bulldozer's drive or power |
| War Factory | 15 s | 15 s | Equal |
| Crusader / Aegis | 10 s | 10 s | Equal |
| First three tanks out | about 3:20 | about 2:48 | Ours earlier, though I did not play both the same way |
| Tanks killing Red Guards | about 40 s a squad | 35-51 s (bench: 3 Aegis v 4) | Equal |
| Three tanks killing a Barracks | about 21 s | 11 s (bench, already in range) | Unclear; the figures match, so the original's may include driving up |
| Aegis against Warlord, alone | not measured | 13 s, the Aegis wins | - |

**Why the opening differs (read).** With no power plant and nothing drawing power, the original counts
the supply ratio as 0, not 1 (`Energy::getEnergySupplyRatio`), and builds at its slowest, half speed. Ours says
"supply covers demand" and builds at full speed (`crates/g2-sim/src/world.rs`, `build_speed`). It is
a small change, and it slows down every EU and APA opening. **Open question:** as written, EA's formula
(`ThingTemplate::calcTimeToBuild`) has no exception for the GLA, who never have power, so it would build
at half speed all game. Time a GLA building in the original before copying the rule.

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
- **New building sites** give sight at once in ours.
- **Minimap:** the original takes orders on it; ours only moves the camera. That is deliberate (`input.rs`).
- **Range in the tooltip:** the Aegis tank says 38 where the figure is 150, so a player cannot compare
  it with anything.
- **Better in ours:** tooltips, game speed and pause, collector count, `+600` over the Supply Center,
  and a wider screen.

## 6. Suggested order

1. Railway drawn as road, and frosted grass drawn as snow: two small name-matching fixes.
2. A ground palette by the map's climate (green, desert, winter, city), and asphalt as its own road type.
3. A rock texture for cliffs, then one detail texture for each kind of ground (both done).
4. Half-speed building before the first power plant, once the GLA's case has been timed in the original.
5. Each unit's own sight from 1.04.
6. Repeat the income measurement at equal distance, then give the collector acceleration if it holds up.
7. Contrast and side colour at the default zoom, darker chimney smoke, a proper supply yard, a visible load
   under the collector.
8. House types by climate; crane, containers and train as scenery (done).

Steps 4 to 6 change the balance, so the AI match surveys need running again after them.
