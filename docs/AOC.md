# The AntiOrcCoalition: plan

The fourth side. **All steps of section 8 are built.** It is in the menus with three generals, in the
challenge and the campaign, with an AI that plays it on land and water.

Every figure is that of the Zero Hour unit named beside it, under our names (`ZERO_HOUR.md`). **Ours**
marks what has no such source; those are first guesses for the prototype to settle.

**How it plays:** cheap, long-reaching and sneaky, thin-skinned. It wins by trading drones for tanks. It
loses when its operators are found, when the enemy has massed fire against aircraft, and when it has
built nothing but drones and the link goes.

## 1. New rules

Eight, the first of which carries most of the side.

### 1.1 Things sent (`Weapon::sends`)

A shot that is an entity of its own: it flies to its target, can be shot down on the way, and does the
weapon's harm where it arrives. The Gamer's drones, the Special Delivery's, the Beekeeper's bees, the
Budget Cruise's missile and both volleys (1.6) are this one rule.

- Firing spawns the def beside the shooter, or its carrier, with a new order `Strike { target, at, by }`.
- It flies straight at the target at its own speed. Once the target is dead or out of its side's sight, it
  goes on to where that was last seen and goes off there. It doesn't look for another.
- On arrival it deals the weapon's damage to that target, with the weapon's splash. Shot down, it does **nothing**.
- Kills and experience are the shooter's. It can't be selected or ordered, sees nothing for its player, and
  counts neither as a unit built or lost nor as army strength.
- How many are out at once is the weapon's `clip`: that is the cap per operator.
- Weapons against the air hit it like any aircraft. Lasers against missiles (`guard`) shoot it down as well.
- Why not the EU's drones (`AbilityKind::Drone`, `Order::Escort`): those follow one vehicle, die with it and
  can't be sent at anything.

### 1.2 Jamming

The APA Shadow Tank also fires at drones: its beam becomes `targets = "both"`, and a new armour table for
the AOC's drones takes `subdual_vehicle`. Aircraft have 0% of it, so nothing else in the air is affected.

- A thing sent that has taken its hit points in interference **falls**. The Babushka and the Swatter hang
  still until it wears off, as a vehicle stands still.
- **Watch out:** the EU's Battle, Scout and Hellfire Drones use a tank's armour table, which takes interference in full. They
  need one without it, or the Shadow Tank would start shooting at them, which wasn't agreed.
- The APA's Pulse Bomb already brings down whatever is in the air. It needs nothing.
- *Fibre Optics* (research) makes the Gamer's drones and the Special Delivery's proof against jamming and outages, for a
  range of 250 in place of 300. A drone sent before the research stays as it was.

### 1.3 Outages ("Skylink")

An agreed exception to Zero Hour's figures. All of it is ours.

| | |
|---|---|
| First one | not before 5:00 |
| Between two | 2:30 to 4:30, drawn from the simulation's own generator |
| Warning | 8 s, to every player |
| Length | 12 s |
| Hits | Gamers and Special Deliveries (no launch), their drones, Babushkas and Swatters (they hang still, and can be shot) |
| Spares | fibre optics, the Beekeeper, the Doorstop, everything with a warhead or a trigger |

- One timetable for the match, the same for every AOC player. Without one nothing is drawn, so matches
  between the other sides stay as they are, tick for tick.
- On a def: `linked = true`. In the world: when the next one starts and ends, in the state hash.
- Setting **Outages: on/off** in the skirmish and network lobby, on by default. It goes into `MatchSetup`,
  so into replays and the network's handshake.
- The AI is told no more than a player: from the warning on it starts no attack that leans on drones, and an
  enemy AI may attack early.
- HUD: a banner and a countdown for everybody, a struck-through dish over units that are cut off.

### 1.4 Bugging (`Act::Bug`)

The Nosy Neighbour, 5 s at a building: her player sees what it sees for 120 s (ours). Selling or destroying it
ends that. `fog::Extra::spots` does the seeing; new is who has bugged a building and until when. Its owner is shown nothing;
a detector near it that belongs to its owner finds the bug and ends it. Her player sees a ring round the building.

