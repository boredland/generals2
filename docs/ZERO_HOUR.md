# Zero Hour's gameplay, Generals 2's look

Half Past Zero plays by Zero Hour's rules (1.04) and is set in, named after and drawn as
Generals 2. **Status: all seven steps are written**: damage, economy, every unit and building of the
three sides, aircraft, generals' powers, AI and missions, and the nine generals. The rules after the 2013
alpha that the game had before are gone. What is ours instead of Zero Hour's is listed with each step.

Decided:

- Zero Hour's rules replace the old ones. Perks and the fourteen generals went; missions and AI were
  reworked for the new units.
- The sides stay EU, APA and GLA, playing as the USA, China and the GLA, with Generals 2's names.
- The three sides come first, complete. Zero Hour's nine other generals stand on top of them, under names of our own.

## Where the figures come from

`scripts/zh-figures.py` reads prices, hit points, ranges and the like from the original 1.04 files,
which the history of `vendor/superhackers/GeneralsGamePatch2` holds. **Those files are EA's**, usable
under EA's modding guidelines (`TERMS.md` there: non-commercial, revocable), not under the GPL. So
they are read, never copied: this repository gets our own tables with single figures and `src:`
comments, and no text, names of its assets, art or sound.

The look is this game's own: every unit and building has its own model. The browser's import of the
2013 alpha is gone; a native build can still read a decoded copy, to compare.

## What the rules need

In the order they were built.

1. **Damage and weapons (done).** Damage types against armour tables (percent per type) in place of four
   armour classes with a bonus; inner and outer blast radius; clips and reloads; gatling guns that spin up;
   minimum ranges;
   veterancy as Zero Hour's (health 120, 130, 150%, damage 110, 120, 130%, rate of fire 120, 140, 160%);
   shells that scatter, more so at infantry; the wait before a shot; shells and rockets that take their time
   to arrive and do their damage only then (bullets and beams hit at once), rockets gathering speed on the way;
   turrets, and the hulls of what has none, that turn at their own rates and must be on the target to fire; and blasts that hurt their own side,
   save those that Zero Hour lets off (`spares`).
2. **Economy and tech tree (done).** What a building or unit needs before it can be built; power as
   one grid a side: short of it, building and training slow to the share supplied (50 to 80%) and
   turrets stop, and with no plant at all, as the GLA all game, they go at half speed;
   supplies in 75-credit boxes, one collector at a dock at a time and no cap on them,
   driving a road of their own with a lane out and a lane back;
   a supply center brings its first collector; $10,000, a command center and one constructor to
   start; nine queue slots; Red Guards in pairs; income from drop zones and black markets; selling
   at 50%, paid once the building is down, six seconds later; factory doors that open before what is ready comes out.
   Heavy vehicles, bulldozers, helicopters and collectors take their time to speed up and to stop.
   Only the EU's (the USA's) buildings mend themselves, 0.3% a second.
   The drop zone's crates come by a plane that can be shot down, and the APA's plants overcharge: half as
   much power again, at a cost in hit points.
