# Boobies: sources

Every page quoted here was fetched on December 3, 2026. What is drawn or invented is said under each part.

## The real thing: blue-footed booby courtship

- **Animal Diversity Web, *Sula nebouxii*** (University of Michigan),
  <https://animaldiversity.org/accounts/Sula_nebouxii/>. Breeding starts with "elaborate courtship displays by
  the male": "flaunting his blue feet in an exaggerated high-stepping walk"; he "presents pieces of nest
  material to the female"; in sky pointing "each bird tilts its bill up towards the sky" and "the male gives a
  piercing whistle"; "The female responds with groaning calls." The female is the larger: "The male, being
  smaller, performs shallow dives, while the heavier female is able to make deeper dives farther offshore."
  The species dives "from heights of up to 80 feet". Plumage: a pale cinnamon-brown head streaked with white,
  white underparts, long brown pointed wings, "bright blue webbed feet".
- **National Wildlife Federation, *Love Letters at Sea*** (2005),
  <https://www.nwf.org/Magazines/National-Wildlife/2005/Love-Letters-at-Sea>: "The bird slowly lifts his
  spectacular webbed feet, as if to a cadenced tune", "punctuating the act by pointing his bill to the sky
  with a loud whistle"; the female, "larger and with deeper blue feet", may dance too, "honking instead of
  whistling".
