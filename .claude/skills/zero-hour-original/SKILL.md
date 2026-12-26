---
name: zero-hour-original
description: Starts and plays the original Command & Conquer Generals Zero Hour (1.04, from the user's discs) under Proton in a headless Sway session on mini-hx470, with screenshots, mouse and keyboard. Use when comparing our game with the original, checking how Zero Hour behaves or looks, or when asked to start, play or screenshot the original.
---

# The original Zero Hour

Everything is outside the repo in `~/.local/share/zero-hour-original` (EA's files: never commit or
publish them, or screenshots, without asking). It works only on mini-hx470. Run it with:

```sh
zh=~/.local/share/zero-hour-original/bin/zh
$zh start -win -quickstart   # starts Sway if needed, then the game; main menu after ~14 s
$zh shot menu                # prints the PNG's path (shots/menu.png); open it with Read
$zh click 1028 214           # left click; a third argument 3 is a right click
$zh drag 300 200 900 600     # box selection
$zh key Escape               # xdotool key names: ctrl+1, s, F1, ...
$zh move 640 0               # pointer only; on an edge it scrolls the map, so move it back
$zh stop                     # ends the game, keeps Sway
$zh down                     # removes the container; do this when finished
```

The screen is 1280x960, and screenshot pixels are click coordinates. Only one game runs at a time:
check `docker ps` for `zero-hour` first, as another session may be using it.
The user can watch over VNC on `127.0.0.1:5907` (no password, local only).

## Playing

- Skirmish: SOLO PLAY (1028,214), wait 2 s, SKIRMISH (1028,470), wait 3 s. The army list opens at
  (774,198); PLAY GAME is (288,850). The match shows about 15 s later.
- The game runs in real time while you look at screenshots. `key Escape` opens the menu and pauses
  a skirmish; press it again to go on.
- Left click selects and gives orders, right click deselects (the original's default controls).
- Building: select the dozer, click its button in the bottom bar, then click the ground. Red ground
  means blocked. Take a screenshot after each step.
- Top left is the frame rate (30 is the game's cap), top right the match time.

## What is installed

- Generals and Zero Hour from the user's discs, then EA's official 1.04 patch. The discs' installers
  hang under Wine, so `bin/install-files.py` placed the files and registry from their MSI tables.
- The executable is NOT EA's: 1.04's launcher needs SafeDisc, which cannot run under Wine. The game
  runs `generalszh.exe`, TheSuperHackers' weekly-2026-12-25 build of EA's GPL source. It aims to stay
  compatible with 1.04 but fixes bugs, so when a small behaviour matters, check its changelog
  or `vendor/ea`. The data (INI, art, sound) is 1.04's. For figures prefer `scripts/zh-figures.py`.
- Proton is GE-Proton, pinned in `mise.toml` there. To update: change the version, `mise install`,
  `zh down`, `zh start`.
- Sway, Xwayland, PipeWire and VNC are in the Docker image `zero-hour-sway`
  (`docker build -t zero-hour-sway image`). It gets only the Radeon 890M, never the MI50.
- Settings and saves: `prefix/pfx/drive_c/users/steamuser/Documents/Command and Conquer Generals Zero
  Hour Data/`. Keep `Options.ini`.

## When it fails

- `docker logs zero-hour` for Sway, `shots/game.log` for Proton.
- Black screenshot: the game is still loading or has quit; `$zh sh 'pgrep -af generalszh'`.