3. **The roster below**, with upgrades and unit abilities: hordes, capturing buildings, drones,
   transports, stealth and detection, salvage crates, GLA holes that rebuild a building, demo traps.
   Done so far: every ground unit and every building, each with a model of its own. With the
   vehicles came beams that stop a
   vehicle or a building without harming it, point defences that shoot missiles down, a second
   weapon, marked targets that draw faster fire, fields that heal or kill around a unit, craters
   that burn on, units that hide while they stand, carriers that come manned, and a wreck that
   keeps its riders.
   The EU APC washes toxins and fallout away, the troop carrier storms a target with its men, the EU
   Railgun Tank empties a garrisoned building, the bomb truck passes for an enemy's vehicle and carries
   better bombs, the artillery changes to a toxin warhead, the radar van scans a spot, and a battle, scout
   or Hellfire drone follows an EU vehicle.
   With the agents came what is done by hand (`Act`): capturing (by riflemen too, once researched),
   disabling, stealing money and vehicles, sabotage, charges, and vehicles left without a crew,
   which any infantry may take.
   The EU Commando has a knife, the trooper flash bangs that empty a building, the terrorist makes a
   bomb of an empty car, a saboteur sets a superweapon's timer back, and what is hacked grows with rank.
   Ours: a mob is one unit whose damage falls with its numbers, and its stones and bottles are only drawn.
   With the buildings came garrisons that take one kind of unit and earn by it (the APA's network
   center), loudspeakers that mend and speed up fire, a tunnel with its own gun and crew, rocket
   defences, a bunker to build, demo traps that hide until an enemy is near, and a blast from a
   destroyed silo.
   EU rocket turrets call each other for help, a rocket site's men fall one by one and come back,
   vehicles use the tunnels, the GLA's tech lab takes men who fire from it, the network center hacks
   satellites, and the EU tech lab has its three battle plans and, for one of them, a gun.
4. **Aircraft** that take off from an airfield, fly their load and return to rearm: done, six of
   them. A plane needs a stand on an airfield to be built, goes home when its load is spent, and
   is mended and rearmed there.
   Planes roll out one behind the other, take off along the runway, land on it and roll back in; on the
   ground they are targets like any vehicle. The Longbow has its rocket pods, and the APA Air Transport
   carries men and one of three add-ons (gatling gun, loudspeakers, bunker), and drops a bomb.
5. **Generals' points and powers (done).** Five ranks a match from kills (800, 1,500, 2,500 and 5,000
   points), one point each and three at the fifth. A point buys a science: a unit, training that
   makes a unit come out a veteran, a power or a better one, a bounty on kills. All of it is in
   `powers.toml`, with the three superweapons and their timers (orbital cannon 4:00, nuclear missile
   6:00, Scud storm 5:00), which only run while the side has power enough. The planes that bring a
   power's load can be shot down before they let go of it; the orbital cannon's beam and the EU's
   gunship take a new aim while they are at work.
   Every superweapon has a timer of its own. Bombs grow with their upgrades and harm their own side too.
   The EU's satellites and the APA's network center see what Zero Hour's do, and workers clear mines.
   Ours: the EU's two satellites are abilities of its command center and tech lab, not powers, so that
   no general has more than nine powers (F1 to F9).
6. **AI, training, missions, menus and effects (done).** The AI (`g2-sim/src/ai.rs`, `ai/`) builds,
   expands, trains what works against its enemy, spends points, and uses powers, superweapons, planes and
   specialists. A training course and nine missions, which the Normal AI wins in the player's seat on
   Easy and Normal (`g2-maps/tests/campaign.rs`). The points sheet (B), powers with their timers, every side's
   superweapon counted down at the top, what a grayed button waits for, and the powers' effects.
7. **The nine other generals (done);** the AntiOrcCoalition's three are ours ([AOC.md](AOC.md)). `generals.toml` holds what each changes of their side; the
   Generals page works its text out from that. What is theirs alone has a model of its own.

   | Side | Ours | Zero Hour's | Own versions |
   |---|---|---|---|
   | EU | Zenith | Superweapon | Pulse Turret |
   | EU | Prism | Laser | Laser Tank, Laser Turret |
   | EU | Skyhammer | Air Force | Storm Fighter |
   | APA | Iron Tide | Tank | Colossus Tank |
   | APA | Ten Thousand | Infantry | Minigunner, Assault Carrier, Stronghold |
   | APA | Critical Mass | Nuke | Breeder Reactor, Fission Tank |
   | GLA | Green Wind | Toxin | Toxin Rebel, Toxin Tank |
   | GLA | Mirage | Stealth | Phantom |
   | GLA | Short Fuse | Demolition | Blast Trap |

   With them came units that draw power and hold their fire without it, units that are veterans from the
   factory, pulses that stop a vehicle, poison and fallout left on the ground by a shot, stealth and parting
   blasts that a player researches, and vehicles hacked from afar.
   Some upgrades make one general's bombs or traps better, the Pulse Turret's pulse has a width, and
   Mirage's vehicles take disguises.
   The **Challenge** (`g2-client/src/challenge.rs`) is a general of the player's choice against the eight
   others in turn, after Zero Hour's Generals' Challenge. Ladder, maps and words are ours; the opponent
   starts with $2,500 more on every rung.
