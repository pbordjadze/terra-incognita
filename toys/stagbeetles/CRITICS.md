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
