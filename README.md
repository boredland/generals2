# Half Past Zero

An open-source real-time strategy game for the browser, on a new engine written in Rust. It plays by the rules of *Generals: Zero Hour* in the setting of the cancelled *Generals 2* ([docs/ZERO_HOUR.md](docs/ZERO_HOUR.md)). The name is what became of the hour: it ran late. Not affiliated with or endorsed by EA. All trademarks are the property of their respective owners.

**Play it in your browser:** <https://half-past-zero.boredland.workers.dev/play/> · **Website:** <https://half-past-zero.boredland.workers.dev/>

The engine needs no game files. EA's GPL release of *Generals/Zero Hour* in `vendor/` is reference for the engine: no code from it is ported or copied into `crates/`. The one runtime use of `vendor/` is map data: the original Generals and Zero Hour **maps** can be played, read at runtime from EA's GPL map sources (`vendor/ea/CnC_Modding_Support`, a git submodule) and never copied into this repository. All art is original and procedural: meshes built from primitives, generated terrain and textures, our own HUD design. The archived 2013 footage sets the target mood (warm hard light, steep camera, savanna ground); `docs/STYLE.md` describes it as requirements, not as elements to copy.

## Status

Playable now: a training match, skirmish for up to eight sides against three AI levels, Onslaught's
waves, a campaign of nine missions, and up to eight people online. The rules are Zero Hour's
(1.04), with the figures of our own that [docs/ZERO_HOUR.md](docs/ZERO_HOUR.md) lists; the same page says
what does another job than in Zero Hour, unit by unit.

**The game**

- **Economy and tech tree**: supply piles and docks emptied by collectors, a power grid a side,
  buildings that need others first, and late income from drop zones, hacked networks and black markets.
- **Four sides**. Three have every unit and building of their Zero Hour counterpart: the EU (after the USA),
  the APA (after China) and the GLA. The fourth is ours: the **AntiOrcCoalition** ([docs/AOC.md](docs/AOC.md)),
  who fight with cheap drones, spies and pink cruise missiles, all of which can be shot down, jammed or cut off when
  their satellite link goes, and who alone put to sea, in bathtubs. Infantry, vehicles, agents, planes that live on an airfield,
  turrets, garrisons and tunnels, stealth and detectors, demo traps, three superweapons.
- **Twelve generals**, three a side: a player picks a whole side or one of them. Each has their own
  versions of some units, buildings, powers and research, pays more or less for others, and does without a
  few. The Generals page in the main menu lists what each does otherwise.

  | EU | APA | GLA | AOC |
  |---|---|---|---|
  | **Zenith**: superweapons | **Iron Tide**: tanks | **Green Wind**: toxins | **Hive Mind**: drones |
  | **Prism**: lasers | **Ten Thousand**: infantry | **Mirage**: stealth | **Long Shot**: deep strikes |
  | **Skyhammer**: air power | **Critical Mass**: nuclear | **Short Fuse**: demolition | **Open Secret**: spies |

- **Damage** by type against armour tables, inner and outer blasts, magazines and reloads, guns that spin
  up, minimum ranges, and veterans with more health, damage and rate of fire.
- **Generals' points and powers**: kills raise a player's rank within a match, a rank brings points, and
  points buy units, training, airstrikes, drops, artillery and the like.
- **Fog of war**: each player sees what their units see and remembers the buildings they saw. The AI too.
- **AI** in three levels. It builds and expands, picks units against what it has seen of the enemy's
  army, spends its points, uses its general's units, powers and superweapons, and retreats from a fight it is losing.
- **Training** walks through a first match step by step. The **campaign** opens a mission with each one
  won; the Normal AI wins every one of them on Easy and Normal in a test. The **Challenge** is one
  general against the eleven others in turn. **Onslaught** is ten waves
  against one base, alone or side by side with a friend.
- **Saves and replays**: a save is the match so far as a replay; loading re-simulates it. The last 30
  matches are kept to watch at up to ×8. Matches save themselves too.
- **Up to eight online**: host a game and send the link, or join one from the list. The host opens a seat
  for a person, gives it to the computer or closes it, and sets the teams; or everyone plays together
  against the waves. A lost connection comes back by itself; after a closed page the main menu offers
  the way back into the match for five minutes, and the others wait. When someone leaves, the rest
  play on.
- **Maps**: 85 of the original Generals and Zero Hour maps can host a match, with their relief, painted
  ground, water, civilian buildings to garrison, and bridges that can be blown up and rebuilt.