8. **Orders (done).** Guard keeps units to a spot, or with a unit or building of their side: they fight
   who comes up to 40 beyond their reach of it, chase only so far, and go back. Hold position fires without a step.
   Orders given with Shift wait in line, up to 32 of them, for units and constructors alike, and the
   line shows on the ground. Every letter key can be changed. Distances, hold and the line are ours;
   guarding is after Zero Hour's.

9. **Tanks against infantry (done).** What Zero Hour's engine does for a tank and ours didn't:
   vehicles run over soldiers, all but the heroes (the Sentry Drone and the Combat Cycle don't), and the APA
   Heavy Tank over heroes and any vehicle but another of its kind as well (`CrusherLevel` over `CrushableLevel`); turrets fire while they drive; ranges count from edge to edge.
   A person's units fire only at what is in their reach, leave buildings that can't fight alone until told, and
   go together after an enemy who hits one of them from near by (`avenge.rs`).
   Units drive round parked vehicles and never shove them; where there is no way round, idle friends drive aside.
   The computer
   drives its tanks at people. Hordes: five of the APA's soldiers within 30, or five Warlords within 75, fire
   half as fast again, a quarter more with Nationalism and another with Ten Thousand's Fanaticism.
   The upgrades that better figures: Composite Armour, Drone Armour, Laser Missiles, Nationalism, Chain Guns,
   Uranium Shells, Aircraft Armour, AP Bullets, AP Rockets.
10. **The other upgrades (done).** For the EU: Advanced Training, Chemical Suits, Supply Lines, the Fox's TOW
   missile, Countermeasures, Bunker Busters, and Control Rods for each power plant. For the APA: Nuclear Tanks
   (and Isotope Stability for Critical Mass), Neutron Shells, Subliminal Messaging, mines around any building,
   Neutron Mines, and the Heavy Tank's gatling gun, loudspeakers or bunker, one of the three; Iron Tide's
   Colossus has its tower already and takes the gun beside it, Ten Thousand's Strongholds come with
   mines. For the GLA: the Scorpion's rocket, Toxin Shells, Arm the Mob, Camouflage, Fortified Structures,
   Junk Repair, Buggy Ammo, Worker Shoes, the Rebels' Booby Trap, and netting for a tunnel or rocket site.
   Ours: Chain Guns are at the tech lab and the Scorpion's rocket at the GLA's, since a building's menu has
   twelve places; what Zero Hour sells vehicle by vehicle for the Air Transport's bomb and Mirage's netting is
   researched once for all. `g2-rules/tests/upgrades.rs` checks what each of them does.
   Still missing: what Supply Lines add to oil derricks, which this game doesn't have, China's radar upgrade, and
   the GLA's fake buildings.

## Balance

Every price and figure is Zero Hour's; those of our own that once evened out the computer's games are
gone. So the sides are as far apart as its figures and this AI put them. Each against each other from both
starts of the 33 two-player maps (66 matches a pairing and level; won-lost, the rest undecided, and the first side's share of those decided):

| | APA-EU | APA-GLA | EU-GLA |
|---|---|---|---|
| Hard | 37-22, 63% | 7-53, 12% | 12-49, 20% |
| Normal | 25-30, 45% | 10-42, 19% | 15-46, 25% |

That is with Zero Hour's economy (December 2026). Over its three pairings, the AntiOrcCoalition included, the
APA wins 36% (Hard) and 28% (Normal), the EU 33 and 38%, the GLA 83 and 78%, the AntiOrcCoalition 44 and 54%.
Before that step the four stood at 40, 55, 52 and 52% (Hard), 32, 52, 66 and 47% (Normal). The trips did it: a
Worker's always took what it does in Zero Hour, while a Harvester's or a truck's was much too short. After eight
minutes on Hard the EU has now earned $25,600 where it had 35,400, the GLA 27,400 where it had 28,500.
In Zero Hour the computer is given money on Hard, the GLA less of it at first; ours isn't yet
(step 7 in [COMPARISON.md](COMPARISON.md)).

The APA used to win 18% (Hard) and 10% (Normal) against the GLA, whose Gun Trucks mowed down the soldiers its
barracks went on training. The trucks are as they were, 10 damage a shot; the AI learnt (below). Staged,
$11,200 of Warlords beat as much of Gun Trucks with two thirds of them left, Red Guards don't scratch them.
One sum of money alone can be off by 10 points either way.

The AntiOrcCoalition's three pairings are in [AOC.md](AOC.md), section 8.

Before turrets had to turn, shells to fly and hulls to keep apart, the EU won 67% (Hard) and 51% (Normal) against
the GLA, and the APA 56 and 58%.

A GLA Worker's time at a dock had to be ours from the start (it walks into Zero Hour's); 1 s to
load, after the walk up to the pile, makes its income fit.

The generals, Hard against each side without one, from both starts of eight maps (48 matches each,
won-lost, the rest undecided; a share may be off by 14 points either way):

| Zenith | Prism | Skyhammer | Iron Tide | Ten Thousand | Critical Mass | Green Wind | Mirage | Short Fuse |
|---|---|---|---|---|---|---|---|---|
| 22-23 | 18-30 | 29-16 | 30-18 | 21-19 | 24-19 | 26-17 | 11-26 | 29-15 |

Their prices are Zero Hour's as well. Mirage has no tank, and lived off enemies who sent soldiers. With
Prism it is the weakest, though it hides its base now: on 16 maps that took it from 12-79 to 21-57 when it learnt to. Tried and
dropped, as it lost more often with them: raids on the enemy's base by hidden soldiers, and more hidden
turrets. Its men are only hidden while they stand, and seldom get to a building alive.
`g2-tools generals` measures it again (`--general NAME` for one).

The AI plays differently too, whichever side it has:
- Its army counts by price, not by heads: a crowd of cheap riflemen passed for an army that could spare
  the money for a superweapon. Nor does a side facing the stronger army save for one.
- It looks for the enemy at the starts first, not at every supply pile round its own base.
- A longer reach counts for more when it picks units, by its square, but only that of the gun it would use on
  each enemy: a Gatling Tank's gun against aircraft used to make it the answer to everything on the ground.
- It remembers for some minutes what the enemy had in the field, and arms against that.
- A unit worth less than half of the best it could make waits until the next two of those are paid for:
  the barracks no longer spends the war factory's money.
- An army's size counts by price as well, so a few dear tanks attack as soon as many cheap soldiers would.
- It puts control rods in when short of power, mines and netting when rich, and fits Heavy Tanks with guns
  and loudspeakers in turn. It lays no booby traps, fills no Heavy Tank's bunker and fires no neutron shells.
- Once it can pay for a few fighters, a side whose research hides its buildings (Mirage's netting) saves for
  that before anything else it trains.
- Once somebody unseen has shot at it, it makes two of those who find what hides (Sentry Drone, Listening Post,
  Radar Van) and sends them along with whoever is furthest out. That shows up the GLA's Rebels as well, which
  helps the EU against it most. Easy does neither.
- One armed flying transport is enough; the EU and the APA used to sink their money into them.
- It keeps as many collectors for a supply center as Zero Hour's does: three, the GLA six.
- Normal builds a second war factory, too, once it has the money; a third stays Hard's.
- An army that has stopped growing attacks instead of waiting for more.
- One that has waited three minutes for an edge asks for less of one, after nine for none: two careful sides
  used to sit at home for good once the money had run out.
- It gives the word to whoever doesn't fire unasked and has an enemy in reach. Until it did, its Sunstorm never
  fired, and the APA won 5 of 64 against the GLA.
- Hard's first wave waits four minutes, as Normal's does. Normal's army is limited by
  price, and that limit grows faster the longer the match lasts, so a bigger economy pays.
- Easy plays by the original's scripts in a skirmish: a few units of fixed kinds (`opponent.toml`), sent out at
  7:00 and every three and a half minutes, no generals' powers, no second supply center. Two of them can hold each other
  off for most of an hour. In a mission it still sends waves of five, as the missions were measured with it.

Measure it again after any change to a figure or to the AI; `G2_RULES_DIR` tries figures without
building (docs/RULES.md):
`EVERY=2 cargo test --release -p g2-maps --test ai_balance balance -- --ignored --nocapture`.
`PAIR=Apa-Gla` plays one pairing only, `EXTRA=450` with that much more money to start with.
These are the AI's games. People may play the sides differently, which is what the preview is for.

## Roster

Costs in credits, times in seconds, distances in Zero Hour's units; a weapon is damage, type, range and
delay between shots. Written by `scripts/zh-figures.py roster`. "-" has no fitting model in the alpha.
The first weapon is the one a unit starts with; upgrades and secondary weapons aren't listed.

### EU (USA): units

| Ours | Zero Hour's | Cost | Time | Hit points | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|
| EU Bulldozer | Dozer | 1000 | 5 | 250 |  |  | eu_constructionunit |
| EU Harvester | Chinook | 1200 | 10 | 300 |  | EU Supply Center | eu_harvester |
| EU Recon Trooper | Ranger | 225 | 5 | 180 | 5 small arms at 100, 100 ms, 3 then 700 ms | EU Barracks | eu_riflesoldier |
| EU Rocket Trooper | MissileDefender | 300 | 5 | 100 | 40 infantry missile at 175, 1000 ms | EU Barracks | eu_rocketsoldier |
| EU Sniper | Pathfinder | 600 | 10 | 120 | 100 sniper at 300, 2000 ms | EU Barracks, a general's point | eu_elitesnipersoldier |
| EU Commando | ColonelBurton | 1500 | 20 | 200 | 40 small arms at 125, 100 ms, 3 then 500 ms | EU Barracks, EU Tech Lab | eu_commando |
| EU Fox LRV | Humvee | 700 | 10 | 240 | 10 comanche vulcan at 150, 200 ms | EU War Factory | eu_lightreconvehicle |
| EU APC | Medic | 600 | 10 | 240 | 100 hazard cleanup at 100, 40 ms, 30 then 40 ms | EU War Factory | eu_apc |
| EU Aegis Tank | Crusader | 900 | 10 | 480 | 60 armor piercing at 150, 2000 ms | EU War Factory | eu_mediumcannontank |
| EU Heavy Assault Laser | Paladin | 1100 | 12 | 500 | 60 armor piercing at 150, 2000 ms | EU War Factory, a general's point | eu_heavylasertank |
| EU Assault APC | Avenger | 2000 | 10 | 300 | 200 status at 200, 200 ms | EU War Factory | eu_apcassault |
| EU Railgun Tank | Microwave | 800 | 10 | 480 | 50 subdual building at 200, 100 ms | EU War Factory, EU Tech Lab | eu_heavyrailguntank |
| EU Howitzer | Tomahawk | 1200 | 20 | 180 | 150 explosion at 350, 1 ms, 1 then 7000 ms | EU War Factory, EU Tech Lab | eu_mediumrocketvehicle |
| EU Sentry Drone | SentryDrone | 800 | 10 | 300 |  | EU War Factory | - |
| EU Spy Drone | ScoutDrone | 100 | 5 | 100 |  |  | eu_spydrone |
| EU Longbow | Comanche | 1500 | 20 | 220 | 6 comanche vulcan at 200, 100 ms | EU Airfield | eu_lightrockethelo |
| EU Fighter | Raptor | 1400 | 20 | 160 | 100 jet missiles at 320, 150 ms, 4 then 8000 ms | EU Airfield | - |
| EU Stealth Helicopter | StealthFighter | 1600 | 25 | 120 | 100 stealthjet missiles at 220, 200 ms, 2 then 8000 ms | EU Airfield, a general's point | eu_lightstealthhelo |
| EU Bomber | Aurora | 2500 | 30 | 80 | 400 aurora bomb at 300, - ms, 1 then 5000 ms | EU Airfield, EU Tech Lab | eu_airbomber |

### EU (USA): buildings

| Ours | Zero Hour's | Cost | Time | Hit points | Power | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|---|
| EU Command Center | CommandCenter | 2000 | 45 | 5000 | 0 |  |  | es_commandcenter |
| EU Power Plant | PowerPlant | 800 | 10 | 800 | 5 |  |  | es_powerplant |
| EU Supply Center | SupplyCenter | 2000 | 10 | 2000 | -1 |  | EU Power Plant | es_supplycenter |
| EU Barracks | Barracks | 600 | 10 | 1000 | 0 |  |  | es_barracks |
| EU War Factory | WarFactory | 2000 | 15 | 2000 | -1 |  | EU Supply Center | es_warfactory |
| EU Airfield | Airfield | 1000 | 30 | 1500 | -1 |  | EU Supply Center | es_airfield |
| EU Tech Lab | StrategyCenter | 2500 | 60 | 1500 | -2 | 200 explosion at 400, 7000 ms | EU War Factory or EU Airfield | es_techstructurea |
| EU Supply Drop Zone | SupplyDropZone | 2500 | 45 | 1000 | -4 |  | EU Tech Lab | es_techstructureb |
| EU Rocket Turret | PatriotBattery | 1000 | 25 | 1000 | -3 | 30 explosion at 225, 250 ms, 4 then 2000 ms | EU Power Plant | es_basedefenserocket |
| EU Cannon Turret | FireBase | 1000 | 25 | 1000 | 0 | 75 explosion at 275, 2000 ms | EU Power Plant | es_basedefensecannon |
| EU Orbital Cannon | ParticleCannonUplink | 5000 | 60 | 4000 | -10 |  | EU Tech Lab | es_orbitalcannon |

### APA (China): units

| Ours | Zero Hour's | Cost | Time | Hit points | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|
| APA Crane | Dozer | 1000 | 5 | 250 |  |  | au_constructionunit |
| APA Harvester | SupplyTruck | 600 | 10 | 300 |  | APA Supply Center | au_harvester |
| APA Red Guard | Redguard | 300 | 10 | 120 | 15 small arms at 100, 1000 ms | APA Barracks | au_riflesoldier |
| APA Tank Hunter | TankHunter | 300 | 5 | 100 | 40 infantry missile at 175, 1000 ms | APA Barracks | au_rocketsoldier |
| APA Saboteur | Hacker | 625 | 20 | 100 |  | APA Barracks, APA Tech Lab | au_saboteur |
| APA Commando | BlackLotus | 1500 | 20 | 200 |  | APA Barracks, APA Tech Lab | au_commando |
| APA Warlord Tank | BattleMaster | 800 | 10 | 400 | 60 armor piercing at 150, 2000 ms | APA War Factory | au_mediumcannontank |
| APA Heavy Tank | Overlord | 2000 | 20 | 1100 | 80 armor piercing at 175, 300 ms, 2 then 2000 ms | APA War Factory, APA Tech Lab | au_heavycannontank |
| APA Gatling Tank | Gattling | 800 | 10 | 300 | 15 gattling at 150, 400 ms | APA War Factory | au_mediumguntank |
| APA Dragon Tank | Dragon | 800 | 10 | 280 | 10 flame at 75, 40 ms, 30 then 40 ms | APA War Factory | au_mediumflametank |
| APA Shadow Tank | ECM | 800 | 10 | 300 | 24 subdual vehicle at 200, 100 ms | APA War Factory, APA Tech Lab | au_mediumstealthtank |
| APA Troop Carrier | TroopCrawler | 1400 | 15 | 240 | 1e-05 deploy at 175, 1000 ms | APA War Factory | au_lightreconvehicle |
| APA Listening Post | ListeningOutpost | 800 | 15 | 240 | 0.1 small arms at 90, 1000 ms | APA War Factory | - |
| APA Thunderfist | InfernoCannon | 900 | 15 | 120 | 30 explosion at 300, 4000 ms | APA War Factory, APA Tech Lab | au_heavycannonartillery |
| APA Sunstorm | NukeLauncher | 1600 | 20 | 240 | 400 explosion at 350, 10000 ms | APA War Factory, APA Tech Lab, a general's point | au_heavynukeartillery |
| APA Fighter | MIG | 1200 | 10 | 160 | 75 jet missiles at 320, 300 ms, 2 then 8000 ms | APA Airfield | au_airfighter |
| APA Air Transport | Helix | 1500 | 20 | 300 | 6 comanche vulcan at 115, 100 ms | APA Airfield | au_airtransport |

### APA (China): buildings

| Ours | Zero Hour's | Cost | Time | Hit points | Power | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|---|
| APA Command Center | CommandCenter | 2000 | 45 | 5000 | 0 |  |  | as_commandcenter |
| APA Power Plant | PowerPlant | 1000 | 10 | 1500 | 10 |  |  | as_powerplant |
| APA Supply Center | SupplyCenter | 1500 | 10 | 2000 | -1 |  | APA Power Plant | as_supplycenter |
| APA Barracks | Barracks | 500 | 10 | 1000 | 0 |  |  | as_barracks |
| APA War Factory | WarFactory | 2000 | 15 | 2000 | -1 |  | APA Supply Center | as_warfactory |
| APA Airfield | Airfield | 1000 | 30 | 1500 | -1 |  | APA Supply Center | as_airfield |
| APA Tech Lab | PropagandaCenter | 2000 | 45 | 1000 | -2 |  | APA War Factory | as_techstructurea |
| APA Propaganda Tower | SpeakerTower | 500 | 10 | 300 | -1 |  | APA Tech Lab | as_propagandatower |
| APA Network Center | InternetCenter | 2500 | 30 | 2500 | 0 |  | APA War Factory | as_warfactoryadvanced |
| APA Bunker | Bunker | 400 | 5 | 1000 | 0 |  | APA Barracks | as_bunker |
| APA Gatling Turret | GattlingCannon | 1200 | 25 | 1000 | -3 | 10 gattling at 225, 250 ms | APA Power Plant | as_basedefensegun |
| APA Nuclear Silo | NuclearMissileLauncher | 5000 | 60 | 4000 | -10 |  | APA Tech Lab | as_nuclearsilo |

### GLA: units

| Ours | Zero Hour's | Cost | Time | Hit points | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|
| GLA Worker | Worker | 200 | 3 | 100 |  |  | gu_constructionunit |
| GLA Rebel | Rebel | 150 | 5 | 120 | 5 small arms at 100, 100 ms, 3 then 700 ms | GLA Barracks | gu_rebelsoldier |
| GLA RPG Trooper | TunnelDefender | 300 | 5 | 100 | 40 infantry missile at 175, 1000 ms |  | gu_rocketsoldier |
| GLA Terrorist | Terrorist | 200 | 5 | 120 | 999999 explosion at 1, 0 ms, 1 then 0 ms | GLA Barracks | gu_terrorsoldier |
| GLA Angry Mob | AngryMob | 800 | 15 | 99999 | 0.001 unresistable at 90, 99999 ms | GLA Barracks, GLA Tech Lab | gu_angrymob |
| GLA Hijacker | Hijacker | 400 | 10 | 100 |  | GLA Barracks, GLA Tech Lab, a general's point | - |
| GLA Saboteur | Saboteur | 800 | 15 | 120 |  | GLA War Factory | - |
| GLA Agent | JarmenKell | 1500 | 20 | 200 | 180 sniper at 225, 1000 ms | GLA Barracks, GLA Tech Lab | gu_commando |
| GLA Technical | Technical | 500 | 5 | 180 | 10 gattling at 150, 200 ms | GLA War Factory | gu_lightreconvehicle |
| GLA Scorpion Tank | Scorpion | 600 | 7 | 370 | 20 armor piercing at 150, 1000 ms | GLA War Factory | gu_mediumcannontank |
| GLA Shrapnel Tank | Marauder | 800 | 10 | 500 | 60 armor piercing at 170, 2000 ms | GLA War Factory, a general's point | gu_heavyshrapneltank |
| GLA Gun Truck | QuadCannon | 700 | 6 | 300 | 10 small arms at 150, 100 ms | GLA War Factory | gu_mediumcannontruck |
| GLA Rocket Buggy | RocketBuggy | 900 | 10 | 120 | 20 explosion at 300, 200 ms, 6 then 6000 ms | GLA War Factory, GLA Tech Lab | gu_lightrocketvehicle |
| GLA Mobile Chemist | ToxinTruck | 600 | 5 | 240 | 10 poison at 100, 40 ms, 30 then 40 ms | GLA War Factory | gu_lightchemicalvehicle |
| GLA Radar Van | RadarVan | 500 | 10 | 200 |  | GLA War Factory | gu_lightcastervehicle |
| GLA Combat Cycle | CombatBike | 500 | 4 | 100 | 8 small arms at 150, 100 ms, 6 then 700 ms | GLA War Factory | - |
| GLA Battle Bus | BattleBus | 1000 | 15 | 400 |  | GLA War Factory, GLA Tech Lab | gu_battlebus |
| GLA Bomb Truck | BombTruck | 1200 | 15 | 220 | 999999 explosion at 1, 0 ms, 1 then 0 ms | GLA War Factory, GLA Tech Lab | gu_lightbombvehicle |
| GLA Rocket Artillery | ScudLauncher | 1200 | 15 | 180 | 300 explosion at 350, 1 ms, 1 then 10000 ms | GLA War Factory, GLA Tech Lab, a general's point | gu_heavyrocketartillery |

### GLA: buildings

| Ours | Zero Hour's | Cost | Time | Hit points | Power | First weapon | Needs | Alpha model |
|---|---|---|---|---|---|---|---|---|
| GLA Command Center | CommandCenter | 2000 | 45 | 5000 | 0 |  |  | gs_commandcenter |
| GLA Supply Stash | SupplyStash | 1500 | 10 | 2000 | 0 |  |  | gs_supplycenter |
| GLA Barracks | Barracks | 500 | 10 | 1000 | 0 |  |  | gs_barracks |
| GLA War Factory | ArmsDealer | 2500 | 15 | 2000 | 0 |  | GLA Supply Stash | gs_warfactory |
| GLA Tunnel Network | TunnelNetwork | 800 | 15 | 1000 | 0 | 15 small arms at 175, 250 ms | GLA Barracks | gs_tunnelnetwork |
| GLA Rocket Site | StingerSite | 900 | 15 | 1000 | 0 |  | GLA Barracks | gs_basedefenserocket |
| GLA Demo Trap | DemoTrap | 400 | 5 | 100 | 0 | -  at -, - ms | GLA War Factory | - |
| GLA Tech Lab | Palace | 2500 | 45 | 3000 | 0 |  | GLA War Factory | gs_techstructurea |
| GLA Black Market | BlackMarket | 2500 | 30 | 1000 | 0 |  | GLA Tech Lab | gs_techstructureb |
| GLA Scud Storm | ScudStorm | 5000 | 60 | 4000 | 0 | 0 explosion at 999999, Min:100 ms, 9 then 10000 ms | GLA Tech Lab | gs_scudstorm |
