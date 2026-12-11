# Palouse Plunders
[![DOWNLOAD GAME](https://img.shields.io/badge/DOWNLOAD%20GAME-WINDOWS-red?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/travoloney/Palouse_Plunders/releases/latest)

CptS 355 — Washington State University. A top-down survival game written in Rust using Macroquad. Explore three Pullman-inspired maps, survive waves, defeat bosses, collect experience and upgrade your loadout.

## Download and play

[GitHub releases](https://github.com/travoloney/Palouse_Plunders/releases). For v0.2.6, extract the entire Windows ZIP, then launch `Palouse_Plunders.exe` or run the included `Install-Palouse-Plunders.cmd` to create a version-specific desktop shortcut and install under LocalAppData. Keep the audio assets next to the executable. The package is unsigned.

## Build from source

Install Rust/Cargo and the Windows C++ build tools if using the MSVC toolchain. Run from the repository root:

```sh
git clone https://github.com/travoloney/Palouse_Plunders.git
cd Palouse_Plunders
cargo run --release --locked
cargo test --release --locked
```

## Controls

| Input | Action |
| --- | --- |
| 1 / 2 / 3 or menu cards | Fields / WSU Campus / Downtown |
| 4 / 5 / 6 or duration cards | 5 / 10 / 15 minutes |
| F / B or companion cards | Select Fox / Butch; other companions via menu |
| Enter or Start | Start run |
| WASD or arrow keys | Move |
| Hold left mouse | Manual aim; automatic aim otherwise |
| Escape | Pause / resume; return to menu on game over or victory |
| Enter while paused | Return to menu |
| 1 / 2 / 3 / R in upgrade screen | Damage / attack speed / movement / regeneration |
| 4–0, Q, E, Z, X, C, V, T, Y, U or click | Ability selection |
| Enter or Skip in upgrade screen | Skip a pending choice |
| M | Toggle background music |
| C or Continue at eligible victory | Extend the run five minutes |

## Features

- Three stages with procedural artwork, themed enemy rosters and map collision.
- Selectable run durations, waves, ordered bosses and different attack patterns.
- Automatic and manual aiming, ranged and melee abilities, frost and other status effects.
- Experience gems, level-ups, weapon slots, companions, medkits, regeneration and damage feedback.
- Camera tracking, animated effects and game-state menus.
- Background music, player/enemy damage sounds, XP sounds and level-up audio.
- Native Rayon parallel enemy updates with ordered result aggregation; sequential WebAssembly fallback.

This release integrates PR #83 (v0.2.5 gameplay with team audio and parallel processing). Player dash remains on the separate `player-dash` branch. The incomplete v0.2.7 geographic redesign is not included. Graphics are primarily drawn in code; map and sprite asset placeholders are intentional.

## Browser build

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --locked --target wasm32-unknown-unknown
```

The committed browser artifact is `docs/Palouse_Plunders.wasm`. Serve the `docs` directory over HTTP, for example `python -m http.server 8000 --directory docs`, then open http://localhost:8000. Do not open the HTML directly from disk. GitHub Pages, if enabled by the repository owner, can serve the same directory. Click the page to allow audio playback. Browser runtime behavior must be checked separately from successful compilation.

## Documentation

- [Project layout](docs/project-layout.md)
- [Programming paradigms](docs/programming-paradigms.md)
- [Enemy processing benchmark](docs/enemy-processing-benchmark.md)
- [Sequential versus parallel comparison](docs/sequential-vs-parallel.md)
- [Contributors](https://github.com/travoloney/Palouse_Plunders/graphs/contributors)
- [Issue tracker](https://github.com/travoloney/Palouse_Plunders/issues)
