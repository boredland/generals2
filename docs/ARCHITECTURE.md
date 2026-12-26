# Architecture

## Crates

```mermaid
flowchart LR
  rules[g2-rules<br/>defs + maps] --> sim[g2-sim<br/>deterministic core]
  client[g2-client<br/>Bevy 0.20] --> sim
  client --> rules
  tools[g2-tools<br/>verify / record / bench] --> sim
  tools --> rules
```

- **g2-sim** owns all game state and has no dependencies. It is a plain struct world, not an ECS: entities live in a generational arena and are iterated in index order, which makes iteration order part of the spec instead of an accident.
- **g2-rules** is data: the rules files in `data/` (`docs/RULES.md`), parsed once into the sim's `Rules` by `data.rs`, the campaign and the built-in map. `g2-rules/tests` holds the behaviour tests, because they need real definitions.
- **g2-client** mirrors sim entities into Bevy entities for rendering and turns input into `CommandKind`s. Bevy's ECS never holds authoritative state.
- **g2-tools** runs replays and benchmarks headless.

## Tick

`World::step` runs once per 1/30 s (Bevy `FixedUpdate`, ×speed):

1. AI decides (once per second per AI player), producing ordinary commands.
2. Commands due this tick are applied in player order, then in submission order. Human ones are appended to the command log.
3. Production queues advance (half speed when unpowered).
4. Foundations with a constructor in contact advance.
5. Power is recomputed: each consumer takes capacity from the first in-range source of its owner, in index order.
6. Units move or run their order state machine (gather: to pile → load → to depot → unload). Collectors drive the roads of `lanes.rs`: for each depot, pile and kind of collector a loop driven one way round, one lane out and one lane back, or a ring round a pile too near its depot for two lanes. On it each waits for the one ahead alone, only as many drive as leave a gap (the others wait on spots beside it), and in a gap one lane wide they take turns. Roads follow from the nav grid and the state, so they aren't in the state hash. Off the roads collectors turn aside for each other or wait (`World::bump`).
7. Vehicles and aircraft are eased out of each other's hulls (`Def::body`), collectors under way stepping aside only (one on its road is left to it, and other collectors make way), vehicles out of buildings (their `body`, or a square of nine tenths of their circle), and infantry out of the vehicles' way. A unit on the move is only turned aside, never pushed back, so narrow places don't stop it; support planes fly above it all and take no part. An enemy that a vehicle is heavy enough for (`Def::crusher`, `crushable`), a man or for the heaviest tank another vehicle, isn't moved aside: once its hull (`Def::hull`) is over a man, or over the middle of a vehicle or halfway from there to its front or back, and drives on, it is dead (`World::run_over`, applied with the tick's shots). Then units are pushed apart pairwise and out of structures.
8. Oil derricks pay out once per second until their well is dry.
9. Trains move on along their line (`train.rs`; Alpine Assault has the only one). As in Zero Hour nothing stops them: the engine kills the ground units it meets, wagons push vehicles aside and let men through, and any car knocks down buildings on the line except supply centers and the map's own. Nothing happens over a tunnel. The AI doesn't build on the line; a player may.
10. Depleted piles and defeated players' assets are removed; defeat is checked.

## Commands and replays

Input reaches the sim only as `Command { tick, player, kind }`. `World::submit` schedules a command `INPUT_DELAY` (2) ticks ahead, which is also what network play stretches to cover the link (`net.rs`). Invalid commands produce a `Reject` event and change nothing. `Build` carries the way the building faces (`Entity::hull`, which it shares with units): its box in the pathfinding grid, an airfield's stands and runway and the side units come out of (`World::exit_way`) turn with it. 0 is a building nobody turned, the AI's among them, and lets units out toward the map's centre, so mirrored starts stay even; the room a building takes is its box (`Def::body`, else a circle), turned as it is: `World::check_placement` lets boxes touch but not overlap, and keeps the strip in front of what trains units (`Def::exit`) free, as Zero Hour does, so a turn can make a spot good or bad.

A replay is `{ map name, seed, players, length, human commands, (tick, state_hash) every 30 ticks }` in a small versioned little-endian format (`replay.rs`). AI commands are not stored: the AI is part of the sim and re-runs identically. `verify_replay` re-simulates a replay and returns the first checkpoint whose hash differs. A saved game (`crates/g2-client/src/saves.rs`) is a replay too: loading runs it to its last tick and plays on from there.

## Client frame

- `FixedUpdate`: `step_sim` stores each entity's position before stepping, for interpolation.
- `Update`:
  - `sync_entities` spawns or despawns placeholder meshes to match the sim.
  - `interpolate` blends unit positions by `Time<Fixed>::overstep_fraction`.
  - The camera, input (selection, context orders, placement preview) and HUD systems run.
- Headless `--screenshot`: steps the sim N ticks, renders one frame into an image target without winit, saves a PNG.

## Relation to SAGE and Strong Hold

From SAGE (Generals/ZH): only the 30 Hz logic rate and the general RTS shape. No code. From Strong Hold:

- The simulation as its own dependency-free crate.
- Tick-level verification against recordings.
- Fast-forward.
- No game files shipped.
