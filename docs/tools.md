# Terra's shared tools

The tools outside the toy kit: the builders of the Earth's data that Adrift and the toys borrow, the
checks, and delivery. The kit, the toys' and Adrift's own tools have their table in `docs/kit.md` › The
tools. Read it before you build; add to it when you do.

**The rules**

1. **Picture your experience first.** Write down what the reader should see, touch and feel before
   reading this page, so what exists doesn't shrink what you picture.
2. **A tool that falls short is the tool's bug.** Fix it, extend it, or build a new one beside it.
   Never settle for less than you pictured because a tool can't do it yet.
3. **Keep this page true in the same commit.** A commit that adds a tool adds its line; a commit
   that starts using one adds its user; a commit that changes a limit changes it here.

The Xcode-built Terra (its Metal globe, workbench, packs, playground, previews and their tools) was
retired on November 13, 2026; it is whole on the branch `before-xcode-retirement-2026-11-13`.

## Data: builders from sources

Each reads public sources (named in its docstring) and writes a file the apps' manifests name.
Rebuild, never hand-edit.

| Tool | Writes | Run | Used by |
| --- | --- | --- | --- |
| Globe | `Globe/` (distance fields `geo.png`, `terrain.png`, `ids.png`, `globe.json`, fonts) | `python3 tools/globe/build.py <cache>` | Adrift, the toys (`manifest.json`) |
| Ground | `Globe/ground/` (twelve months' land, sea ice, sea floor), `regions.json` | `python3 tools/globe/ground.py <cache>` | Adrift, the toys |
| Night | `Globe/ground/night.jpg` (Black Marble) | `python3 tools/globe/night.py <cache>` | Adrift, the toys |
| Ocean | `Globe/ocean/OceanCurrents.png`, `OceanStream.png` (NOAA drifters) | `python3 tools/ocean/build.py <cache>` | Adrift |

## Checks and tests

| Tool | What it checks | Run | Where it runs |
| --- | --- | --- | --- |
| Linters | rustfmt and clippy `-D warnings` (host, iOS, wasm32), ruff, shellcheck, actionlint, SwiftLint, each stock but for the rules loosened with reasons in `ruff.toml`, `.swiftlint.yml`, `.github/actionlint.yaml` | `bash ci/lint.sh [rust\|python\|shell\|actions\|swift\|fix]` (pinned tools: `tools/requirements.txt` in `.venv`) | `lint.yml`, first in every workflow |
| Same pictures | every toy's plans and Adrift's scenes played in two checkouts, compared pixel for pixel: a dependency bump changes nothing on screen | `python3 tools/toys/same_pictures.py play <checkout> <out>`, `compare <a> <b>` | by hand (Linux, Mesa's Vulkan) |
| Opening times | each toy Terra holds: what a touch on its light does at once, then its warming (`Toy::warm`): its slices, the longest, all of it. A slice past a few milliseconds is a stall; the web's WebAssembly is two to three times slower, with one thread | `python3 tools/toys/assets.py terra`, then `cargo run -p terra --bin terra-open-times --release [-- <toy id>…]` (in `toys/`) | by hand (Linux, Mesa's Vulkan) |
| Whole frames | Terra's frames as a reader meets them: each toy's card raised and the toy opened as a touch would (warmed in frame-sized slices by the device's clock), played with a finger, left by the Earth mark; and the Earth turned. Each frame's CPU part (finger and update) and its drawing (encoded and waited for on lavapipe, which ranks the GPU-heavy toys against each other, not a phone's number); `--slow` prints each frame over 50 ms by its parts. Run twice: a first run holds Mesa's cold shader cache's seconds-long stalls | `python3 tools/toys/assets.py terra --link`, then `cargo run -p terra --bin terra-frame-times --release [-- --ppp 1 --seconds 6 --slow <toy id>…]` (in `toys/`) | by hand (Linux, Mesa's Vulkan) |
| Web frames | Terra on the web, each toy's page opened on its link and Open pressed, the opening watched and a finger dragged: every animation frame's callback (the WebAssembly's update and WebGPU calls) timed on the page's clock, the worst while opening and the 1-in-100 while playing. The drawing runs in SwiftShader, so the gap between frames is not the toy's | `xvfb-run -a node tools/toys/web_frame_times.cjs <url> [--webgl] [toy id …]` (a served web build: CI's `web` branch or `web_build.sh`) | by hand |
| The monkey (`check chaos`) | every toy: a seeded stream of everything a reader and a phone can do (taps, bursts, holds, drags, pinches, fingers left down, shakes, tilt, magnets, the sheet's switches, the demo, the app away and back, the phone turned, night, Reduce Motion, save and restore), failing on a panic, a NaN or infinity in what the toy says, a slow `Toy::new` or warming slice, a slow or spiky frame, or GPU memory or the Rust heap (toy-kit `heap.rs`, a counting allocator in the check builds) that keeps growing; resident memory is reported, judged only loosely (Mesa's lavapipe keeps the pages it touched). The budget is the kit's (`check_chaos.rs`) or the toy's `toy.json` › `perf`, with its reason. `--out` writes `chaos.json` | `cargo run -p <toy> --bin <toy>-check --release -- chaos [--seeds 1,2,3] [--seconds 30] [--out dir]` (in `toys/`) | toys.yml, every toy checked: gates Terra and the toys it holds, reports the rest |
| Flashes (`check flashes`) | photosensitivity: each plan played at 60 frames a second, every frame averaged into 8-point cells and measured as WCAG 2.3.1 and Ofcom count flashes: the screen changes when cells covering a quarter of 10° of the view (about 320 points on a phone) change together by a tenth of white's luminance, the darker under 0.8 (or on saturated red's own scale); a flash is two such changes, opposed, and more than three a second fails; patterns too (a quarter of a view's cells each flashing more than three times a second at their own phases: a checkerboard reversing). Small lights may blink as fast as they like, and a flock crossing a red sky isn't a flash. `--reduce-motion` plays every plan with it on; `--seconds n` plays a short plan on, left alone. The meter is toy-kit `flashes.rs` (no GPU; its tests are the definitions) | `cargo run -p <toy> --bin <toy>-check --release -- flashes <toy>/plans [--reduce-motion] [--seconds 60]` (in `toys/`) | toys.yml, every toy: gates Terra and the toys it holds, reports the rest |
| Every toy's monkey | the monkey run on every toy in turn, each toy's measures and verdict, for a change to the kit or many toys measured against every budget at once (and each `toy.json` ceiling tightened to what it takes) | `bash tools/toys/monkey_all.sh [seconds] [seeds] [toy ...]` (a quiet machine) | by hand (Linux, Mesa's Vulkan) |
| Fixed bugs, kept fixed | lines that would bring back a bug once fixed: a workflow without pipefail (a failure piped into `tee` passed), `pow(x, 2.0)` in WGSL (undefined below 0, NaN on a phone), a thread or the system clock in a toy's code with no wasm32 gate (the browser panics) | `python3 ci/regressions.py` | ci/lint.sh (lint.yml) |
| CI's plan | `ci_plan.py`'s decisions (what is checked, what is built, kit, apk) for ten kinds of push, on a made-up repository | `python3 tools/toys/ci_plan_test.py` | ci/lint.sh (lint.yml) |
| Switches everywhere | every toy Terra's doors open has `fn switches` and a `plans/switches.json` that turns one (row 358) | `python3 tools/toys/switches_check.py` | ci/lint.sh (lint.yml) |
| Museum cards | every toy Terra's doors open has `fn museum` with a look, a real-thing and a place label, each with an https link to the original; a sound label too once it is off voices_check's REVOICING list | `python3 tools/toys/museum_check.py` | ci/lint.sh (lint.yml) |
| No region left empty | the Earth on a 256 x 128 grid of land and sea and UN subregions (`coverage_grid.txt`, built from `Globe/geo.png`): each cell's great-circle distance to the nearest light in Terra's doors, failing past the ceiling in `ci/ceilings/coverage.json` (the farthest land and sea from a light, and the subregions with none), which only comes down; `--map` draws it | `python3 tools/toys/coverage_check.py [--report] [--tighten] [--map out.png [--add lon,lat ...]]` | ci/lint.sh (lint.yml); batch nine |
| A toy onto Terra's Earth | a new toy's light in one step: its crate in the workspace and Terra's dependencies, `manifest.py`'s HELD and `manifest.json`, its door in `places.rs`, its id in every Terra plan's known list, and a plan that opens it from its light | `python3 tools/toys/terra/register.py <crate> <Struct> --id .. --name .. --place .. --line .. --tint r,g,b --degree n --group <fn> [--taps n]` | batch nine |
| Schumann's coast | Schumann's vector display list (`toys/schumann/data/coast.bin`): the coast and borders traced from `Globe/geo.png` as polylines for a beam, and a coarse land map for where lightning falls | `python3 tools/toys/schumann/coast.py` | Schumann |
| Printer type | Huddle's line-printer characters (digits and marks cut from DejaVu Sans Mono Bold, sorted by ink) as WGSL constants | `python3 tools/toys/printer_glyphs.py > toys/huddle/src/printer_type.wgsl` | Huddle's printout, Nov 22 |
| Switch A/B | a toy played twice from one start, all rules on and each rule switched off, its frames 1 to 8 seconds on side by side with their difference: does each switch show? | `python3 tools/toys/switch_ab.py <toy> <rules> [--at T] [--after 1,2,4,8] [--restore json] [--then '[events]'] [--keep dir]` | by hand (Linux, Mesa's Vulkan) |
| Elkmont's moments | a check's film of Elkmont searched for each burst's brightest frame and the darkest between, so shots and critics see the flashes | `python3 tools/toys/elkmont/moments.py <check out dir>` | by hand, after a plan with a film |
| The Monarchs' long run | the Monarchs' simulation for many minutes on the CPU, no drawing, with switches cycled and shakes: each minute its states, any monarch stuck climbing or off the frame, and slots that disagree with the boughs | `cargo run --release -p monarchs --example long_sim -- <seconds> [c0\|c1\|c2\|g\|t]` (in `toys/`) | by hand, after a change to how they move or settle |
| Skyglow's night | Flagstaff from Mount Elden's lookout: the ground seen from the eye (AWS Terrain Tiles), the town's lamps and main roads (OpenStreetMap), the stars (Hipparcos) and the Milky Way (NASA's Deep Star Maps), the night's sidereal time | `python3 tools/toys/skyglow/build.py [--cache <dir>] [--skip-sky]` | Skyglow's `data/` |
| Skyglow's plans | every Skyglow plan played, each filmed one made an MP4 and a contact sheet | `bash tools/toys/skyglow/play_all.sh [plan ...]` | by hand, for critics |
| Skyglow's icon | `toys/skyglow/icon.png`, a cone of lamplight over a town | `python3 tools/toys/skyglow/icon.py` | Skyglow |

## Delivery

| Tool | What it does | Run |
| --- | --- | --- |
| Versions | Rust (`rust-toolchain.toml`, installed by `ci/rust.sh`), Xcode (`ci/xcode.sh`), crates (`Cargo.toml` + `Cargo.lock`), actions, Python (`tools/requirements.txt`); Dependabot's weekly grouped bumps | CLAUDE.md › Staying current; `.github/dependabot.yml` |
| SideStore | the source JSON listing every app's newest IPAs (`ci/sidestore_apps.json`) | `ci/sidestore_source.py`, `ci/sidestore_publish.sh`; `toys.yml` and `adrift.yml` after a release |
| Terra for the web | Terra's library as WebAssembly (`toys/terra-web`: the iPhone shell's calls for JavaScript) with its page and data, a directory any static server serves; `--shot` screenshots it headless (`webgpu_shot.cjs`). On `main` CI pushes it to the `web` branch, which the owner's site serves at an unlisted path | `bash tools/toys/web_build.sh [out-dir] [--shot]`; `toys.yml`'s `web` job |
| Terra for Android | Terra's library for Android (`toys/terra-android`: the frame core behind JNI) in the Kotlin frame (`toys/android`: Compose, Material 3), its data and icon, as `terra.apk` (signed with the debug key, so anyone can install it) | `BUILD=<n> bash toys/android/build.sh [out-dir]`; `toys.yml`'s `apk` job |
| Terra's Android icon | `toys/terra/icon.png` as an adaptive launcher icon: the dusk sky as the background layer, the flock in the safe zone as the foreground, and a themed (monochrome) layer; its output is committed, rerun when the icon changes | `python3 tools/toys/android_icon.py toys/terra/icon.png toys/android/app/src/main/res` |
| Terra in an emulator | Terra's APK installed and opened on an Android emulator or a phone on adb: the Earth, a toy (the intent's `toy` extra) and its sheet, screenshotted; fails if the app closes, never starts its toy, or logs a GPU error or a panic; and reports the frames' pacing with a finger dragged on the Earth and in the toy (SurfaceFlinger's present times: the median, the vsyncs missed, the worst) | `bash tools/toys/android_launch.sh <apk> [out-dir] [toy]`; `toys.yml`'s `apk` job |
| Every toy in a browser | Opens each toy of a Terra web build in Chromium's WebGPU (Dawn and Tint, stricter than naga: a derivative in non-uniform control flow is refused there, and the toy draws nothing) and reports its shader, validation and page errors, with a shot each; headed under xvfb, since headless loses the device. Run it on a toy whose shaders changed | `xvfb-run -a node tools/toys/web_toys_check.cjs <url> <out-dir> [toy id ...]` |
| Terra's visits | the endpoint each frame sends a time in a toy and its reaction to (no ids), a Cloudflare Worker with a D1 table, and how to read it to weigh the toys (`tools/visits/README.md`) | `tools/visits/worker.js`, `schema.sql`; deployed by the Cloudflare API |
| TestFlight | Terra (the toy app) for the internal testers: the store build (`STORE=1 toys/ios/build.sh terra`), held to an upload's needs, cloud-signed, validated, uploaded from `main` only; App ID, internal group "Team", What to Test (row 312) | `testflight.yml` (Run workflow, Upload ticked, on `main`); `tools/toys/check_store.sh <app>`; `tools/toys/testflight.py register\|testers` |
