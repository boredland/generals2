# Rules files

The game's units, buildings, weapons, armour, abilities, upgrades, generals, sciences, powers and Easy's teams are data: nine TOML files in `crates/g2-rules/data/`. They are compiled into every binary (`include_str!`), so a release needs nothing beside it, and parsed once at startup by `crates/g2-rules/src/data.rs` into the `Rules` the simulation reads. The campaign (`crates/g2-rules/src/missions.rs`) and the built-in Crater Ridge map stay Rust.

| File | Holds |
|---|---|
| `armour.toml` | armour tables: what share of each kind of damage gets through, one `[name]` table each |
| `weapons.toml` | named weapons several units share, one `[name]` table each |
| `abilities.toml` | unit abilities, one `[name]` table each |
| `buildings.toml` | `[[building]]`: buildings, map features (supply pile, oil well), civilian buildings |
| `units.toml` | `[[unit]]`, and `ranks`, what a veteran's three ranks bring |
| `powers.toml` | `[[science]]`, `[[support]]` (powers and superweapons), and `ranks`, a player's ranks within a match |
| `upgrades.toml` | `[[upgrade]]` |
| `generals.toml` | `[[general]]`: the twelve generals and their own versions of their side's units and buildings |
| `opponent.toml` | `[[easy]]`: what the Easy computer opponent of each side has in the field |

Comments (`#`) say where a number comes from: `src:` marks one read from Zero Hour 1.04 ([ZERO_HOUR.md](ZERO_HOUR.md) says how), "ours" one that isn't.

## Ids

Every unit, building, science, upgrade and general has an `id` (`eu_recon`, `repair_1`, `capture`, `iron_tide`). Entries refer to each other by id (`produces = ["eu_dozer"]`, `after = "repair_1"`), in any order and across files. The game's own code names many of them too, through the constants in `crates/g2-rules/src/lib.rs` (`ids::EU_RECON` is `eu_recon`): each of those must be present, and keeps its number whatever the file order. An entry with a new id goes after them, and the generals' own versions after all of those. Weapons, armour tables and abilities are named by their table.

