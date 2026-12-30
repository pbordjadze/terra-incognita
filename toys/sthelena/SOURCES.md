# St Helena: sources

What the toy follows, quoted from the pages it was built from (each fetched on 3 December 2026), and what
is drawn without a source. No dataset or recording is bundled: the cloth, the island and the sharks are
painted by code.

## The real thing: whale sharks at St Helena

Perry, C. T., Clingham, E., Webb, D. H., de la Parra, R., Pierce, S. J., Beard, A., Henry, L., Taylor, B.,
Andrews, K., Hobbs, R., Araujo, G., … Dove, A. D. M. (2020), "St. Helena: An Important Reproductive Habitat
for Whale Sharks (*Rhincodon typus*) in the Central South Atlantic", *Frontiers in Marine Science* 7,
doi:10.3389/fmars.2020.576343,
https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2020.576343/full

- Season: "from December to May each year, peaking in January"; "85.5% of all encounters being documented
  in the months of January, February, and March".
- Numbers: "estimated ∼102 individual whale sharks at any one time".
- Who: "ranging from 5 to 12 m in total length, with 86% of males and 51% of females likely to be mature";
  "a 1.1:1 sex ratio of male and female sharks". The toy's sharks are 5.5–11 m.
- Where: "are focused on the leeward side, particularly from James Bay to Barn Cap." The cloth runs from the
  Barn (left, east) to Ladder Hill and the cliffs west of Jamestown (right), the stretch the sharks keep to.
- Why: "it is most likely a mating ground for this species"; on the 2019 expedition the team saw
  pre-copulatory behaviour, and two local eyewitness accounts (2005, 2007) describe mating ("The two males
  were trying to mate with the female"). Our reading: a few males follow a female close behind her tail
  (the "Males follow females" rule). The paper does not describe the following in these words; it is drawn.
- Feeding: rare. "Whale sharks at St. Helena were seen feeding at the surface"; samples "indicated the
  presence of substantial numbers of fish eggs", linked to "nearby schools of skipjack tuna (*Katsuwonus
  pelamis*)" "suspected to be spawning at the surface". The toy's tap spawns the tuna; sharks within 85 m
  turn to the slick, slow, rise and feed with their mouths open, some hanging head-up. The smelling
  distance, the eating rate, the slick's spread and life, and the head-up posture's timing are drawn.
- Swimming speed (about 0.6–1 m/s here) and the depths (0–2.6 m) are drawn, not from the paper.
- "Keep to the lee" switched off sends the sharks out to sea; the paper's satellite tags show sharks
  leaving toward Africa and South America, but how fast or why is not modelled.

St Helena Government, "Whale sharks St Helena" (7 February 2019),
https://www.sainthelena.gov.sh/whale-sharks-st-helena/: they "frequent St Helena's waters annually, usually
from November and generally disappear April/June peaking in Jan/Feb"; only "locally accredited tour
operators and local recreational boat owners who have received training" may interact; swimmers keep "at
least 3m away from the sharks and at least 4m from the tail"; "the sharks normally swim near the surface".

## The place

Jacob's Ladder (https://en.wikipedia.org/wiki/Jacob%27s_Ladder_(Saint_Helena)): built as an inclined
railway in 1829 to haul cargo between Jamestown and the fort on Ladder Hill; "only 699" steps remain; it
rises to 183 m. On the cloth it is the straight pale line up the face of Ladder Hill to the fort.

The coast's shapes (the Barn, Flagstaff, Sugarloaf, Rupert's Valley, Munden's, James Valley and its town,
St James' church's spire, the sea wall, Ladder Hill, the green central peaks behind) are painted from
general knowledge of the island's leeward side as seen from James Bay, not from a survey: heights and
widths are a painter's, as the panorama's were. The whaler at anchor is there because American whalers
called at Jamestown in the 1840s, as the panorama's own voyage did; the boats are drawn.

## The look: the moving panorama

Benjamin Russell and Caleb Purrington, *The Grand Panorama of a Whaling Voyage 'Round the World* (New
Bedford, 1848; New Bedford Whaling Museum).

- Google Arts & Culture, the museum's description of Roll 4, Section 44/44,
  https://artsandculture.google.com/asset/sQFgw2XONDNnXg: "Most likely roll 5 would have begun around this
  point. From the original broadside advertisements, we know the Panorama went as far as St. Helena in the
  Atlantic Ocean off the coast of Africa. This section has been missing for at least 100 years." The same
  collection lists its medium as distemper on textile. The toy is a new painting of that lost section,
  with its whale sharks; nothing of the original is copied or bundled.
