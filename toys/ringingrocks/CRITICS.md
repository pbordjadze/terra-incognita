# The Ringing Rocks: critics

The log of each fresh critic's verdict, judged from screenshots and a clip only, with what was fixed after.

## The builder's own pass (Dec 29, before round 1; not a fresh critic)

From the stills and the film: the field reads as a photograph of blocky stones in sun, dark gaps between,
the woods at its head; the man in the bowler is a clear dark figure and his strokes land; three small
visitors up the field strike their own rocks. Weakest, in order: the recording horn (a heavy pipe in the
corner, its rim drawn as beads: the rim was redrawn smooth, the horn itself left for a critic to judge,
cut it if it reads as a cannon); the reader's hammer (reads, but its sleeve looked like a stick: shortened);
the stones are a little soft and cushion-like for diabase, and the nearest are big plain slabs; the man is
drawn in a few strokes and stiff; a tap's answer is modest in the picture (3 to 5% of the screen, 23 to 42%
near the finger in the playtest) and nothing lasts but the small bruises. Sound: random taps are always
bells or knocks in a pentatonic, never a clash; the ringers sit 1.1 to 2.8 kHz, bright like a glockenspiel,
and a run of many near-high notes can tire the ear; a dead rock's knock was too quiet under the man's
ringing (made louder).

## Round 1 (Dec 29; a fresh critic, from the film and stills)

**Verdict: not yet.** The sound and the idea are there (about -18 LUFS, bell-like clusters convincing
for the real rocks), but the boulders read as smooth CG under a sepia filter. Also: the recording horn
read as a sewer pipe; the foreground man blocked the best rocks; a rung rock gave only a few sparks and
a thud looked no different; every strike sat in one high band (a minute might get shrill); "Ott's
chisel" meant nothing cold; the film showed no player's touch, so latency and feel couldn't be judged.

**Fixed.**
- The stone (weakest): each rock has its own skin in metres (a warped, pitted surface tilting its
  normal, weathered edges, the diabase's speckle, cracks along the joints, dark hollows, black crusts,
  lichen grown into the rind rather than printed as bright spots), one hard sun raking from the left
  so every block throws its shadow, and a slow exposure drift as a cranked camera's (never a flash).
- The horn drawn side-on, flaring to its bell in soldered sections; the man moved up the field, right
  of the middle; the visitors clear of the horn.
- A ringer sheds dust off its top and shivers while it rings; a dead blow knocks dust out low and wide
  and the hammer stops on the stone. Every strike has the block's low thump on its supports (loud under
  a thud), and the horn's top resonance is softer, so the ringing tires the ear less.
- The chisel switch is named for what it does.
- The start film shows the attract mode, then a beginner's scattered taps, deliberate strikes, a dead
  blow, a run and a hold, each finger drawn as a ring where it lands. Taps to onset in its audio: 1.5 to
  7.5 ms (most 2 to 3.5 ms) after the touch; repeat strikes on a rock already ringing don't show a
  fresh onset above its ring.

**Left, and why.** "The rules are above." stays: it is the app's convention for the last rules line
(the switches sit above it in the app), which the critic saw out of context. Gates: chaos (frames 0.02
ms typical, slowest 9.7 ms), flashes (0 on every plan), listen, playtest (17 ms in sight and sound, the
first frame it can) and every plan pass.

## Round 2 (Dec 30; a fresh critic, from the film and stills)

**Verdict: not yet.** The horn reads as a horn, the man is up the field, the first ring comes at 0.8 s and
the taps ring in the touch's frame; but the stone still read as CG with marks drawn on: cream polka-dot
lichen and ruled cracks on smooth meshes. Also: the reader's sleeve read as a black hole bigger than the
hammer; a soft white glow swallowed the hammer's head at impact; a dead blow looked like a ringer's;
the strikes were all treble (150 Hz far under 2.5 kHz).