### 1.5 Towing (`Act::Tow`)

The Tractor, 5 s at a vehicle without a crew: it is its player's. Unlike `Hijack`, the Tractor stays and enemies' manned
vehicles are safe. Today only infantry can take an empty vehicle.

On its own that would hardly ever come up, since **nothing in the side empties a vehicle**. So the Beekeeper gets
the GLA Agent's *Kill Vehicle Crew* (225, every 30 s): bees in the hatch, the crew gets out, the Tractor hooks on.

### 1.6 Volleys (`PowerKind::Volley`)

`count` things sent (1.1), `every` so often, at spots within `spread`, from the building that launches them or
the map's edge, or (Cobweb) from the air over the spot, each at an enemy there. The powers that exist can't do it: shells can't be shot down, and planes drop their load and fly on.

### 1.7 Small ones

- **Ramming.** A suicidal weapon does its harm by the unit's blast, and blasts never reach aircraft. The Swatter
  needs a hit on what it runs into (`rams = true`).
- **Laying mines.** A `lay` ability for the Babushka; the mines are the APA's (`Mine`).
- **Nobody inside.** `robot = true` for the Doorstop and the Dry-Dock Torpedo: no hijacking, no killing the crew.
  The EU Sentry Drone has the same gap today; whether to close it there is a question for the balance work.

### 1.8 Boats (`sea.rs`)

- **Where.** `floats = true` moves on a chart of its own: water a unit on foot can't wade, joined up, bridges passed under.
  Ground units don't go there. A map without water has no chart, and nothing here costs it anything.
- **The ramp** (`shore = true`) stands where the edge of such water is within 48 of its own (ours), and turns to face it.
  On a dry map it isn't offered, and neither is the Torpedo Run.
- **The land side is as strong without them:** of 83 official skirmish maps 36 are dry, 47 have some water, and in about 18
  one body of water joins two or more bases. Starts are mostly 80 to 110 from water.
- Boats sink without a wreck, and shots leave no craters on water.

## 2. Units

| Unit | Figures of | Cost | HP | What it does | Rules |
|---|---|---|---|---|---|
| Tractor | Dozer | 1000 | 250 | builds, clears mines, tows | 1.5 |
| Combine | APA Supply Truck | 600 | 300 | collects | data |
| Volunteer | Rebel | 150 | 120 | rifle; captures once researched | data |
| Can Opener | Tunnel Defender | 300 | 100 | rockets at ground and air | data |
| Gamer | Pathfinder's price, Hacker's HP | 600 | 100 | see below | 1.1 |
| Nosy Neighbour | Saboteur | 800 | 120 | hidden; bugs, sabotages, marks | 1.4 |
| Beekeeper (one) | Colonel Burton | 1500 | 200 | hidden; bees, timed charges, empties vehicles | 1.1 |
| Hand-Me-Down | Scorpion | 600 | 370 | the only tank; rocket by research | data |
| Doorstop | Sentry Drone | 800 | 300 | machine gun, detects 225; sets up to reach further | data |
| Dry-Dock Torpedo | Demo Trap's charge, Bomb Truck's HP | 400 | 220 | drives into something: 600 | data |
| Special Delivery | Bomb Truck | 1200 | 220 | see below | 1.1 |
| Budget Cruise | Tomahawk, Inferno Cannon's price | 900 | 180 | 150 at 350; its missile can be shot down | 1.1 |
| The Loaner | Nuke Cannon, without the fallout | 1600 | 240 | sets up; 400 at 350, not under 150; shells nobody stops | data |
| Babushka | Comanche | 1500 | 220 | four bombs, 15 s to refill; eight mines within 40, every 60 s (ours) | 1.7 |
| Swatter | Terrorist's price, Raptor's missile | 200 | 40 (ours) | rams one aircraft or drone: 100 | 1.7 |

| Bathtub | PT Boat's gun, Quad Cannon's price, Raptor's missiles | 700 | 300 | boat; 30 every half second at 120, two missiles at aircraft within 320; speed 60 (ours) | 1.8 |
| Rubber Duck | Dry-Dock Torpedo's charge and price | 400 | 100 | boat, hidden; 600 to the one thing it runs into, from 40 away (ours) | 1.8 |

