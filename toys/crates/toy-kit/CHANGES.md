# toy-kit's changes

One line an addition, newest first. A consumer pins a tag (`toy-kit-v0.<minor>.<patch>`, docs/kit.md):
a patch never changes a public signature; a minor may, and its lines say how to move.

## v0.3.0 (unreleased)

A minor: every toy builds unchanged (`Toy::demo` has a default), but the hand moves differently, and a
shell must move to the one frame core.

- **How fast it really runs** (Dec 29, 2026): `gpu::timer` times each frame on the GPU in the frame core (two empty compute passes with timestamps, read back without waiting; the device asks for `timestamp-query` only where the adapter has it), and `play::Play` gains `gpu_ms`, `gpu_slow_ms` and `hot`; `In::Heat { level }` (0–3) is the frame's thermal state; `Host::gpu_time`.
- **How toys are played** (Dec 28, 2026): `play` measures every held toy at the `Host` (touches, the sheet and demo, switches, frame rate) onto `chrome::Visit`, which gains `left`, `wait_ms`, `screen` and a flattened `play::Play`; `Ctx::round_over` and `Ctx::linked` for games; `Toy::take_notes` and `Out::Note` (a host's cards, sessions, troubles: `play::Note`). A frame sends a visit's or a note's object on as the kit wrote it. `Host::send` measures and then applies (`apply`).
- **Seats and rounds** (Dec 28, 2026): `seats` (one to six people round one screen, each finger kept in the seat it
  came down in, each seat's own upright frame) and `rounds` (a match of rounds to a score, against, in turns or
  together, with events, tally marks' places and a save that survives a new clock), for games on one screen.
  Additions only.
- **The kit's invariants** (Nov 30, 2026: steam press 3). The frame core gives a toy the platform's clock from its
  first reading (`frame::Origin`: 1 s, then counting), so a phone up for weeks no longer hands shaders an f32 time
  that steps in sixteenths of a second; `In::time` and the new `Frame::shaken` are rebased the same way (the
  iPhone's `toy_shaken` calls it). The demo lifts its ghost fingers under Reduce Motion and when it ends in the
  frame a stroke began (after a jump of the clock): none is left down in the toy. `Host::audio` holds what
  reaches the speaker to -1..1 and makes a NaN silence, and is silent at no channels or a rate under 1 kHz;
  `Host::opened` makes a decoded file's NaNs silence and drops a file without a rate; `Host::press` drops an
  index past `Toy::buttons`; `Host::update` keeps its last time for a NaN; `Host::resize` keeps its scale for 0
  or NaN; the chrome leaves out a label with a NaN and puts a button with one at 0 (no `null` in its JSON). The
  voices' filters and oscillators come back from one bad number (`voice::settled`), the ladder no longer panics
  at a rate under 22 Hz, a struck bell of no decay no longer divides by zero, `Stroke::at` takes an empty path,
  `Disc::unproject` a NaN point and `Clock::year_day` a day just under 0. The monkey now listens to the toy's
  sound, reads its label and chrome, presses the frame's controls (`In`) and holds a save given back to saving
  the same; `src/invariants/` holds the kit's property tests (`INVARIANT_CASES`, `INVARIANT_SEED`).
- **Android's frame** (Nov 30, 2026). `toys/terra-android` puts Terra on the frame core behind JNI, and `toys/android`
  draws the chrome in Compose and Material 3 (a standard bottom sheet for `Sheet`, tonal buttons for the mark and
  `Chrome::back`, the system's back as `In::Back`). `Frame::instance` and `Frame::set_surface` take a window
  remade under the toy (Android's comes and goes with the app); the kit builds wgpu with Vulkan and OpenGL ES there.
  `Gpu::alpha_mode` is the surface's opaque mode where it has one, else its first (an Android surface often offers
  only `Inherit`, and configuring `Opaque` there left the surface unconfigured): a `Gpu` built by hand copies it.
- **A snapshot for a share** (Nov 30, 2026). `Frame::snapshot` draws the toy again offscreen and reads it back
  (native only), exported as `toy_snapshot` for the iPhone and `TerraNative.snapshot` for Android.
- **The iPhone's own controls** (Nov 22, 2026). `toys/ios` sends `In::Frame { native_chrome: true }` and draws the
  chrome in UIKit: a glass back button and the left edge's swipe for `Chrome::back` (`In::Back`), a glass info
  button for the mark (its amber dot), and the sheet as a system sheet (`Sheet.swift`: fitted and undimmed, the
  origins pushed onto the rules). The kit's own glass sheet in `main.swift` is gone; the Linux check still draws
  it (`shell_text.py`).
- **One frame core, the chrome as data** (Nov 22, 2026: Terra native on every phone). `frame::Frame` drives a
  toy on any platform's `wgpu::Surface` (the iPhone's `shell.rs`, the web's `toys/terra-web`, Android next);
  everything around the toy is `chrome::Chrome` (its name and place, the mark, the sheet with its switches
  and style's credit as fields, the demo's line, the postcard, the screen reader's buttons, the way back,
  the senses it wants), read as JSON when it changes; `chrome::Out` carries haptics as intents
  (`Ctx::feel(Haptic::Thud)`; `ctx.haptic()` is a tick) and a file asked for; the frame sends `chrome::In`
  for what the reader did. New `Toy::about`, `back`/`go_back` (a frame's back button and Android's back
  gesture) and `senses` (a frame runs only those: a shake by default). `In::Frame { native_chrome }`
  stops the kit drawing its mark where the frame draws its own. The C ABI keeps the pixels, fingers,
  senses and sound and replaces the twenty text calls with `toy_chrome`, `toy_events` and `toy_send`;
  `Ctx::take_haptic` is `take_haptics`. `<shot>.shell.json` now holds the chrome.

- **A film of a toy's scene** (`film::Film`): the toy draws its scene only when a new drawing is due, its own
  `fs_surface` reads it into a grid of cells (one R8 texel each) and its `fs_main` draws them once a drawing, shown every frame; with
  a prelude of the uniform, the textures and the full-screen triangle. Moved out of The Wave's BEFLIX film for
  Bats' pinscreen.
- **What the phone feels** (`Sensors`, `ctx.sensors`): which way is down (gravity), the calibrated magnetic
  field through the phone and the compass heading, each None where there is no such sense, with
  `downhill()` and `field_on_screen()` in screen directions. The iPhone shell sends them from the same Core
  Motion stream as the shakes (`toy_sense`, no permission), the web from `devicemotion` and the compass
  (`Shell::sense`); Terra hands them to the open toy. Plans give them as `gravity`, `field` and `heading`
  events, eased over `for`. Written for Magnet Marsh and The Delta.
- **Shakes from the motion** (`shake`): a shell now feeds the device's own acceleration (`toy_motion`, the
  web's `motion`) and the kit tells a shake from a few hard jolts, because iOS's shake event never reached
  a toy (it needs Shake to Undo on and the view first responder). `toy_shaken` takes the time, so the
  system's shake and the motion's land once; `Host::shaken` and `Host::motion` are the shells' way in.
- **One mark, one sheet** (painting-company row 355): the info, rules, origins and switches marks are one
  mark (three dots) that opens a sheet: the rules, the rules as switches under them, and the buttons "Show
  me" (the demo) and "Where this comes from" (the origins). Switches stay as the reader leaves them when the
  sheet closes, and the mark wears an amber dot while one is off. `Toy::label` places words over the frame
  (Terra's postcard). The C ABI drops `toy_rules_spot`, `toy_origins_spot`, `toy_switches_spot` and
  `toy_switches_open`, changes `toy_info_open` to the mark's tap, and adds `toy_demo_open`,
  `toy_sheet_more` and `toy_label`; a shell must follow (toys/ios, toys/terra-web). Plans: `"tap": "rules"`
  and `"switches"` are the mark's place, and `"show": "demo"` / `"origins"` presses a button.
- **Terra on the web** (toys/terra-web): `wall_clock()`, seconds since 1970 (a browser's WebAssembly has
  no clock of its own; the web shell sets it with `set_wall_clock`), for any toy that reads the date;
  `set_log_sink` sends the log's lines (and the launch's steps) to the browser's console. New; nothing
  else changes.
- **A field** (painting-company row 327, Bubblers and Barchans): `field::Field`, a grid of four numbers a
  cell written on the CPU and drawn by a full-screen fragment of the toy's own, uploaded as Rgba16Float
  (`field::half`). New; nothing else changes.
- **A sound file of the reader's own** (painting-company row 250, Screw): `Toy::wants_file` (the shell
  shows the Files picker), `Toy::opened(ctx, AudioFile)` (decoded: AVAudioFile on the device,
  `AudioFile::wav` in a plan's `"open"`), `Toy::title` (a quiet line at the top, in the system's text;
  `shell_text.py` draws it on the check's shots) and `Toy::plays_music` (the playback category). All
  default to nothing. The C ABI adds `toy_wants_file`, `toy_opened_audio`, `toy_title`, `toy_plays_music`.

- **One globe camera, Adrift's gestures** (`globe::Hand`; Paul, Nov 3: "all the globe ones should
  share the two finger rotate"): the drag keeps the place it took under the finger (a trackball over
  the poles), after an 8-point slop, so a tap never turns the globe; a fling glides on Adrift's decay
  (`globe::feel`); two fingers pinch about what they hold and, turned, roll the orb about it (the
  twist); Home (pinched out past the least zoom and let go, three fingers swiped up, or
  `Globe::home()`) flies the short way to `hand.home` and lands upright. `Globe::set_home()` takes the
  opening view; `hand.busy()` says a finger, fling or flight has the camera (a toy's autopilot waits);
  `hand.reduce_motion` (no fling, Home a cut). To move: call `globe.set_home()` once the opening camera
  is set, and set `globe.hand.reduce_motion` in `settings`.
- **The info mark** (`info`; Paul: a tiny "info" button that explains what the app is, briefly and
  visually): `Toy::demo(&self, ctx) -> Option<info::Demo>` (default None: no mark). The host draws a
  small mark bottom right; a tap plays the demo's strokes as real touches on the live scene under a
  ghost fingertip, with its one line (`host.info.line()`, set by the shell in the system's text); a tap
  anywhere closes it. `Globe::spot_for(places)` aims a stroke at a place in view. A plan taps it as
  `"tap": "info"`. The C ABI adds `toy_info_spot`, `toy_info_line`, `toy_info_open`.
- **The origins mark** (painting-company row 219; Paul, Nov 4: one button for the rules, "a separate
  button can explain where those rules came from"): `Toy::origins(&self) -> Option<info::Rules>`
  (default None: no mark), the science and history behind the rules and a dimmer note of what is real
  and what is made up, so `rules()` can be the rules alone (a `Rules` note may now be empty). An
  asterisk beside the "?"; same card, same closing tap; a plan taps it as `"tap": "origins"`.
  `Toy::card_at_top(&self, ctx) -> bool` (default false), asked as a card opens, hangs it from the top
  instead of over the marks. `info::Info::route` and `draw` take `info::Marks` in place of two bools.
  The C ABI adds `toy_origins_spot`, `toy_origins_text`, `toy_origins_open`, `toy_card_at_top`.
- **The rules mark** (painting-company row 214; Paul, Nov 4: "a second button with just a tiny bit
  more detail. Just the rules"): `Toy::rules(&self) -> Option<info::Rules>` (default None: no mark),
  the few rules that make what is on screen, a line each, and one line of what is real and what is
  drawn. A "?" beside the info mark; a tap shows them (`host.info.rules()`, set by the shell in the
  system's text on a dark glass over the live scene); a tap anywhere closes them; no timer. A plan
  taps it as `"tap": "rules"`. The C ABI adds `toy_rules_spot`, `toy_rules_text`, `toy_rules_open`;
  `Info::route` and `Info::draw` take `has_rules`. The check writes the shell's text beside a shot
  (`<shot>.shell.json`) and `tools/kit/shell_text.py` draws it on.
- **Launch steps in toy-log.txt**: `toy_kit::step(what)` logs a step with the memory iOS says is
  left; the kit logs its own (device, globe textures, the toy starting, the first frames, a lost
  device).

## v0.2.0 (unreleased)

Additive: every toy builds unchanged, and every toy's plans render the same PNGs and WAVs as before
(`tools/kit/same_renders.sh`). For the library half (features, lifted modules) that was checked on
all seven toys against kit-check d6f17ad: 26 plans, 4569 PNGs and WAVs byte-identical; Mold's 4
plans (it races GPU atomics) within its own run-to-run noise by `tools/kit/render_noise.py`.

- **A git dependency** for other repositories, with its own version (`version = "0.2.0"` in its
  Cargo.toml; the toys keep the workspace's 0.1.0). Its other fields still inherit the toys'
  workspace, which cargo resolves inside a git checkout: `tools/kit/consumer_check.sh` builds a
  throwaway crate outside this repository against a ref.
- **The `globe` feature** (default on): `globe` (`Globe`, its passes, `globe::wgsl`) and
  `gpu::Textures` (the globe's NASA-derived files) build only with it. `default-features = false`
  builds the kit without them; `gpu::Texture`, `gpu::textures::decode`, `View`, the geometry in
  `model` and everything else stay.
- **The `web` feature**: `web::run::<T>(canvas_id, key)`, a WebGPU shell for wasm32 (one canvas,
  pointer events, the sound from the first touch, `save`/`restore` through localStorage, a haptic as
  `navigator.vibrate`). Its dependencies (wasm-bindgen `=0.2.130`, web-sys, js-sys,
  wasm-bindgen-futures, console_error_panic_hook) are wasm32's alone, so a native build is the same
  with or without it; on wasm32 wgpu takes `webgpu`. `check` isn't built on wasm32.
- **From busquets' copy of the kit** (pbordjadze/busquets `crates/kit`, written on toy-kit 6bf0613;
  same author, MIT), lifted as they were: `paint` (`Painter`: soft discs, rings, round-capped strokes
  and glows in one instanced draw a blend; `Shape`, `pm`), `backdrop` (`Backdrop`, `BackdropParams`,
  `PRELUDE`: a full-screen fragment of the toy's own over a camera and eight parameters), `layer`
  (`Layer`: a screen-sized texture that keeps what is painted into it, laid over the frame),
  `sound` (`Bells`, `Note`, `pentatonic`: struck FM notes and a low bed), `web` (above) and
  `check::main_with::<T>(name, &args)` (the check's command line from arguments given, without the
  program's name; `check::main` now calls it with the process's). They use the kit as it now is:
  their textures and buffers made through `wgpu` directly aren't counted in `budget::kit_bytes`, only
  in the GPU's total.

**Moving from a vendored copy** (busquets' `crates/kit`): delete the copy and depend on the tag,

```toml
toy-kit = { git = "https://github.com/pbordjadze/terra-incognita", rev = "85b00e81298a1bd3014e29ca5d9b1cbe80675a25", default-features = false }
# 0.2.0 is that commit; once the tag toy-kit-v0.2.0 exists, tag = "toy-kit-v0.2.0" says the same
# and, in the web crate: features = ["web"]
```

`default-features = false` leaves the globe and its data out. The crate is `toy_kit` (`use kit::…`
becomes `use toy_kit::…`, or `kit = { package = "toy-kit", … }` keeps the old name). Everything the
copy had is here under the same paths and signatures; what it lacked and now gets: `gpu::Texture`,
`gpu::View`, `model`'s geometry, `budget` (the iPhone's limits under `KIT_IPHONE_LIMITS=1`, GPU
errors fatal in the check), the check's places by name, touch check, play-all, clip, loudness and
`--stretch`. Two behaviours differ from the 6bf0613 copy: on a surface (the device, the web) a GPU
validation error is logged through `toy_kit::log` instead of wgpu's default panic (headless it is
still fatal), and `Gpu::new` on a surface logs the adapter's limits there too.

- **Touches must do something** (`check.rs`): after a plan is played, every finger event (`tap`,
  `hold`, `drag`, `pinch`, `down` with its moves and up) is played again without it in a shadow run on
  the same clock, and compared 0.4 s after it began and ended. One that changed nothing prints
  `WARN: <kind> at t=… did nothing` and is counted on a `touches:` line; `"strict_taps": true` in a
  plan, `KIT_STRICT_TAPS=1` or `--strict-taps` makes it `EXPECT FAILED` and fails the check; an event
  that is meant to do nothing says `"inert": true`. A control shadow says whether the toy is
  deterministic; one that isn't is judged within 80 points of the finger against its own noise
  (`may have done nothing`). Opt-in (a plan plays 1.5–3× longer): `KIT_TAP_CHECK=1` or `--tap-check`, set in `toys.yml`; `--no-tap-check` turns it off. `check::Options`,
  `check::Report`, `check::play_with`.
- **Places by name** (`check.rs`, `lib.rs`, `globe/`): a plan's points (`tap`, `hold`, `drag`'s ends,
  `pinch`'s fingers, `down`/`move`/`up`) may be a name, `"tap": "whale"`, from the new
  `Toy::anchors(&self) -> Vec<(String, [f64; 2])>` (default: none), or `{"lonlat": [lon, lat]}`,
  through the new `Toy::project(&self, [f64; 2]) -> Option<[f64; 2]>` (default: None; a toy with a
  globe returns `self.globe.point(lonlat)`, the new `Globe::point`). Resolved when the event starts;
  a place that doesn't resolve fails the plan. `check::Place`, `check::Places`, `check::resolve`;
  `Event` gains `inert` and `places`.
- **play-all** (`check.rs`): `<toy>-check play-all <dir or plans…> <out> -j N` plays many plans in
  one process, the GPU made once, on N threads (default: the CPUs); a line a plan (`ok`/`FAIL`), each
  plan's lines in `<out>/<plan>.log`, exit 1 if any failed. `check::play_all`.
- **clip** (`check.rs`, `tools/kit/clip.sh`): `<toy>-check clip <plan> <out.mp4>` renders the plan's
  whole length at 1080×1920, every frame at 30 fps, with its sound, and encodes it H.264 high, yuv420p,
  AAC 48 kHz, +faststart. `check::clip`.
- **Loudness** (`check.rs`): a plan with sound prints `loudness … LUFS integrated, RMS … dBFS, peak …
  dBFS` (ITU-R BS.1770). `check::loudness`.
- **Stretched shots** (`check.rs`): `--stretch` writes `<shot>.stretch.png` beside each shot,
  contrast-stretched (luminance's 0.5th to 99.5th percentile over the whole range), to find faint
  panels and seams. `check::stretch`.
- **Launch safety** (`budget.rs`, `gpu/`, `shell.rs`): `KIT_IPHONE_LIMITS=1` requests the device as an Apple7 iPhone would get
  it (limits from wgpu-hal 26's Metal backend, no feature a phone lacks); a GPU validation error is fatal
  in the headless check (still logged, not fatal, on the device); `KIT_MEMORY_REPORT=<file>` writes the
  GPU's peak bytes; `Gpu::texture` and `Gpu::buffer` count what they make (`budget::kit_bytes`); the
  device's log gains the GPU's limits and the memory available before and after the toy starts. A toy's
  own `device.create_*` still works and is counted only in the GPU's total. `tools/kit/launch_check.py`
  uses it all. No public signature changed.
- The command line: `--stretch`, `--strict-taps`, `--no-tap-check` take no value (the other flags
  still do).

## v0.1.0

The kit as the four toys first stood on it (Nov 2, 2026): the toy's life, the GPU, the globe, the
data, the sound, the device's C ABI and the headless check.