**Under it**

- **Deterministic simulation** (`crates/g2-sim`): 30 ticks a second, 48.16 fixed point, its own random
  numbers, a hash of the whole state every tick. A recorded match in the test suite catches any change
  of behaviour nobody meant.
- **Rules as data** (`crates/g2-rules/data`, [docs/RULES.md](docs/RULES.md)): every figure in TOML files
  that can be changed without building.
- **Network** (`crates/g2-sim/src/net.rs`, `server/`): both machines run the same match and exchange only
  orders, in turns whose delay follows the link; they compare hashes every second. A Cloudflare Worker
  passes the messages on, a Durable Object a game. Nothing is authenticated: whoever has a game's code can take
  its free seat. In a running match a seat is its player's, by a random token, and kept for five minutes; the
  other player's game sends whoever comes back the turns they missed, or the whole match to play through.
- **Look** (`crates/g2-client`, [docs/STYLE.md](docs/STYLE.md)): Bevy 0.20 on WebGL 2. Every model is
  sculpted by code (`sculpt/`), every texture made at startup or in the build, the interface our own.
  Effects are cut from public-domain recordings (`sound/`).
  The music follows the fighting; units and each side's announcer speak lines of our own (`voice/`, text-to-speech).
  In a browser the original soundtrack plays from a YouTube playlist, in a small player over the game that folds to a bar with play and next, each side with its own pieces (but the AntiOrcCoalition, which has our own music); our own music plays until it is there, when it fails and once that player is closed.
- **Map reader** (`crates/g2-maps`): all 174 official `.map` files parse in a test.

Not yet: recorded music and voices (what is there is synthesized).

![EU base at 3 minutes, in-game camera](docs/img/m1-eu-base-3min.png)

![APA tanks on the way to a GLA command center, in-game camera](docs/img/m3-apa-attacks-gla.png)