- **The feet and food.** Velando, Beamonte-Barrientos and Torres, "Pigment-based skin colour in the
  blue-footed booby", *Oecologia* 149 (2006): 535–542 (doi 10.1007/s00442-006-0457-5; the journal's page
  redirects to a sign-in, so it is quoted from a course review of it,
  <https://science.umd.edu/faculty/wilkinson/BSCI338/Rev094/Velando06.htm>): they "manipulated the diets of
  20 courting males kept in captivity", and "the foot color of the captured males varied with the amount of
  carotenoids ingested after only 48 hours"; females "use the color of males' feet as an honest signal of
  mate quality", and "did in fact lay lighter second eggs when mated with males that were experimentally
  manipulated" to a dull blue. Velando, Drummond and Torres, *Biology Letters* 2010
  (<https://pmc.ncbi.nlm.nih.gov/articles/PMC2865038>): "Foot colour depends on the combined effects of
  carotenoids (zeaxanthin) and structural collagen arrays", and "reduced foot colour probably prejudices male
  success, affecting mate choice".
- **The place.** Galapagos Conservancy, North Seymour,
  <https://galapagos.org/about_galapagos/the-islands/north-seymour-island/>: "formed by a series of uplifts of
  submarine lava", "Area: 1.83 km2", "Maximum Altitude: 28 m", "large populations of blue-footed boobies",
  and "The trail on North Seymour includes a short loop or an alternative longer loop".

**Drawn, not measured (`dance.rs`, `pose.rs`).** The order of the displays (sky pointing, parade, twig,
parade, again), how many turns of the drum each lasts, and her answer as one threshold on his feet's blue are
invented; so is her turning her back as the refusal (the sources say she chooses by the feet, not how she
shows it). The two days the blue takes to fade are compressed into about ten seconds of turning, and the
fishing restores it: back from fishing he parades first, and his feet brighten over a few seconds as he
high-steps. In this toy the story runs on the drum: a stopped drum stops it. The poses
are drawn from the descriptions above, not traced from film. The palo santo, the stony lava, the low island
on the horizon and the frigatebird crossing the sky stand for North Seymour (its frigatebird colony is well
known; the island's outline is not any particular one's).

## The look: the Victorian zoetrope, done the long way

- **Whipple Museum, Cambridge, object 9646**, <https://collections.whipplemuseum.cam.ac.uk/objects/9646>: a
  zoetrope of the London Stereoscopic and Photographic Company, c. 1860: "Cylindrical tin body with 13 slits
  on turned pine base", "16 strips with pictures in progressive stages of action", "7 paper discs for base",
  "diameter 299mm; overall height 321mm".
- **Victoria and Albert Museum**, a zoetrope strip possibly by Horne & Thornthwaite,
  <https://collections.vam.ac.uk/item/O1124944/zoetrope-strip-horne--thornthwaite>: "Woodcut paper; coloured by
  hand", 92.7 cm long, 8.9 cm high. And a Milton Bradley zoetrope,
  <https://collections.vam.ac.uk/item/O96347/zoetrope-optical-toy-m-b-games/>: "Turned wood, card and printed
  paper", 37 cm high, 29.5 cm across; "Pictures are printed on a strip of paper, which is placed inside the
  drum. This is then spun, and to anyone looking through the slits it appears that the image moves."
- **Wikipedia, Zoetrope**, <https://en.wikipedia.org/wiki/Zoetrope>: Horner's daedaleum (1834) "had viewing
  slits between the pictures, instead of above as the later zoetrope variations would have"; "Lincoln's
  patented version had the viewing slits on a level above the pictures, which allowed the use of easily
  replaceable strips of images" (applied for July 27, 1866, granted April 23, 1867); "The faster the drum is
  spun, the smoother the animation appears." Science Museum Group (co18314,
  <https://collection.sciencemuseumgroup.org.uk/objects/co18314>): the zoetrope "was not commercially exploited
  until 1867"; the Whipple Museum dates its London Stereoscopic drum c. 1860. The style credit follows the
  Whipple record.

**How it is built.** The drum is the Whipple's and the V&A's: 29.5 cm across, thirteen slits above the
pictures, a strip of thirteen drawings 8.9 cm high round the inside (each drawing 7.1 cm wide, as 92.7 cm in
thirteen). Each behaviour is one strip, printed in two passes as a woodcut strip was: the block's black line
(contours, feathers, hatching under the body, streaks on the head, the engraver's ruled sky and sea), then
hand-coloured washes laid over it a little off the line, each drawing's differently, pooling at the edges
(`print.wgsl`). A new dance is a new strip, printed whole into the other half of the strip texture as
the drum is next drawn, and slid in (`press.rs`). The screen is an eye at the slits (`drum.wgsl`): each pixel's ray
meets the near wall, and only where a slit is going by does it carry on through the drum to the far wall,
seeing the strip there as it stood when the slit passed. So the pictures stand still and advance one
drawing a slit, several pairs side by side and each a drawing apart, squeezed sideways by the drum's turning
and curved by its wall, as a real zoetrope shows them; nothing is animated but the drum. The eye is close
in at the slits, so the strip fills the view from top to bottom, about one pair across.

**Invented or changed.** The drawings are ours, in the manner of a hand-coloured woodcut strip, not copies
of any strip. The red band with its gold scroll, the gilt lines and the brass rim are invented decoration.
Where the slits sit on the wall (12.9 to 16 cm up) is our choice; the sources give
only the drum's size. Sky pointing is drawn with both wings raised high behind the neck, tail cocked, bill
to the sky.
The eye holds each glimpse for most of the time between slits (persistence of vision is not this simple).
**The flicker is softened at speed on purpose:** a turning zoetrope darkens the whole picture between
glimpses ten or more times a second, a flash rate that can set off a seizure (WCAG 2.3.1; the kit's
`flashes.rs` fails it), so above about two slits a second the black between glimpses is drawn at a tenth of
its depth; slower than that (a held finger brakes the drum to a slit a second) it is drawn at two-thirds depth, so the
wall slides across with the strip still dimly behind it, and the mechanism shows plainly. At speed the near wall's slats are drawn in front as a soft shutter of reduced
depth that travels with the drum, its bars narrower and slower than the real ones (a period a turn), so the
strip is still watched through moving gaps while nothing on the screen darkens more than about once a
second. A finger turns the drum fifteen times harder than the few centimetres of it on
the glass would (a hand on the rim).

## The sound

- **Musée Speelklok, Utrecht**, curator's blog on the hummingbird clock,
  <https://www.museumspeelklok.nl/en/news/curators-blog-the-hummingbird-clock/>: Blaise Bontems' bird cages
  "contain a piston flute with a programme of songs recorded on a cam disc", and "The piston flute and cam
  disc allow for smooth ascending and descending tone sequences"; the simpler bird of the clock has "Two
  bellows at the bottom of the base [that] blow air past a tongue".
- **Wikipedia, Music box**, <https://en.wikipedia.org/wiki/Music_box>: pins on a rotating cylinder "pluck the
  tuned teeth (or lamellae) of a steel comb"; Antoine Favre-Salomon "replaced the stack of bells by a comb with
  multiple pre-tuned metallic notes"; the "cylinder with raised pins on the surface remained the basic device
  to produce and reproduce music mechanically".

**As built (`sound.rs`).** A parlour with the zoetrope turning. The music box's pins are the strip's
drawings: as each drawing comes up in the slits, its row of the comb is plucked, so the tune is the drum's
own, faster as it spins faster, backward when it turns backward, silent when it stops; each dance has its
tune of thirteen rows in D major (invented). A tine is a decaying tone with the higher, inharmonic mode of a
clamped bar (6.27 times the first, the cantilever's ratio; our choice, not from the sources), its bass teeth
ringing longer. His sky-pointing whistle is the piston flute: a bellows-blown sine with breath, gliding on its
cam up and settling, trembling with the bellows. Her honk is the bellows blown past a metal tongue: a short
buzzing reed. Under them the spindle's rumble and the air the thirteen slits chop, louder as it spins; a new
strip slid in rustles; a finger on the drum plucks the comb's top tooth. Two short reflections stand for the
papered room. Pairing the parlour's music box and singing bird with the zoetrope is our choice: they shared
the parlours of the 1860s, but no zoetrope we know of played music.