Names (`name`) are what the player sees. The game looks a few up by name too (`"EU Howitzer"` in the client's animation code), so renaming one may need a code change.

## Units of measure

| Kind | Written as | Read as |
|---|---|---|
| distance, radius, range | Zero Hour's units: `150`, `7.5` | the sim's, four of Zero Hour's each, exact fixed point (16 fractional bits) |
| speed | the same per second: `30`, `45` | per tick, exact fixed point |
| time | seconds: `6`, `0.9`, `24.44`; or ticks: `"1 tick"`, `"4 ticks"` | ticks (30 a second), rounded up |
| damage, hit points | down to hundredths: `60`, `12.5` | hundredths |
| credits | whole numbers | |
| percent | whole numbers: `125` is 125% of normal | |

Decimals are read as exact ratios (`3.5` is 7/2), never as floats, so a value gives the same bits on every machine and the simulation stays deterministic. Exponents (`1e3`), `inf` and `nan` are refused.

## Fields

A field left out takes the default shown; one without a default is required. A field the reader doesn't know is an error, so a misspelt name doesn't pass silently.

**Armour** (`armour.toml`): a percentage a kind of damage, `default` (100) for those not named. The kinds: `small_arms`, `vulcan`, `gatling`, `sniper`, `armour_piercing`, `infantry_missile`, `jet_missile`, `stealth_jet_missile`, `explosion`, `bomb`, `mine`, `crush`, `flame`, `molotov`, `poison`, `radiation`, `laser`, `particle_beam`, `microwave`, `melee`, `stun`, and `subdual_vehicle` and `subdual_building`, which stop what they hit instead of harming it and are 0 unless named.

**Weapon** (in `weapons.toml`, or in place: `weapon = { damage = 60, kind = "armour_piercing", range = 150, cooldown = 2 }`): `damage`, `kind`, `range`, `cooldown` (time between shots), `min_range` (0), `splash` (0: the radius that gets the full damage), `outer` (none: `{ damage, radius, fades }`, the weaker ring round that), `targets` (`"ground"`; `"air"`, `"both"`), `air_range` (the range against aircraft, else `range`), `clip` (none: `{ shots, reload }`), `spin` (none: `{ after = [shots, shots], percent = [rate, rate], coast }`, a gun that speeds up), `speed` (none, it hits at once: how far its shot flies in a second, or `{ from, to, gain }` for a rocket that leaves at `from` and gains `gain` a second up to `to`; the shot follows its target and does its damage when it gets there, even if whoever fired it has died since), `shell` (none: `{ radius, speed, slow, arc, cloud }`, flies to the spot its target stood on; `slow` (none) its speed at the shortest range, `speed` that at the longest; `arc` (none: a plain throw) `{ heights, percent }`, how high it is at two points of its way and how far along they lie), `missile` (false: point defences can shoot it down), `mark` (none: a status put on the target), `jolt` (0: how long it stops the vehicle it hits), `cloud` (none: `{ radius, damage, duration, kind }`, what it leaves on the ground, a second), `scatter` and `scatter_infantry` (0: how far a shot may go astray, always and besides at infantry), `aim` (0: the wait before every shot), `spares` (as a blast's), `air_damage` (what it does to aircraft, else `damage`), `clears` (none: fired from this near at a building with men inside, a shot kills one of them instead of doing its damage), `jolt_radius` (0: how far round its target its jolt reaches), `neutron` (0: how far round where it lands it kills soldiers and crews, and leaves the vehicles), `suicidal` (false: firing destroys the unit, whose `blast` does the damage).

**Blast** (of a unit, an ability, a power): `damage`, `kind`, `radius`, `outer`, `cloud`, `spares` (`"nobody"`: whom of its own side it leaves alone; `"kin"`, units like the one it comes from, `"side"`, all).

**Building and unit**, both: `turret` (none: how many degrees a second it turns, or `{ rate, rests }` with the seconds it stays put after its last target before it goes back to the front, else 2; a weapon fires only once its turret is on the target; a vehicle with one fires at what it passes while it drives), `within` (2: how many degrees off still count as on it), `id`, `name`, `like` (none: the unit or building it is a version of, whose fields it has but for those named here and in `drop`), `hp`, `radius`, `resists` (an armour table), `faction` (none), `armour` (`infantry`, `light`, `heavy` or `structure`, what the AI and the tooltips call it), `cost` (0), `build_time` (0), `needs` ([]: what must stand first; a list within the list means any of those), `science` (none: the one its player must have bought), `unique` (false: one a player), `experience` (what its killer earns: one number or four by its rank), `produces`, `builds`, `researches` ([]), `weapon`, `second_weapon`, `second_leads` (false: the second is the main one while its clip lasts), `top_gun` and `top_gun_air` (none: weapons on top that fire by themselves, whatever the others do), `fitted` (false: it comes with its fitting, an ability of kind `fit`), `armed_by` (none: the upgrade without which it has no weapon), `other_weapon` (none: its first once it is switched over), `assist` (none: the weapon it helps with when one like it nearby fires and it has no target itself), `crew` (none: `{ men, hp, back, resists }`, men who fall one by one and take its fire with them), `razes` (false: a base defence that fires at buildings that can't fight without being told, for a person too), `garrison` (none: `{ capacity, fires, heal_time, only, earn, vehicles, fort }`, `vehicles` how many of them may be vehicles, `fort` (false): whoever fires from it reaches a third further and does a quarter more damage), `payload` (none: `{ unit, count }`, who is inside from the start), `stealth` (false), `still` (false: hidden only while it stands), `stealth_by` (none: the upgrade that hides it), `detection` (0), `sight` (as far as its weapon reaches, else 100: how far it sees, from its middle), `abilities` ([], at most four), `blast` (none: what goes off where it is destroyed), `blast_by` (none: the upgrade that takes), `better_blast` (none: `{ upgrade, blast }`), `trip` (0: it sets itself off once an enemy is this near), `aura` (none: `{ radius, infantry, vehicles, share, rate, damage, kind }`, healing and faster fire for its own side round it, harm to others), `guard` (none: `{ range, every }`, shoots down missiles), `income` (none: `{ credits, every }`), `regen` (0: thousandths of its health a second), `wreck` (none: what it leaves standing), `batch` (1: how many an order trains), `ranks` (none: `{ at = [a, b, c] }`, the experience each takes), `veteran` (false: it starts with the first).

**Building** also: `overcharge` (none: `{ percent, wear }`, its power while switched on and the health that costs), `supplied_by` (none: the plane that brings its income), `taps` (none: `{ first, second, lasts, every }`, two upgrades that let it see round supply centers and command centers), `role`, `power` (0: positive supplies, negative draws), `needs_power` (false: stops while the grid is short), `door` (none: `{ opens, stays, closes }`, seconds: what is ready waits until the door is open, and comes out at once while it stays so), `exit` (0: how deep a strip in front of it stays free of other buildings, for what it trains to come out), `comes_with` (none: a supply center's first collector), `hangar` (none: `{ stands, first, step, runway, mends }`, `runway` from x to x at y). Roles: `command_center`, `supply_center`, `power_plant`, `factory`, `lab`, `defense`, `superweapon`, `bunker`, `tunnel`, `civilian`, and the map's `supply_pile` and `oil_well`.

**Unit** also: `body` (none, only for infantry: `[width, length]` of its hull as drawn, without its gun, which is kept out of other hulls and of buildings; a building's is the ground it takes, turned as it is, and one without takes its circle; `radius` stays what counts for ranges and routes), `turns` (180, infantry 500: how many degrees a second it turns on the spot; without a turret the whole unit must face its target before it fires, planes excepted), `mends` (0: a drone, what it gives its vehicle back a second), `cleans` (0: how near it washes toxins and fallout away), `speed`, `flies` (false), `damaged_speed` (as `speed`: how fast it is with 35% of its hit points or less), `unasked` (`"in_sight"`: it fires at what comes near without an order unless it is hidden; `"hidden"`, even then; `"never"`, artillery and planes), `watch` (150: how far it takes notice of enemies when it strikes back; it goes 1.8 times as far from its post), `strikes_back` (`"yes"`: a person's, idle near somebody who is hit, goes after who did it; `"never"`; `"drone"`, for which nobody else does either), `jet` (none: `{ attack_speed, return_speed, damaged = [attack, return] }`, a plane that lives on an airfield), `constructor` (false), `momentum` (none, full speed at once: `{ gain, damaged, brakes }`, how much faster it gets each second, the same with 35% of its hit points or less, and how much slower it can), `collector` (none: `{ capacity, load_time, unload_time, lines_up }`, `lines_up` (0) the turns and stops at the supply center, on top of unloading), `deploy` (none: `{ time, weapon }`), `crowd` (0: how many people the unit is), `drain` (0: power it draws; it holds its fire while the grid is short), `hull` (`[length, width]`, a vehicle's size in Zero Hour: what it runs over lies within it and its model is drawn to it; else its radius and two thirds of that, each way), `crusher` and `crushable` (it runs over enemies on the ground whose `crushable` is below its `crusher`; ground vehicles 2 and 2, others 0), `wary` (false: the computer doesn't drive it at people), `horde` (none: `{ count, radius, rub_off, same, rate }`: with `count` of them within `radius` of each other, edge to edge, they fire at `rate` percent, and so do others within `rub_off`; `same`: only the very same unit counts).

**Ability**: `name`, `kind`, `cooldown`, `needs` (none: an upgrade), and by kind: `act` (`range`, `takes`, `act = { do, ... }` with `do` one of `capture`, `disable_building`, `disable_vehicle`, `steal`, `hijack`, `unman`, `sabotage`, `charge`, `knife`, `disguise`, `storm`, `rig`, `trap`), `earn` (`takes`, `credits`: one number or four by rank, `every`), `touch_off`, `detonate` (`blast`, else the unit's own), `switch` (to `other_weapon` or `overcharge`), `refit` (`into`, `cost`, `takes`), `drone` (`drone`, `cost`, `takes`), `scan` (`radius`, `lasts`), `spy` (`lasts`), `clear` (`radius`, `takes`: mines), `fit` (`cost`, `takes`, `fitting`: `rods` with `power`, `netting`, or `mines` with `better`, the upgrade that makes neutron mines of them; once for each building), `plan` (`bombardment`, `hold` or `search`), `salvo` (`range`, `count`, `every`, `spread`, `speed`, `blast`).

**Science**: `id`, `name`, `text`, `rank` (1, 3 or 5: the rank in the match it takes), `faction` (none: every side's), `generals` (none: everyone's of the side), `after` (none: the one before it), `trains` ([]: units that come out as veterans), `bounty` (0: percent of a victim's cost).

**Power** (`[[support]]`): `faction`, `name`, `kind`, `recharge`, `first` (the wait for the first use), `science` (none), `[[support.levels]]` (each a `science` and a kind of its own, used instead once that is bought), `better` ([]: `{ upgrade, kind, ... }`, what it is once that is researched), `requires` (none: the building that launches it, each with a timer of its own), `blind` (false: may be aimed into the fog), `generals` (none: a power of theirs alone, or, under the name of one of the side's, theirs in its place). The kinds: `field`, `ambush`, `shelling`, `flyby` (`cargo`: a `bomb`, a `field`, a `unit` or `mines`), `beam`, `gunship`, `cash_hack`, `raise`, `scramble`; `power_kind` in `data.rs` has the fields of each.

**Upgrade**: `id`, `name`, `cost`, `research_time`, `effects` ([]): `{ unit, effect, ... }`, or `units` for several, with `effect` one of `damage` (`percent`; `top`: of the guns on top), `rate`, `range`, `horde` (its rate of fire while in a horde), `experience` (all `percent`), `health` (`add`), `speed` (`speed`, if that is faster, and `damaged`, else the same, for a badly damaged one), `resists` (another armour table), `evade` (`percent` of the missiles fired at it in the air), `mend` (`hp` a second), `load` (`credits` more a load), `weapon` (another first one), `second_weapon` (`weapon`, `leads`), `leaves` (what its shots leave on the ground), `aura` (`share`, `rate`), `safe` (it no longer blows up) and `busts` (`damage` to whoever is in a building it hits, who are driven out). One without effects is there for what names it: an `armed_by`, a `stealth_by`, an ability's `needs`.

**General**: `id`, `name`, `faction`, `text`, `without` ([]: units and buildings of the side they don't get), `without_sciences` ([]), `ranks` (`{ science = rank }`, sciences they get at another one), and `change.<id>`, their own version of the side's unit or building of that id: the fields that are different, and in `drop` the ones it doesn't have.

```toml
[[general]]
id = "iron_tide"
name = "Iron Tide"
faction = "apa"
text = "..."
without = ["apa_thunderfist"]
change.apa_warlord = { cost = 700, veteran = true }
change.apa_heavy_tank = { name = "APA Colossus Tank", cost = 1900 }   # a new name needs a model (sculpt/own.rs)
```

Whatever names the side's unit counts for theirs as well: a building that needs it, a factory that trains it, an upgrade that improves it. The Generals page writes its lists from these fields.

**Easy's teams** (`[[easy]]`): `faction`, `generals` (none: all of the side's who are named in no other entry), `every` (the time between two attacks; the first comes at the first multiple of it from seven minutes on), and `teams`, a list of `{ from, units = { <id> = count } }`: from that time on it has so many more of them, trained again as they are lost. The ids are the side's; a general gets their own versions.

## Modding

Copy the files you want to change into a folder, edit them, and point `G2_RULES_DIR` at it:

```
mkdir mymod && cp crates/g2-rules/data/units.toml mymod/
G2_RULES_DIR=$PWD/mymod cargo run -p g2-client --release
```

Files missing from the folder come from the built-in set. A bad file stops the game at startup with its name, line and field: `mymod/units.toml:212: eu_recon.hp: expected a whole number`.

Rules decide the match, so both machines of a network game must run the same ones. The lobby compares a hash of the rules (`build_id` in `crates/g2-sim/src/net.rs`): it covers every value in these files, so a modded game refuses to play an unmodded one, or one with another mod. Replays carry no rules, so a replay recorded under a mod replays correctly only under the same mod.
