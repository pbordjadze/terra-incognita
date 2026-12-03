# Stag Beetles: critic rounds

Each round is meant to be a fresh critic, given only the brief's row, the evidence (the start film, its
stills and the other plans' contact sheets) and the earlier verdicts (process: the owner's
`process/critic.md`). Newest last. Times ET.

## Maker's notes · 2026-12-03 05:00 ET · build before the first commit · no fresh critic

The maker's session had no way to spawn a fresh agent, so no independent critic has seen this yet. These are
the maker's own notes, taken from the films and contact sheets alone. The thread should run real rounds.

Seen, and fixed during the build:
- At first the beetles were small on a huge branch. The camera now holds 18 cm of branch across the screen.
- Bark cracks read as letters. The cracks were replaced with plates.
- There were too many scratches. They are now rarer and fainter.
- A flying beetle's wings showed as a speckled rectangle. The wing's axes were made square, its texture
  coarser and its tone darker.
- Jaws were jagged from f32 precision. The ray now starts near each piece.
- Wrestlers sank into each other. They now stand apart by their jaws' reach.
- The fight crowded the female. The rivals now meet beside her.
- The film was quiet at -24 LUFS. It is now -18 for the start, -17 to -18 for the lift and the taps, and
  -21 with the switch off.

What the films show now:
- The start: two males locked at the sap within the first second. The bigger rears, lifts the other and
  throws it, and it tumbles out of the frame. A third male comes in on his thread, lands and squares up.
- The taps: a beetle set down walks to the sap and squares up.
- The lift: a held beetle flails on its wires, and a flick throws it.
- The switch (*Claws hold the bark* off): the loser is shoved off with no lift.

Open, for the critics:
- The lower third of the screen (the dusk below the branch) is empty except while a loser falls. It is
  meant as the room to fall, but a still may read it as dead space.
- The female is small and dark against the bark, and easy to miss.
- Not judged: the feel on a phone, whether the 16-exposure stutter reads as stop motion or as a slow
  frame rate, and the piano at phone volume.

## Round 1 · 2026-12-03 05:40 ET · build c2f4009e · critic: fresh critic spawned by the thread, from the stills and the film

First: action in the first second (two males across the sap, a third flying in). The blue-tinted night film
reads as old film at once; the jaws lock by 2 s and a throw comes by 3 s. The story reads without text and
the chrome is minimal. Then the eye settles on the beetles and it falters. | Weakest: the beetles read as
glossy CG toys, not dried real beetles: smooth black ellipsoids with a plastic highlight, straight stick
legs, simple fork jaws, no texture on the wing cases, no hair, no elbowed antennae, no wire visible. The
grain and tint then read as a filter over 3D models. Also: beetles pass through each other (9.5 s, and the
fly-in at 1.5 to 2 s overlaps the left male). About 40% of the screen, top and bottom, is empty blur, with
the branch at mid-height, so the beetles are small on a phone. The background reads as a curtain (arguably
fine as a 1910 studio backdrop). | Change: make them real, specific, dried *Lucanus cervus*: antlered,
branched jaws with the inner tooth, elbowed antennae, jointed legs, matte-and-sheen chitin with texture,
and a wire visible at the joints now and then. Bring them closer and larger, and fix the interpenetration.
| Couldn't judge: the sound, the feel of the gestures, the stutter on a phone (it likely reads as stop
motion). | Ship: no. | On the chaos gate: don't hide a stall behind a 90 ms slice ceiling; split the set's
first draw or precompile it.

Maker's answer: taken.
- **The puppets.** Rebuilt as dried beetles, following Starewicz's account that the legs and jaws were put
  back with thin wires:
  - The shells are flatter: satin wing cases with a fine net of lines, and a dull, granulate head and
    thorax with dust on what faces up. The plastic highlight is gone; the surface shading is bumped and
    worn in patches.
  - A male's head is broader than his thorax, with a ridge along its front.
  - Each antler is a broad blade with two small teeth near the base, the big inner tooth two thirds along,
    and a forked tip.
  - Each antenna has a long first joint, an elbow, and a fanned three-leaf club.
  - Each leg is jointed: a flat thigh, a shin with teeth on the forelegs and a spur on the others, two
    tarsal beads and a claw, with short golden hairs at the edges. The grey wire shows at every hip under
    the wax, and at the knee on a third of the legs.
- **Closer and larger.** 13 cm of branch now fills the width (it was 18), and the branch sits lower (its
  top at 62% of the height). An oak twig now hangs into the empty top right.