- Digital Commonwealth, "A Closer Look: The Grand Panorama of a Whaling Voyage 'Round the World",
  https://blog.digitalcommonwealth.org/a-closer-look-the-grand-panorama-of-a-whaling-voyage-round-the-world/:
  "Painted in water-based paint on cotton sheeting"; "over 1,275 feet long and 8 feet high"; "separated onto
  four spools"; "At one time there was an additional section, but it was lost before the artifact came to
  the Whaling Museum 100 years ago."
- WGBH, "Restoring North America's longest painting" (2018),
  https://www.wgbh.org/culture/2018-01-05/restoring-north-americas-longest-painting: "It was originally
  displayed by unfurling it from four separate rolls", and it "moved from left to right in front of a
  stationary audience". The opening cranks the cloth in from left to right until Jamestown is in the middle.
- Wikipedia, "Moving panorama", https://en.wikipedia.org/wiki/Moving_panorama: the canvas wound "around two
  large spool-type mechanisms that could be turned", "scrolled past the audience behind a cut-out drop-scene
  or proscenium" which "hid the mechanism from public view"; "cut-out figures moving across the scene,
  accompanied by music, lighting and sound effects"; "hidden stagehands moving shaped flats across a fixed
  backdrop"; "A narrator explained the scenes passing in front of the audience and music played."
- Wikipedia, "The Grand Panorama of a Whaling Voyage 'Round the World": "It was displayed on a proscenium
  stage, mounted on spools and manually cranked to wind the panorama along", "typically accompanied by
  narration, music, and lighting effects"; "Benjamin Russell was a notable whaling painter of New Bedford,
  while Caleb Purrington was a more simple sign painter."

How it is built here, the long way: the whole cloth (2.4 times as long as it is high) is painted once, before
the show, into one texture (`cloth.wgsl`, `land.wgsl`): flat fields of chalky paint dragged with a wide
brush (long horizontal strokes in the sky with salmon and grey streaks, upright strokes in the rusty cliffs,
horizontal dabs on the sea growing toward the front), as the surviving sections are painted (looked at on
the museum's Google Arts & Culture pages, sections 27, 31 and 44). Then what touring does to such a cloth:
brown stains, the faint creases of its rolling (they travel with the paint) and a sewn seam. Each frame the
cloth is only moved: cranked past the opening at the scroll, with its cotton weave travelling with it and its
slack hanging still while the painting runs through it (`stage.wgsl`). The sharks, the tuna's boil and the
slick are cut-out pieces moved over it, painted in the same paint, sunk into the painted water by depth,
their fins standing up as pieces of their own. Footlights (oil lamps in glass chimneys, our reading of a
period stage; the shows were lit, the sources do not say with what) light the cloth from below; a crimson
valance hides the top.

Invented: the sharks as moving pieces on a whaling panorama (the genre had moving cut-outs; this panorama's
moving figures, if any, are not described), the lamps, the valance's swags, the crank's ratchet.

## The sound

Attested: in the moving panorama's halls "a narrator explained the scenes passing in front of the audience
and music played", with "music, lighting and sound effects" (Wikipedia, "Moving panorama", above). The
whaling panorama's own music is not described in the pages fetched.

Our reading (`sound.rs`), with no narrator: a square piano of the 1840s at the side of the stage (six
partials a string, slightly sharp as a stiff string's are, the upper ones dying faster, a hammer's knock,
a dull small-hammered tone), vamping slow chords in G (G, Em, C, D) that fill out as sharks gather near;
a rising figure from a G pentatonic for each spawning of the tuna, and a low note for each shark that
starts to feed. Beside it, sound effects made by hand: a sea machine (dried peas rolled in a drum: a
granular wash that swells as it is tilted, busier while tuna boil), splashes for tuna breaking the
surface, a low falling gulp for each mouth, and the spools' wooden ratchet and creak while the cloth is
cranked; all in one hall with a short echo. No recording is used; everything is made live from the toy.

## What is invented, in short

The sharks' smelling distance, eating rate and swimming paths; the courting males' following distance; the
slick's spread and life; the tuna's look; the coast's exact shapes; the lamps, valance and ratchet; the
piano's tune and chords.
