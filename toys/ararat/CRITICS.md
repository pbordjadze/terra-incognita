# Ararat: the critic's rounds

Each round's critic was a fresh subagent run by the batch's coordinator, given only the brief, the evidence
(`tools/toys/evidence.sh ararat`: full-size shots, the films with sound) and the earlier verdicts
(painting-company `process/critic.md`).

## Round 1 · 2026-11-30 ET · build 4f0e (first build)
First: Masis' snow and the cap read at once, the flat colour and paper grain are handsome. The plates look like
pastries or fish, the city could be Tuscany, and nothing much moves in 8 s (about 3% of pixels a frame).
| Weakest: a postcard of fixed outlined stickers, not Sahakyants' metamorphosis. The cap is a wavy sausage, the
sky bands look like strata, and nothing says Yerevan.
| Change: make the opening a visible birth and death: cloud feeding in at the upwind edge and fraying downwind,
the cap swelling and stacking.
| Also: plates should be smooth stacked lenses, and breathing made puffy cumulus. "Even air" read as a glitch.
The foreground should be the Cascade, its tuff and arches. The wind drag mostly shrinks the clouds.
| Couldn't judge: feel, frame rate, the sound (measured −18 dBFS at rest, +5 dB on a drag, +3 dB on a breath).
The rules sheet doesn't show in rules.png.
| Ship: no.

Maker's answer: taken, all of it.
- Each plate's downwind edge now frays into shreds that ride the wind away and thin out, and the forming edge
  stays clean.
- The streamlines inside a plate are dashes that travel with the wind, so the air is seen passing through a
  cloud that stands.
- The air's moisture ripens over the first seconds, so the cap and the plates swell into being as the toy opens.
- The plates are cream with a second paint on their underside in the sunset's colours, and the hand's boil is
  smoother.
- The sky is in level bands. Breathing is narrower, so it thickens a plate rather than growing a blob. Even air
  is drier, so it gives a deck rather than two cones. The wind's top is 32 m/s, so the crests stay in view.
- The foreground is now the Cascade from its top: the stair falling away with its terraces and pools, its
  arcaded tuff walls, and the city of tuff arcades and plane trees beyond.
- The rules sheet is drawn by each platform's own frame, not by the check: its absence from rules.png is
  expected (`tools/kit/shell_text.py` draws it).

## Round 2 · 2026-11-30 ET · build after round 1's fixes
First: the two peaks (correct sides from Yerevan), the Cascade, which finally says Yerevan, and the cap swelling.
Motion is up from 3% to 5–10% of pixels.
| Weakest: the lee clouds are still separate outlined stickers. After a drag they make a 4×3 lattice, like
wallpaper, and nothing flows into anything.
| Change: the plates should be one stacked, wave-locked body growing out of the cap, smooth lenses right in the
lee that merge and split.
| Also: the hard sky band cuts through the cap at peak height. The sun's double ring and the dark top band look
like placeholders. The breath's swirl glyph is scaffolding, and the plates thicken too little.
| Couldn't judge: the sound by ear (rest −17 dBFS, drag +4 dB, breath +2 dB), feel, frame rate, the sheet.
| Ship: no.
A no-context reader got it ("still lens clouds stacked where the ripples crest"). They were confused by
"breathe moisture in", by "blows straight through" what, by "plates", and by which way a drag goes.

Maker's answer: taken.
- The day's air is now one moist band from 5 to 8.4 km with six thin moister layers in it. At a strong crest
  the gaps condense too and the stack fuses into one body, and toward its edges it splits into plates. The
  lines between plates are inked solid and the streamlines through them dashed.
- The lee trains decay over 22 km, not 70, so the stack stands right behind Masis and the trains fade instead
  of tiling the sky. The weakest wind is 9 m/s.
- The sun and the top band are gone. The sky is one cobalt with turquoise only below 3.3 km, under the clouds.
- A breath is now a small inked cloud of three puffs that swells and rides the wind into the stack. Breathing
  adds twice as fast, and the duduk is louder.
- Text: "Drag left for more wind, right for less. Hold in the sky to add moisture." "The cloud stays put
  while the wind blows through it." Plainer switch labels.