![Zero Hour's Tournament Desert, EU base at 3 minutes](docs/img/m2-zh-tournament-desert-base.png)

*In-game frames from before the switch to Zero Hour's rules, rendered headless with `--screenshot` on a software renderer, in the game's
own look: an EU base, APA tanks at a GLA command center, and an original map read from EA's map sources.*

**Rendering without a window.** `--screenshot FILE` renders one frame and checks that every entity of the
match has its one model where it stands:

```
g2-client --screenshot shot.png --ticks 5400 --view base   # base|map|selected|at:X,Z; --reveal, --no-hud, --camera closest
g2-client --screenshot shot.png --select "EU War Factory"  # select the first entity of that kind
g2-client --screenshot shot.png --models "APA Colossus Tank,GLA Phantom"  # a sheet of models
g2-client --frames 900 --screenshot "clip/{}.png"          # a clip, one tick a frame, the camera drifting after the fighting
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json WGPU_BACKEND=vulkan g2-client --screenshot shot.png   # on the CPU
```

The discrete GPU of the build host hangs whatever opens it: every GPU command there goes through
`scripts/igpu-only/run.sh`, which leaves only the integrated one to be found.

## Layout

```
crates/g2-sim      deterministic simulation (no deps): fixed point, RNG, entities, economy, AI, replays, lockstep
crates/g2-rules    the rules as data files (data/*.toml, docs/RULES.md) and their loader, the campaign, the built-in map; economy + determinism tests
crates/g2-client   Bevy 0.20 app: look (camera/light/grade), terrain, models, view, input, HUD, headless screenshot
crates/g2-maps     reader for Generals / Zero Hour .map files: chunks, heights, textures, objects, water
crates/g2-frostbite reader for the 2013 alpha's Frostbite data (your own copy): containers, ebx, sound, video, textures, meshes, the importer
crates/g2-tools    CLI: verify / record / bench / summary / maps / alpha
web/               the page the game runs in; site/ the website around it
server/            the multiplayer server: a Cloudflare Worker with Durable Objects (server/moved: the old address's redirect)
scripts/igpu-only/ LD_PRELOAD shim + wrapper that restricts Vulkan to the integrated GPU on the build host
archive/           research material, local-only and untracked (fetch scripts in scripts/)
patches/           changes to upstream code, and the patched bevy_pbr the game is built with (patches/README.md)
vendor/            upstream source as git submodules (reference only), see vendor/README.md
docs/STYLE.md      visual target: mood and readability requirements, models, interface
docs/ZERO_HOUR.md  Zero Hour's gameplay: decisions, sources, what is done and left out, balance, the roster
docs/RULES.md      the rules files: format, fields, units, modding
```

## Build and run

Rust 1.99+.

```
cargo test --workspace                               # unit, economy, determinism, golden replay
cargo run -p g2-client --release                     # main menu: Training, Missions, Skirmish, Onslaught, Online, Load game, Replays, Generals, Options...
cargo run -p g2-client --release -- --general "Iron Tide" --enemy-general Mirage   # any match flag skips the menu
cargo run -p g2-client --release -- --mission 2      # a mission of the campaign (1-9 or its key, e.g. dust-line; --difficulty easy|normal|hard); --spectate lets the Normal AI play it
cargo run -p g2-client --release -- --faction gla --enemy apa --seed 4
cargo run -p g2-client --release -- --spectate       # AI vs AI
cargo run -p g2-client --release -- --spectate --reveal   # AI vs AI without fog
cargo run -p g2-tools --release -- maps             # list the original maps that can host a skirmish
cargo run -p g2-client --release -- --map "zh:Tournament Desert" --faction apa
cargo run -p g2-client --release -- --map "gen:Tournament Tundra" --teams 1122   # a 2v2: a team digit (0-4) per player
cargo run -p g2-client --release -- --record my.g2rp # then: cargo run -p g2-tools --release -- verify my.g2rp
cargo run -p g2-client --release -- --screenshot shot.png --ticks 1800   # on this host, wrap with scripts/igpu-only/run.sh
cargo run -p g2-tools --release -- bench
cargo run -p g2-tools --release -- record match.g2rp --factions apa,gla --ticks 18000 --map "gen:Alpine Assault"
cargo run -p g2-tools --release -- verify match.g2rp
cargo run -p g2-tools --release -- survey normal easy --map "Crater Ridge"   # AI levels against each other
cargo run -p g2-tools --release -- generals          # every general against a whole side, Hard against Hard (--map NAME)
cargo run -p g2-tools --release -- alpha ~/Generals2F2P import   # optional: decode a copy of the 2013 alpha for the native build, to compare looks
```

### Modding the rules

Units, buildings, weapons, armour, abilities, upgrades, generals, sciences and powers are TOML files in `crates/g2-rules/data/` (`docs/RULES.md` describes every field). They are built into the binary; to change them, copy the ones to edit into a folder and point `G2_RULES_DIR` at it:

```
mkdir mymod && cp crates/g2-rules/data/units.toml mymod/   # then edit mymod/units.toml
G2_RULES_DIR=$PWD/mymod cargo run -p g2-client --release
```

A bad file stops the game at startup with its file, line and field (`mymod/units.toml:107: eu_recon.hp: expected a whole number`). Network play compares a hash of the rules (the build id), so a modded game refuses to play one with other rules. The hash covers every file.

### The browser game

The game is played in a browser with WebGL 2, on a desktop or a phone: <https://half-past-zero.boredland.workers.dev/play/>. It downloads
about 11 MB, and each map as it is picked. Saves, replays, settings and the profile stay in the
browser's storage; autosaves come every 30 seconds, since a phone may drop the page. It draws without
ambient occlusion, and online matches need the server below.

**HUD size.** The HUD follows the screen: its scale comes from the window's height, and below 500
pixels (a phone on its side) it switches to a compact layout with bigger touch targets: a small
minimap, the build grid only while something that builds is selected, no portrait. Interface size in the
options makes it smaller or larger. The menus widen the same way. On a slow phone, `?density=1` at the
end of the address draws fewer pixels. Fingers: see Touch.

`scripts/build-web.sh` builds the website and the game into `dist/web`. It needs
`rustup target add wasm32-unknown-unknown`, the `wasm-bindgen` CLI in the version it names, and
`wasm-opt` (binaryen) for the small download. The optimised build takes a long time;
`G2_WEB_PROFILE=release` makes a quicker, larger one. Then, with Node.js:

```sh
npm install
npm run dev      # the site, the game and the multiplayer server on this machine
npm test         # the server's tests and the sound import's
npm run deploy   # to your Cloudflare account (cloudflare.config.ts), with the cf CLI
```

`cf` asks for a login the first time; `CLOUDFLARE_ACCOUNT_ID` picks the account if you have several.
The Worker, both Durable Object classes and the files go up together. Nothing deploys by itself: CI
only checks.

### The native client

There are no native packages. `cargo run -p g2-client` still builds one on Linux, as the development
tool it always was: the tests, the headless `--screenshot` renders and quick matches from the command
line use it. It has no multiplayer server to talk to. Bevy is built with an explicit **X11-only**
feature list (see the root `Cargo.toml`), because the build host lacks Wayland development headers;
add `"wayland"` on a host that has them. It keeps the profile, saves, replays and an imported alpha in
`~/.local/share/generals2`; `G2_PROFILE`, `G2_SAVES` (saves and replays), `G2_ALPHA_CACHE` and
`G2_MAPS_DIR` override them.

## Controls

| Input | Action |
|---|---|
| Left click / drag | Select own units (click selects buildings too); Shift adds. A drag shows the area as a green band, as Generals draws it, and takes only the units that fight, and transports, if there are any in it (OpenRA's selection priorities); with Ctrl (Meta on macOS) held it takes builders, collectors and other unarmed units too. Double click: add every own unit or building of that kind on screen |
| Right click | Enemy → attack (unarmed units in the selection walk there; turrets and bunkers fire if it is in their reach, and the men in a vehicle fire along); supply pile → gather; own foundation → help build; a damaged building of your side → repair (constructors); a building that trains the damaged unit's kind → get mended there; ground → move, and with your production buildings selected, sets their rally point. Given on release: a right-button drag that panned the camera orders nothing |
| Ctrl + right click | Attack-move: armed units fight what comes into their reach on the way, but leave buildings that can't fight alone; those are attacked on an order |
| Shift, or L held, + an order | The units do it after the orders they have already (up to 32 in line); without Shift an order replaces them all. Works for moves, attacks, attack-moves, gathering, building, repairs, getting in, holding and guarding. A selected unit's line shows on the ground. L is there for Firefox, which opens its own menu on Shift and a right click |
| Click the build grid | Constructor selected: choose a building, left click places: press on the spot, drag to turn the building toward the cursor, as in Zero Hour, and let go (a turned building's units come out of its front, where the arrow points; with Shift held one after another, and the constructor builds them in that order), Esc / right click cancels. Building selected: queue production; right click a cell cancels one of that item (the last queued, full refund), Backspace the last item queued. A cell fills along its bottom edge as its item trains or researches; an upgrade being researched keeps its cell (paid for, so it stays lit) until it is done. A foundation selected: its Cancel cell removes it and pays its price back in full, as Zero Hour's (it is replay command v20's `CancelConstruction`, the right-click cancel its `CancelItem`). A building's last cell is Sell: click it, then click again on "Sure?". Hover for the tooltip, which says when a right click cancels |
| `1`–`0` | Select control group (OpenRA's defaults throughout); twice within 250 ms also centres the camera on it |
| Ctrl + `1`–`0` | Make the selection that control group (Meta on macOS) |
| Shift + `1`–`0` / Ctrl + Shift + `1`–`0` | Add the group to the selection / add the selection to the group |
| Alt + `1`–`0` | Centre the camera on the group |
| Z / X | Select every own unit that fights, and transports, on screen (again: on the map; with Ctrl the unarmed ones too) / add every unit of the selected kinds on screen (again: on the map). OpenRA's Q and W, which rotate and pan here |
| V | Centre the camera on the latest under-attack alert (OpenRA's Space, which pauses here) |
| WASD / arrows / screen edge | Pan (the edge only with Screen Edge Panning on); Q/E rotate |
| Middle drag (Classic scheme: right drag) | Pan, by the chosen Pan Behaviour (Alternate Mouse Panning swaps the button) |
| Mouse wheel | Zoom toward the cursor (with the Zoom Modifier held, if one is set) |
| `]` / `[` / `.` | Zoom in / zoom out / toggle between the default and the closest view |
| Space | Pause; `+`/`-` change speed (×1–×8; also by the character typed, so `+` works on keyboards where it isn't beside Backspace). The buttons top left do the same: the first opens the in-game menu (as Esc), then pause, ×1, ×2, ×4 and ×8, the running speed lit. Not in a network match: the clock is shared, and only the menu button shows |
| Tab | Select the next own collector and centre the camera on it |
| N | Select the next idle constructor and centre the camera on it |
| H | Stop: the selected units drop their orders |
| J | Hold position: the selected units stand and fire at whatever is in reach, but never go after it. Planes just stop |
| K | Guard: the next left click picks a spot, or one of your side's units or buildings to stay with. The armed units there drive off enemies that come near, chase them only so far, and go back. Not for planes |
| T | Deploy what is selected and can be (a Battle Bus turns into its bunker), or pack it up |
| R / F / C / G | The selected units' first to fourth ability, also cells of the build grid. One used in place goes now; one aimed at something is armed and the next left click aims it, right click / Esc disarms |
| U | Everyone out of the selected buildings and vehicles |
| B | Open the sheet your general's points are spent on |
| F1-F9 | Arm a power, in the order of the tiles up the right edge, once a point has bought it and it is charged; left click aims it, right click / Esc disarms. A superweapon is one of them once it stands. While an orbital beam or a gunship is at work, its key gives it a new aim |
| F10 | Surrender |
| M | Mute / unmute sound (not while typing in a text field) |
| Esc | Pause menu (save, options, surrender, quit to menu, resume); in the main menu, Esc goes back |
| Online page | Click a text field (player name, code) to type in it (a phone asks in a dialog); while typing, keys go to the field alone (M doesn't mute); Enter, Esc or a click elsewhere ends typing. Click a game in the list, then Join game; or Host game, or join by code |

**Your own keys**: Options, then Keys (or Change the keys on the Controls page) lists the 28 actions that have a letter or
another free key; click one and press its new key. Two actions never share a key: taking another's key hands that one the
old key. Number keys, F1 to F10, the arrows, `+`/`-`, Esc, Enter and the modifiers stay as they are. The table above
gives the usual ones, by their place on a US keyboard (`crates/g2-client/src/keys.rs`).

The main menu and the pause menu open **Options**, OpenRA's camera and input settings on one page (`crates/g2-client/src/settings.rs`). A click on a setting opens its list of values (a slider's as 1 of 7 to 7 of 7); the one picked applies at once; Save keeps them (`$G2_SETTINGS`, else `settings` in the game's data folder; plain text), the way back leaves them as they were, Reset all resets them. Every field in the menus (skirmish seats, sides, teams, cash, fog, seed; the campaign's difficulty; the network side and mode) opens its list the same way; a click elsewhere or Esc closes it. Headless screenshots ignore the saved file and use the defaults, or `--camera close|medium|far` (or `closest`, Close zoomed in as far as the wheel goes).

| Setting | Values (default first), as OpenRA's |
|---|---|
| Battlefield Camera | Close, Medium, Far. The default view: Close is the game's own framing (a command center about a fifth of the screen wide), Medium shows 1.4 and Far 2 times as much, from the midpoints of OpenRA's Close/Medium/Far window heights (480-600, 600-900, 900-1300). The wheel zooms in to half the default view and out to four times the Close one, whatever the setting. Haze and the sun's shadow range stretch with the view |
| Control Scheme | Modern (left click selects, right click orders, middle button pans), Classic (left click orders the selection unless it is on one of your own units or buildings, which it selects; right click deselects; right button pans). OpenRA's third, Other RTS, differs from Modern only in confirming order modes picked from buttons, which this game doesn't have |
| Pan Behaviour | Joystick (the view runs toward the cursor, faster the further it is dragged), Standard (the battlefield follows the cursor), Inverted, Disabled. A drag shorter than 8 pixels is a click |
| Alternate Mouse Panning | Off, On: pan with the other button (middle under Classic, right under Modern) |
| Screen Edge Panning | On, Off. Starts within 6% of the window's shorter side (32 to 80 pixels) from the edge and gets faster toward it; over the HUD, or while drawing a selection box, only the outermost 8 pixels pan |
| Lock Mouse to Window | Off, On (confines the cursor; macOS can't, and leaves it free) |
| Pan Speed | 4 of 7 (OpenRA's 30 on its 10-50 slider): keys, the screen edge and Joystick drags |
| Zoom Speed | 3 of 7 (OpenRA's 0.04 on its 0.01-0.4 exponential slider): the zoom per wheel notch, compounded so in and out cancel |
| Zoom Modifier | None, Alt, Ctrl, Meta, Shift: a key to hold for the wheel to zoom |
| Fullscreen | Off, On (borderless) |
| Sound Volume / Music Volume | 100% / 60%, down to off |

### Touch

Tap to select, and with units selected to order them; a double tap selects every one of the kind on
screen. Drag to look around, pinch to zoom, hold still and then drag to draw a selection box. Tap the
build grid, then drag the building into place and let go; while one finger holds it, a second finger
beside it shows which way it is to face, and TURN turns it an eighth. Holding a grid cell cancels one. Buttons on
the right stand in for the keys: ARMY (every unit that fights, and transports), BUILDER, and whatever the selection
can do, such as ATTACK (then tap: attack-move), GUARD (then tap a spot or a unit), HOLD, STOP, DEPLOY and
DESELECT. While QUEUE is lit, orders wait for the ones before them.

## Determinism rules for `g2-sim`

Every change to the simulation must keep replays bit-exact:

- No `f32`/`f64` in state or logic; use `Fx`. `Fx::to_f32` exists only for rendering.
- No `HashMap`/`HashSet` iteration, system time, threads or IO.
- Iterate entities in index order. Every new state field goes into `World::state_hash`.
- Intentional behaviour changes regenerate the golden replay: `G2_BLESS=1 cargo test -p g2-rules --test determinism golden`.

## Inspiration

[Strong Hold](https://yannickaaron.github.io/Strong-Hold/), a native Rust engine for *Stronghold Crusader*. We took the following ideas from it:

- A simulation crate with no dependencies, kept apart from the app.
- Checking every tick against recordings.
- Fast-forward.
- Bringing the engine, not the game.

The difference: Strong Hold reimplements an existing game and checks it against the original binary. Generals 2 never shipped, so we check against our own recorded replays.

## Legal

The effects in `crates/g2-client/sound/effects.pack` are cut from recordings released under [CC0](https://creativecommons.org/publicdomain/zero/1.0/) on archive.org: the film sound effects of the USC Cinema and Sunset Editorial collections (*Red Library*, *Gold Tape* and *SSE Library*) and Still North Media's [firearm sound library](https://archive.org/details/the-free-firearm-sound-effects-library-by-still-north-media). `crates/g2-client/sound/sounds.toml` names each one; the recordings themselves aren't in this repository.

The voices in `crates/g2-client/voice/lines.pack` were spoken by two open text-to-speech models, [VoxCPM2](https://huggingface.co/openbmb/VoxCPM2) (Apache-2.0) and [Chatterbox](https://huggingface.co/ResembleAI/chatterbox) (MIT, which marks its speech inaudibly as generated); the words are ours. Every voice was made up by VoxCPM2 from a description in words; none is a real person's (`crates/g2-client/voice/refs/` has a clip of each). The models aren't in this repository. None of EA's sounds are in this repository or on the server; the original soundtrack plays from YouTube, in YouTube's own player.

`vendor/` contains GPL-3.0 code; the EA release carries GPL §7 additional terms (no trademark use, no claims of EA affiliation, modifications must be marked). No code from it is in `crates/`; `crates/g2-maps` is our own reader written from the file format. Imported map data is read from `vendor/ea/CnC_Modding_Support` (or `$G2_MAPS_DIR`, for a binary run outside this tree) at runtime and never copied into the repository. Everything under `archive/` (videos, Wayback captures, wiki text, press pages, concept art, and their manifests) is third-party material kept local-only: it is gitignored, has never been in this repository's history, and is never redistributed. Our own notes on that material stay outside the repository too.

`crates/g2-frostbite` reads the data of the 2013 closed alpha from a copy the player has. It contains no EA data, and nor do the repository's code or the deployed game. The website's and this page's pictures show the game's own art. The browser game has no way to import the alpha; it is a development aid. `g2-tools alpha DIR import` decodes an install into a cache on the player's machine, and the native build reads that cache when it exists; `g2-tools alpha DIR dump SUBSTRING` prints the fields of the ebx assets whose names contain SUBSTRING, to read gameplay numbers off (only short figures go into the code, as `src:` comments; never commit its output). The cache is EA's content: keep it on your machine and never put it in this repository or anything built from it. The audio decoders (EA-XAS, EA-XA v2) are ports of vgmstream's (ISC licence; the notice is in `crates/g2-frostbite/src/audio.rs`). The rest of the reader is our own, written from the alpha's bytes; these format references were consulted, not ported: frankelstner's BF3 dumper notes and mitsuhiko's frostbite2-stuff (containers), NicknineTheEagle's Frostbite-Scripts (ebx, texture format codes) and marv7000's IceBloc (mesh field names; GPL-2.0, no code taken). The reader's unit tests use synthetic data; the checks against a real install run only when `G2_ALPHA_DIR` (and, for the client's mapping, `G2_ALPHA_CACHE`) is set.