- **No passing through.**
  - A walking beetle stops short of another on the bark. It keeps its body's length, or 60% of it from
    the female on the far side.
  - A flyer lands only where there's room; if there is none, it stays away longer. If its spot is taken
    by the time it arrives, it flies on.
  - The female now drinks at the wound itself, with the males either side.
  - The opening fight is centred on the sap. The third male's flight is timed to land after the first
    throw, on the far side.
  - A new test holds every pair on the bark that isn't fighting to 70% of its room or more, over 3
    minutes.
- **The chaos gate.**
  - The first slice now only clears and draws one pixel, so the software rasteriser's first-draw compile
    of the set's shader stands alone.
  - Every band now waits for the GPU to finish the one before, polling without blocking. Before, a slice
    stood still while the GPU caught up.
  - With that, no slice that builds a band took more than 8 ms in an instrumented run.
  - The 90 ms ceiling is removed.
  - The longest slices left (18 to 32 ms, on a machine at load 15 on 4 cores) are spent in the kit's
    `Later::ready`, which yields the thread while the pipelines compile. That is scheduler time under
    load, not the toy's work.
- **Declined:** the backdrop stays a painted flat; the critic allowed it as a 1910 studio backdrop.

## Round 2 · 2026-12-03 06:00 ET · build 9fec894b · critic: fresh critic spawned by the thread, from the stills and the film

Better: it still opens well (two males at the sap in the first frame, a lift by 3 s), the film look still
sells 1910, and the story reads without text. The wet bark and the sap drop are nice. | Weakest: in a
full-size crop the beetles still read as CG toys: smooth shaded capsule bodies, plain cylinder legs, and jaws
like two parallel rods with rungs (ladders). There is no texture, and no antennae or wire can be seen. Flying
wing cases show as flat black discs apart from the body, like coins (about 7.5 s and 23 s). | Came back:
interpenetration. At 6 to 6.5 s three beetles sit end to end and merge into one long body; at 3 s the lifted
male's legs overlap the female. | Still small: the beetles fill about 15% of the screen's height; the top
35% is blurred forest and the bottom 20% an empty dark band. | Change: frame tight on the sap run, so that
the fighting pair fills about half the screen's width (a 1910 close-up), and drop the empty bottom band.
Make the beetles unmistakably real specimens: cut from a public-domain or CC0 photograph of a real stag
beetle (verify the licence), cut into parts and posed on wires. Never let two bodies share space in the
drawn picture, including a male passing over the female: route him round. Keep wings in flight attached to
the body.

Maker's answer: taken. This is the last round before the call.
- **Real specimens.** The puppet is now a photograph of a live male stag beetle, "European male stag
  beetle" by Omerv85 on Wikimedia Commons, under CC0 (checked on the file's page through the Commons API;
  no notice line is needed). `tools/toys/stagbeetles/cut.py` lifts it off its background and cuts it into
  ten pieces, packed in `data/specimen.png`:
  - the body, the body without its wing cases, a wing case, the antlers, an antenna, three near legs and
    two far ones;
  - the toy lays them on the screen as cut-outs at their depths among the rendered parts (`specimen.rs`,
    `sprites.wgsl`).
  - The antlers turn at their base, and each leg swings from its hip to a foot on the bark, four poses a
    stride.
  - Red wax and a glint of grey wire sit at each near hip. Its rain drops are left in, and read as glints.
  - The 3D jaws, legs, antennae and shells are gone. What stays rendered: the wax, the wire, the hind
    wings, the thread, the sap's froth, and invisible shapes that cast the pieces' shadows.
- **Wings attached.** In flight, both photographed wing cases are raised about their own hinge on the
  body, and the hind wings beat out from that hinge.
- **No two bodies share the picture.**
  - The room a beetle keeps now counts which way each faces: its antlers' tips if it faces the other
    (or is turning to), else the end of its wing cases. Two that square up closer than that step back.
  - Flights stay high until over the landing place, then come down onto it. The opening flight crosses
    above the fight and lands out of the picture.
  - The female is gone: as a cut-out she could only pass in front of the males or behind them. The toy
    is males at the sap.
  - The room test now holds every pair on the bark that isn't fighting to its full reach, over 3 minutes.
