# Elkmont: sources

What is measured, what is drawn, and from where. No data file is bundled: the woods are drawn from code
(src/forest.rs) and the fireflies follow the rules below (src/swarm.rs).

## The place and the night (measured)

- **Elkmont, Great Smoky Mountains National Park, Tennessee** (35.656° N, 83.582° W), by the Little River,
  where *Photinus carolinus* gathers in numbers each June and flashes in step; the park runs its viewing
  nights there.

## The fireflies (measured rules, drawn numbers)

- **The males' burst**: four to eight bright flashes over two to four seconds, then a dark spell of about
  eight to twelve seconds; the swarm's bursts come about every twelve seconds (*Photinus carolinus*,
  Wikipedia, after L. Faust, "Natural history and flash repertoire of the synchronous firefly *Photinus
  carolinus*", Florida Entomologist 93 (2010) 208–217).
- **Why the beat**: R. Sarfati, K. Joshi, O. Martin, J. C. Hayes, S. Iyer-Biswas, O. Peleg, "Emergent
  periodicity in the collective synchronous flashing of fireflies", *eLife* 12 (2023) e78908. Alone, a male
  has no rhythm: he waits a random, broadly spread while between bursts. Together, a flash sets off any
  male who is rested, so the first to start starts them all, and the swarm's beat is the shortest wait
  among many. Here: after his burst a male rests until the woods round him have been dark a while
  (8.2 s, a little different for each), then waits his own random while (exponential, mean 38 s) or
  starts at once on seeing any flash.
- **The females' answer**: a female answers from the ground, in the males' dark spell, with a doublet (two
  flashes close together), about three seconds after the males' last flash; males that see an answer fly
  to her (Faust 2010; A. Moiseff and J. Copeland, "Firefly synchrony: a behavioral strategy to minimize
  visual clutter", *Science* 329 (2010) 181, whose females answered LEDs flashing as males do).
- **The colour**: yellow-green, near 560 nm.

## Drawn (not measured)

- Every number the sources don't give: how many fly (1,100 males, 90 females), how far a flash is seen
  (30 m), a male's answering delay (0.22–0.32 s) and how far he is pulled into step within a burst, a
  burst ending once he sees no others flashing, how they fly (0.55 m/s, wandering), how they come out
  over the first seventy seconds, the light's size and glow.
- **The finger's light**: an LED the fireflies read as a male: held, it gives one burst of six flashes,
  and the nearest females may answer it; a rested male who sees it starts his burst.
- **The woods**: the trail, trunks, canopy, rhododendron and leaf litter are made up after the place, as is
  the night's haze, the stars in the canopy's gaps, and the dusk at the start.
- **The sound** (McLaren's scratched track, `src/sound.rs`): Blinkity Blank's credits are "Music:
  Maurice Blackburn" with five jazz musicians (https://nfb.ca/film/blinkity-blank); Wikipedia (secondary)
  adds "graphical sounds created by McLaren scratching onto the film's optical soundtrack". McLaren's
  method is his own film's subject: in Dots "both sound and visuals were created entirely by Norman
  McLaren drawing directly upon the film with ordinary pen and ink" (https://nfb.ca/film/dots); his
  synthetic sound was "a small orchestra of clicking, thudding, buzzing and drumlike timbres" (BFI,
  secondary). So each synchronous flash is a burst of drawn marks on one mono optical track
  (`toy_kit::voice::optical`), thicker the more fireflies flash together, each flash of a train the next
  card up a blues scale over C (a square card, a hard stripe, when many flash at once, a soft swelling saw when few; a flash's stragglers thicken its mark); your lamp's
  flash a thud. Drawn: the cards' shapes, the scale, the loudness. No jazz layer, no river: the track is
  blank between marks.

## The look: engraved on black film (after the real method; the details drawn)

- **Norman McLaren, *Blinkity Blank*** (National Film Board of Canada, Montreal, 1955): "engraved
  directly onto black film leader"; lines, dots and shapes "blink in and out of existence"; some frames
  left blank, "sprinkling on the empty band of time" (https://en.wikipedia.org/wiki/Blinkity_Blank); in
  his notes, made to "investigate the possibilities of intermittent animation"
  (https://blog.animationstudies.org/?p=266, quoting his technical notes). The NFB's copy of the notes
  refused automated fetches and was not read.
- Here (`src/engraved.rs`) nothing is drawn and then filtered: each film frame is black leader, and the
  engraver cuts on it, by hand, what that frame carries: a trunk's edges cut in a few overlapping strokes of the
  blade (one line when far), a few nicks of bark, all cut shallower than the rest; a fern's fronds hooked cuts with nicks for leaflets; a
  rhododendron clump a few short curls; a firefly a prick of the needle, a tiny hole torn into points, on the
  frames it is lit, and only those. Each frame is cut anew, so a cut lands a little elsewhere, wobbles, tapers
  where the blade went in and came up, follows the hand's pressure, skips and burrs, never the same twice.
  Then a brushful of dye smeared along a stretch of each mark off register: that stretch of the cut coloured,
  the rest left clear, the smear faint on the black beside it. The woods are cut on some runs of four frames
  (at most six blinks a second) and not others (on all while a burst lights
  them); between, the frame is blank but for the fireflies. Twenty-four frames a second. Under Reduce Motion
  every frame is the same cut and the woods stay.
- **Drawn, not sourced:** the dyes and their colours (amber, rose, muddy green, warm yellow, a pale blue for the finger), the runs of four, which marks stand for which plants, how the hand wobbles and skips.