Only this side has boats. The **APA Flagship** is a target in missions alone: Zero Hour's Battleship's guns, 6000 HP and 340 of reach (ours).

**Gamer.** Hidden while standing still. Two drones of 100 (the Stealth Fighter's load), then 8 s; range 300 (Rocket Buggy). A drone
has 40 HP (ours), so **one rocket brings it down**. He *sees* only 150: beyond that somebody else
has to look. That gives the Neighbour, the Doorstop and a bugged building their point, and keeps him from sniping alone.

**Nosy Neighbour.** Her "weapon" is the Assault APC's designator: whoever is marked draws faster fire from all. Pointing doesn't give her away (ours).

**Special Delivery.** Passes for an enemy's vehicle (the Bomb Truck's *Disguise*), then lets six drones go in 3 s and shows itself; in disguise it holds its fire until told whom to attack;
a minute to restock (ours). It also **carries five soldiers**, for the side has no transport otherwise (section 5). Seen by its own
side the roof is open; the disguise makes a closed model needless.

**Doorstop.** "Strongest when it holds" is the existing `deploy`: 3 s to set up, then range 200 in place of 150 (ours).

**Beekeeper.** Four bees of 30 (ours) at 200, proof against outages, jamming and point defences: he talks to them himself.

## 3. Buildings

| Building | Figures of | Cost | HP | Power | Makes or does |
|---|---|---|---|---|---|
| Dugout | Command Center | 2000 | 5000 | 0 | Tractor; powers |
| Generator | two fifths of the USA's plant | 320 | 320 | +2 | many small ones, hard to put out all at once |
| Post Office | China's Supply Center | 1500 | 2000 | -1 | Combine, the first one free |
| Internet Cafe | China's Barracks | 500 | 1000 | 0 | the five soldiers |
| Garage | War Factory | 2000 | 2000 | -1 | Hand-Me-Down, Doorstop, Torpedo, Special Delivery, Budget Cruise, Loaner |
| Drone Meadow | Airfield | 1000 | 1500 | -1 | Babushka, Swatter; no stands or runway |
| Boat Ramp | Airfield | 1000 | 1500 | -1 | Bathtub, Rubber Duck; by the water, after the Garage |
| Think Shed | Propaganda Center | 2000 | 1000 | -2 | research |
| Crowdfunder | Black Market | 2500 | 1000 | 0 | $20 every 2 s |
| Pitchfork | Patriot, as Prism's laser | 1000 | 1000 | -5 | laser at **ground and air**, 225 and 350 |
| Eavesdropper | Speaker Tower's price, Listening Outpost's ear | 500 | 300 | -1 | detects within 300 |
| Flamingo Pond | Scud Storm | 5000 | 4000 | -10 | the superweapon |

Their ground follows the rule of the others' (`buildings.toml`): Zero Hour's box, but never less than our model covers; the Dugout,
Cafe and Garage keep their exits free. The Ramp always faces the water, however it is turned.

Order: Generator -> Post Office -> Garage or Meadow -> Think Shed -> Crowdfunder, Pond, and the Loaner, Budget Cruise, Special Delivery, Beekeeper.
Cafe from the start; Gamer and Neighbour need the Garage. Pitchfork needs a Generator.
The Tractor's menu has 12 buildings of 12 places, 11 on a dry map.

## 4. Research and points

| Research | Where | Effect | Model |
|---|---|---|---|
| Capture Building | Cafe | Volunteers capture | every side's |
| Fibre Optics | Think Shed | 1.2 | ours |
| Cope Cages | Garage | tanks and trucks take less from missiles | another armour table |
| Duct Tape | Garage | vehicles mend themselves | Junk Repair |
| Turret on Backwards | Garage | the Hand-Me-Down's rocket | Scorpion Rocket |
| Night Shift | Meadow | Babushkas hidden until they drop | `stealth_by` |
| Armour-piercing Memes | Think Shed | small arms +25% | AP Bullets |
| Bigger Batteries | Think Shed | the drones' damage +25% | AP Rockets |