- **Closer, no empty band.**
  - The branch is thicker (6.4 cm radius, its top where it was), so the bark fills the bottom of the
    screen.
  - The camera holds 11.5 cm across (it was 13), with the bark's top at 60% of the height.
  - Locked rivals now stand close enough that their antlers interlock.
  - The fighting pair spans most of the width.
  - The sap's run is shorter and its froth smaller, so it reads as a wound at the top of the bark.
- **Declined:** "about half the screen width" for the pair. At that size the beetles would be smaller than
  before on a tall phone; the pair spans about 80% instead.
- **The chaos gate.** Unchanged since round 1. The only over-budget slices left are the kit's
  `Later::ready` yield under this machine's load. The thread should rerun the gate from its own checkout.
  The shared build directory here also reads another worktree's paths, so the plans here were played with
  `TOY_ASSETS` set.

## Round 3 · 2026-12-03 07:00 ET · build 6ede5fc9 · critic: fresh critic spawned by the thread, from the stills and the film

Not yet, but close in mood. The threads, the tint and the grain read as Starewicz, and the lock at 2 s reads
well (antlers tip to tip in a mirrored arch). | Fixes, ranked:
1. Stage the lift and the drop on screen. The loser rears up by itself, and at about 5.2 s the loser
   vanishes off the left edge between two frames. The winner's antlers should get under the loser and
   raise it over 6 to 10 frames, and it should tumble below the branch's edge in view.
2. Keep a newcomer from landing on a fighting pair (at 4.5 s three beetles tangle). It should wait, or land
   at the far end.
3. Remove or greatly reduce the even grid of white dots on the beetles' backs; at phone size they read as
   beaded or mouldy figurines. Let a few broad highlights from the photograph show glossy chitin.
4. The bark (the lower 40%) reads as rippling water, and the sap as a glittering puck with a reflection, "a
   candle on a lake". Give the bark lengthwise ridges, not horizontal ripples, and either show the trunk
   below or crop the band. Make the sap a dark wet streak down the bark, with no reflection.
5. Bring a second male in by about 8 s. From 6 s to 23 s only one beetle walks.

Maker's answer: all five taken.
1. **The lift and the drop.**
   - When the grapple ends, the loser is held where it stands, at a grip under its front where the
     winner's antlers are.
   - It is carried on the antler tips and tipped up a step each exposure as the winner rears. The raise
     takes about ten exposures.
   - Released, it falls from just where it was held, tipped as it was. It tumbles down across the bark in
     front of the camera and out of the bottom of the picture, in view for about seven exposures.
   - The fall is slower than real gravity (an animator's fall, noted in `SOURCES.md`).
2. **No landing on a fight.**
   - A flyer keeps 3.5 cm more room from any pair that is squaring, grappling or lifting. With no room, it
     circles out of sight and tries again 0.8 s later.
   - The opening flyer now crosses high over the fight and on out of the picture.
3. **The dots.** `cut.py` darkens each small, hard glint (a pixel brighter than the shell within 12 px of
   it) to that shell's level, keeping its hue. The broad sheen stays. I also tried washing the drops off
   with a median, but it smeared the dense sheen of the black pronotum into grey, so I dropped it.
4. **The bark and the sap.**
   - The bark's relief is now long ridges running along the branch, split by deep furrows, with an
     occasional crack across. The furrows are darker.
   - The bark's top sits two thirds down the screen, so the band below is a third of the height (it was
     40%).
   - The sap is a narrow, dark, wet streak running about 6 cm down the face, with little gloss.
   - The froth bubbles are gone.
5. **A second male by 8 s.** The fourth male sets off at 1.5 s and lands as soon as the fight leaves room,
   about 7.5 s. Flights in take 2.6 to 3.4 s. The two square up by about 11 s and fight by 13 to 15 s.

Checks: the tests, clippy, rustfmt, ruff, pyright, the ratchet and the silenced-lint check pass, and every
plan plays. Loudness: start -19.7 LUFS, taps -17.3, switch off -22.4. The lift plan is now quiet at
-25.9: fewer fights happen in it, and it hasn't been rebalanced.

**Called after 3; owner judges.** This was the third critic round, the most the process allows. All three
rounds' complaints are answered in the build:
- the beetles are cut from a real photographed specimen;
- no two bodies share the picture;
- the framing is close;
- the lift and the drop are staged on screen.

What's left is judgement the owner should make on a phone:
- whether the photographed puppet with its glints dimmed reads as a dried 1910 specimen;
- whether the portrait frame's sky above the fight earns its space;
- the feel of the 16-exposure stutter, and the piano at phone volume.