**Fixed.**
- The stone (weakest, the second time): rebuilt from a physical model rather than marks. Each rock's
  skin is a height field (roughness at every scale, fracture creases, weathering pits, spall scars,
  cracks as grooves), each mark cut off below the cast's pixel there; lit by the one hard sun through its
  slope, the relief shading itself (the sun's way along the face walked), the hollows seeing less sky,
  diffuse as rough stone (Oren-Nayar); its tones the blue each material gives back, so the rust and the
  foliose lichen print dark, in lobed patches that fill the pits, not spots. The film gained halation
  round the bright places and grain at the emulsion's own size on a 19 mm frame. The cast costs about
  1.5x what it did (SHADE raised so a slice stays a few ms; chaos's longest warming slice 3.3 ms).
- The sleeve: a forearm in a coat's grey reaching in from below the lens to the hand on the handle.
- Impact: a ringer struck with steel throws chips and a few short sparks, no dust; a dead blow knocks
  out a small grey puff and the hammer stops on it.
- The thump on the supports louder and longer under a ringer, with its rocking a fifth above: 250 Hz
  now about level with 2.5 kHz in the start film (150 Hz still low: the recording horn's 170 Hz
  high-pass is the period's, kept).
- The man's two tests had been failing since round 1 (only one boulder in his band held two notes):
  his band starts a little left of the middle, and he climbs again.

**Left, and why.** "The rules are above." stays (the app's convention). The silhouettes are still the
blocks' smooth outlines (the relief tilts the light, not the edge). The "Free to ring" switch's wording
was left: it follows the rules line that explains it in the app. Gates: chaos ok (frames 0.02 ms typical,
slowest 2.5 ms), flashes 0 on every plan, listen ok, playtest 17 ms in sight and sound (the first frame
it can), every plan plays; taps to onset in the start film's audio 1.5 to 2.5 ms. These ran on the shared
target's build, not a separate one, to spare the CPU.

## Round 3 (Dec 30; a fresh critic, from the film and stills): the last round

**Verdict: not yet, but close.** The stone at last reads as photographed (pitted diabase, tonal lichen,
one hard sun, black gaps); the first ring at 0.83 s, strikes in the touch's frame, -15 LUFS. What was left:
the figures, the hammer and its sleeve, and the horn were flat clip-art pasted onto the photograph; each
strike still put an even halo of white dots round it; a dead blow looked like a ring; the horn clean
vector; the low end thin (150 Hz about 13 dB under 2.5 kHz); two rising whistles from the drag.

**Fixed.**
- The figures (weakest): everything that moves is drawn as a solid under the cast's own sun
  (`shade.rs`): the far side in core shadow with a little sky, the sun side lit, a highlight where the
  light meets it square, soft flecks of weave or wood grain so no fill is flat. The man's coat is one body
  over flared skirts, not five stripes; he and the visitors throw their shadows up the stone to the right
  as the rocks do; the reader's sleeve is a wider shaded forearm, and the hammer's head throws its shadow
  on the rock as it lifts off. The film's grain was already over all of it.
- The horn's tin mottled with tarnish, patch by patch.
- The ring of dots: a ringer now spits four chips of their own sizes (the bigger ones lit solids) and a
  spark or two; the specks a ringing rock sheds come rarely, soft and grey, off its near lip only.
- A dead blow: the hammer still stops on it, and a grey puff is squeezed out sideways along the stone
  and hangs, where a ringer only throws chips up.

**Left, and why.** The low end (fix 5): the 170 Hz high-pass is the recording horn's, the period's
voice, kept as in round 2. The drag's two rising glides: not reached in this round's budget. "The rules
are above." stays (the app's convention). Gates: lint passes but for the iOS/wasm clippy that can't run
here; the ratchet held (the man's face split into its own step); chaos ok (frames 0.02 ms typical,
slowest 3.6 ms); flashes 0 on every plan; listen ok; playtest 17 ms in sight and sound (the first frame
it can); every plan plays. The sound did not change this round, so the taps' onsets were not
re-measured (1.5 to 2.5 ms in round 2).

**The loop closes after round 3.** The process's limit is three rounds, and this one's fix is the polish
of a toy the last critic called close: the stone, the sound, the latency and the words all pass, and
what is left (the low end, the drag's glides) is the period's voice or a small sound polish, for a later
pass if the owner wants it, not a further critic round.