| Rank | Science | Brings |
|---|---|---|
| 1 | Basic Training | Volunteers and Can Openers come out as veterans |
| 1 | Neighbourhood Watch | a spy drone (the USA's) |
| 1 | Swarm Practice | Gamers come out as veterans |
| 3 | The Loaner | the unit, as China's Nuke Cannon needs one |
| 3 | Attack 'Ems 1-3 | volley of 1, 2, 3 missiles; the Missile Strike's damage in all and its 240 s |
| 3 | Torpedo Run | three Ducks up the nearest water at a bridge or what stands by it, each 600; 240 s |
| 3 | Loot Points 1-3 | 5, 10, 20% of what a kill cost (Cash Bounty) |
| 3 | Emergency Repair 1-3 | every side's |
| 5 | Cobweb | eight drones appear over a spot, even deep in enemy land, and go for what is there (`ambush`) |

**The Flamboyance** (Pond, 5:00): eight missiles of 500, one every half second, within 120 of the spot. No poison, and each can be shot
down (60 HP, ours; with 150 nothing ever was). Measured on a base of six buildings and six tanks: 95% of a Scud Storm's harm with no
defence; three Rocket Turrets stop two of the eight, more turrets no more than that. Point defences leave it and the Attack 'Ems alone:
they are too big. The Budget Cruise's missile (40 HP, ours) they do stop.

**Cobweb:** eight drones of 250 within 100 of the spot, every 300 s (ours), each at what the fewest are after.

That is six powers of the nine a side may have; Open Secret has seven.

### 4.1 The generals

Ours, each after the bargain of one of Zero Hour's (`generals.toml`):

| | After | Own versions | What else | Does without |
|---|---|---|---|---|
| **Hive Mind**: drones | Air Force | Pro Gamer (three drones at once), Great-Babushka (six bombs) | *Endless Fibre* takes no reach; Cobweb of twelve; Meadow, Swatter and Special Delivery a fifth cheaper | Hand-Me-Down, Loaner |
| **Long Shot**: deep strikes | Superweapon | Two-for-One Cruise (two missiles), Paddling Pool (half the price, back in 3:45) | Attack 'Ems from rank 1; tanks and Doorstops dearer | Babushka, Torpedo |
| **Open Secret**: spies | Stealth | Passer-By (hidden), Garden Gnome (a hidden Eavesdropper) | *Nobody Home* hides the units in one place for good; Doorstops and Babushkas hidden; the Neighbour for 600 without a Garage | Loaner, Torpedo |

Hard against each of the four sides without a general, both starts of 32 maps, 256 matches each (won-lost, the rest
undecided): Hive Mind 120-97, Long Shot 109-102, Open Secret 115-96, with Zero Hour's sight and waiting artillery; before those
116-111, 114-108 and 129-97. Eight maps are too few to tell: on those alone they went from
35-22, 27-27, 31-26 to 35-24, 28-23, 38-19 as `main`'s houses and building ground came in. Without
the Budget Cruise as well, Open Secret once won 15 of those and lost 40.

## 5. What was missing

Found by holding the approved list against what the other three sides can do.

| Gap | Others have | Settled here by |
|---|---|---|
| **Nothing holds a base against tanks**: the Pitchfork was meant for drones only | Patriot, Fire Base, Gatling, Bunker, Tunnel | it fires at the ground too |
| **No transport** | APC, Troop Carrier, Helix, Battle Bus, tunnels | Special Delivery carries five |
| **Towing has nothing to tow** | - | the Beekeeper empties vehicles |
| **A collector** | all | Combine (made) |
| No mobile detector | Sentry Drone, Listening Post, Radar Van | Doorstop, 225 |
| No upgrades, one science | about ten each | section 4 |
| Swatter can't hurt aircraft by the rules as they are | - | 1.7 |
| Shadow Tank would fire at the EU's drones | - | a table of their own |
| Jets | EU, APA | none on purpose, like the GLA; Swatter and Pitchfork instead |

**Still to make**
- *Models (2):* an FPV drone with its spool of fibre, and a building site in the side's
  own style (`sculpt/site.rs`). **Done** (step 5). All 29 have to be held against the sizes of the balance work: vehicles are now drawn to their `hull`.
- *Voices:* 15 units with four occasions each, and an announcer (`voice/lines.toml`); a test fails for any unit without. **Every
  AOC voice, the announcer's too, speaks English with a Ukrainian accent**, each unit in a voice of its own. The accent is how they
  sound, never the joke: lines are written in good English. **Done**, all 157 lines (`voice/lines.toml`). Chosen by ear from samples: VoxCPM2, continuing from a clip of genuine Ukrainian speech (Piper's `uk_UA-ukrainian_tts-medium`, CC0
  recordings, three speakers whose voices Chatterbox then turned into sixteen). Not from VoxCPM2's own Ukrainian, which a speech
  recogniser takes for Russian.
- *Client:* wherever the three sides are listed: names, colour and emblem, portrait, materials and roofs, music, lobby, menu,
  command line. About 20 files; the compiler finds most, not the lists.
- *Effects and sound:* propellers, a drone's dive, jamming, the outage, the laser, the volley. **Done** (step 5).
- *Text:* tooltips for five new abilities: **done** (step 5). The generals' page is theirs (step 6).

**Outside the match**
- Replay and network format: a fourth side and the outage setting, so a new `SIM_VERSION` and `PROTOCOL`. Old replays no longer play.
- Co-op waves take the first side nobody plays. With three defenders that is now the AOC; its waves
  must not be made of Swatters and Torpedoes alone.
- Challenge and campaign: **done** (step 6). The training stays the EU's.

## 6. The AI

Most of it works from the figures: a weapon that `sends` has damage and range, so the AI rates and uses it. What it had to learn, as planned;
what became of it is in section 8, step 4:

1. Gamers stay behind the army and out of sight, near something that sees for them.
2. Swatters are built only against what flies, and kept at home until it comes.
3. Torpedoes go at buildings and slow tanks, the Special Delivery at harvesters and artillery. *(The vans march with the army, in
   disguise; raids of their own aren't built.)*
4. The Neighbour bugs the tech lab or war factory; the Tractor fetches empty vehicles nearby.
5. Outages (1.3); volleys at the dearest cluster.
6. **The other three** against drones: count them as aircraft when arming (`Ai::known` remembers units, and things sent are none), and
   shoot the operator, not the drones.

## 7. Risks

1. **EU early.** It has nothing cheap and mobile that fires fast at aircraft: Rocket Troopers, the Rocket Turret, later the Assault APC. If it can't cope,
   the AOC's drones get weaker, slower or fewer, not the EU stronger.
2. **Numbers.** 30 Gamers and a few trucks put up to a hundred more entities in the air. Measured: a tick with 200 up takes
   0.6 ms at worst, of the 33 there are.
3. **Fun of outages.** 12 s of helplessness is long if it comes mid-attack. Length and gap are the first figures to turn.
4. **Balance runs** double: six pairings instead of three.
5. The Zero Hour rule bends in few places, each marked *ours* above.

## 8. Order of work

Each step ends with all tests green and something to play.

0. **Done.** Balance merged; this branch brought up to it; models checked against the new sizes; `shade.bin` baked.
1. **Done. The side exists:** fourth faction in simulation, replay, network and client; section 3 and the units that are data alone.
   Hidden from the menus until step 4.
2. **Built. Prototype:** things sent, Gamer, jamming, Fibre Optics, outages. Tests: a drone shot down does nothing; a jammed one falls, a fibre one doesn't;
   an outage repeats exactly from a replay. Then AI matches against all three sides. **Stop here and decide whether it is fun.**
   First matches, 36 Hard against Hard on three maps (`ai_balance.rs`, `drones`): 8 won, 27 lost, 1 open. Four drones in
   five arrive and do about a third of the side's harm; at most 16 are up at once.
3. **Built. The rest of sections 1 to 4**, with tests of each rule (`aoc.rs`, `support_powers.rs`). The Hard AI builds nearly all of it as it
   is and fires the volleys; it has no use yet for the Swatter, the Neighbour, towing, mines and the disguise. The same 36 matches now: 17 won, 18 lost,
   1 open (EU 5-6-1, APA 8-4, GLA 4-8); things sent do about half of the harm.
4. **Done. AI for both ends, balance over six pairings, and into the menus.**
   *The AI* (`ai/roles.rs`): Gamers and Budget Cruises step back behind their line; Swatters wait at home for aircraft; Torpedoes
   go with the army at the dearest thing near; the Neighbour bugs labs and factories nobody guards; Tractors fetch empty vehicles;
   vans go in disguise; Babushkas drop mines where they fight; an Eavesdropper covers the base, as the Pitchfork finds nobody who
   hides. Word of an outage holds back an army of drones, and brings on their enemy's sooner. The APA builds a Shadow Tank for
   every four drones it sees. Dropped, as only the GLA won more by it: arming against each drone on top of who sends them.
   *Balance* (`ai_balance.rs`, `balance`, both starts of all 33 two-player maps, won-lost, the rest undecided); no figure was changed for it:

   | | AOC-EU | AOC-APA | AOC-GLA | AOC in all |
   |---|---|---|---|---|
   | Hard | 30-28 | 39-24 | 33-29 | 55% |
   | Normal | 27-31 | 36-25 | 31-28 | 52% |

   In the same matches the GLA won 58% (Hard), the EU 46%, the APA 39%. Since Zero Hour's sight and waiting artillery
   came in: 25-35, 36-22, 27-30 (Hard, 50%) and 28-30, 36-22, 27-31 (Normal, 52%).
   *Menus:* the side is in every list, plays co-op's waves when nobody else does, and brings the setting **Skylink outages** to the
   skirmish page and the lobby.
   The two-on-two that never ended now does, and so do all 32 tried; in one-on-ones 15 of 198 of the side's Hard matches are
   still open after 30 minutes, 14 of 198 among the others.
5. **Done. Effects, music, texts;** the simulation is untouched.
   *Seen* (`fx.rs`, `view.rs`): drones lean into their flight and trail a thread once wired, missiles trail smoke, the
   Flamboyance's pink; a jammed drone crackles, wobbles and drops in sparks; the Pitchfork fires a beam from its tines; whoever an
   outage cuts off carries a red struck-out dish. The side builds with a grain auger for a crane, behind a sign with the struck orc.
   *Heard* (`audio/engines.rs`, `sound/sounds.toml`): drones, bees, the dive, the static of a lost link. Chosen by measurement, not yet by ear.
   *Music* (`music.rs`): a calm piece for bandura and flute, and for the fight our own arrangement of Leontovych's "Shchedryk" (1916, public domain).
   In a browser the YouTube player rests while one plays the side, as the original has no pieces for it.
   *Texts* (`tooltip.rs`): what a weapon sends, its hit points and how many at once; what needs the Skylink.
6. **Done. Boats, Torpedo Run, the harbour mission, three generals.**
   *Boats:* section 1.8. The AI (`ai/navy.rs`) builds a ramp where the enemy has something by the water or boats afloat, keeps up to three
   of each, sends Ducks at the dearest thing and Bathtubs in pairs; soldiers at home that can reach a boat go to the bank. On Easy it builds none.
   It changes hardly any match: with boats AOC-APA 37-23, AOC-EU 29-31, AOC-GLA 33-27 (Hard, all 33 two-player maps), without 37-23, 28-31, 33-27.
   Since the houses of imported maps have real walls (merged 26 December 2026): AOC-APA 41-17, AOC-EU 22-40, AOC-GLA 32-29. Since buildings
   take boxes and keep their exits free as well: 34-28, 26-34, 35-28, so the AOC wins 51%, the EU 56%, the APA 45%, the GLA 44%.
   *Bath Night*, the ninth mission: sink the APA's flagship and burn the depot on its quay before she sails at 8:00. The Normal AI wins it
   in the player's seat on every difficulty, mostly in six to nine minutes, also with somewhat more or less money (72 of 72 matches).
   *Heard:* an outboard motor, a duck that quacks as it sets off; 20 lines for the two boats in voices of their own.
   *Generals:* section 4.1, six models of their own, on the ladder of the challenge, which has eleven battles now.
