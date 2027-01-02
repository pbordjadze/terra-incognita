# The Neck: sources

Every quotation below is from a page fetched on December 3, 2026. What the toy invents is said as such.

## The real thing

**Short-tailed shearwaters (*Ardenna tenuirostris*).**
- NSW Environment and Heritage, *Shearwaters*
  (https://www.environment.nsw.gov.au/topics/animals-and-plants/native-animals/native-animal-facts/birds/shearwaters):
  "Some species, like the short-tailed shearwater, gather together in the afternoon before flying ashore at
  dusk."
- Phillip Island Nature Parks, *Nature Notes: Short-tailed shearwaters* (2023,
  https://www.penguins.org.au/assets/conservation/education/Nature-Notes/2024/2023_short-tailed-shearwater_Nature-Note.pdf):
  they "return to their breeding colonies in southern Australia at the end of September", into burrows
  "one to two metres long in sandy headlands amongst low lying vegetation like bower spinach and tussock
  grasses"; "40cm beak to tail, 90cm wingspan"; "fly as fast as 85km an hour"; "On their return to the
  colony … They spend the nights courting, sleeping and renovating their burrows"; they arrive "from the
  Aleutian Islands near Alaska" and "Most birds complete this spectacular migration of 15,000km each way in
  less than four weeks."
- An account of an evening at the Neck itself (*Shallow Thoughts*, 2009,
  https://shallowsky.com/blog/2009/Feb/11): "At sunset, the adults come flying back, where they use both
  voice and vision to locate the right burrow"; "come dusk, the air is filled with thousands of fast-flying
  shearwaters circling and looking for their burrows and working up the nerve to land, which they eventually
  do with a resounding thump"; "The night fills with the eerie cries of shearwaters calling to each other";
  "at Bruny most of the penguins we saw were silent".
- Light: lights on a ship moored off a colony cut the shearwaters entering it by a mean of 18% (Rodríguez
  et al., *Journal of Ornithology* 2023, doi:10.1007/s10336-023-02045-z, as its search summary gives it; the
  article itself was not fetched). The toy's birds don't land where the torch shines (the "Shy of white
  light" switch): that they avoid a torch's pool is our reading of this, not a measured rule.

**Little penguins (*Eudyptula minor*).**
- Natural Resources and Environment Tasmania, *Penguin Watching Guidelines*
  (https://nre.tas.gov.au/wildlife-management/penguin-watching-guidelines): "Penguins will leave the water
  … in the evening at last light so that they are under the cover of darkness. This helps to protect them
  from predators." "If they sense a threat or are disturbed by torchlight or loud noise they stay at sea
  longer." "Only dim torches emitting a red light (red cellophane over the lens is OK) should be used and
  then never toward the water or directly at the penguins." "Choose a viewing position which is at least
  3 m from, and does not block, the penguins' access to their burrows."
- National Parks and Wildlife Service SA, *Little Penguins*
  (https://www.parks.sa.gov.au/files/sharedassets/parks/parks/fleurieu-peninsula/granite-island-recreation-park/parks_pdfs_little_penguins.pdf):
  "Most penguins return from the sea after dark. They can often be heard calling from out in the water and
  usually come ashore in small groups pausing briefly before heading off to individual burrows." The display
  call is "a 'raucous throaty wail'".
- Discover Tasmania, *Bruny Island Neck*
  (https://discovertasmania.com.au/things-to-do/nature-and-wildlife/brunyislandneck/): "Boardwalks and
  viewing platforms let you observe short-tailed shearwaters and little penguins"; "little penguins making
  their way up the beach in tight groups and shearwaters gliding in from the sea".

**The rules as built.** Shearwaters wheel over the beach and near sea and, once the light is below a
threshold, drop out of their circles one by one at a rate that rises as it darkens, come in low at their
burrow, land with a thump and shuffle in (`birds.rs`). Penguins wait beyond the breakers until the light is
below a lower threshold ("last light"), come out at the edge of the wash, wait there until four stand
together (or have waited long), then cross with short stops to their burrows; one lit by the torch stops, turns
about to face the sea, waddles back down the beach and splashes in, and waits there before trying again (`penguins.rs`). At first light the birds go out again.

The switches: "Wait for dark" off, the shearwaters land and the penguins cross whatever the light; "Cross
together" off, each penguin sets off alone at its own moment and its own pace, so a group strings out into a
line; "Shy of white light" off, the torch frightens nothing.

**Invented or compressed.** The evening is 150 seconds long (sunset to night in about a minute, the small
hours, dawn, a short day). The thresholds, rates, walking speeds (about 0.85 m/s on the flat), the group of
four and the waits are ours; the sources give the order (shearwaters at dusk, penguins at last light, in
small groups) but no numbers. The penguins are drawn 1.7 times life size so a 33 cm bird reads across the
beach on a phone. The beach's geometry (the eye 4 m above the sand, the water's edge 26 m out, the dune's
foot 10 m) is a plausible viewing platform, not a survey. Both birds' burrows are in the one dune here.

## The place

The Neck, the isthmus joining North and South Bruny, Tasmania (147.349 E, 43.262 S, inside the Bruny
Island Neck Game Reserve, whose OpenStreetMap centroid is 147.3484 E, 43.2585 S). The penguin rookery is on
the east side, facing Adventure Bay; the toy looks east from the dune, so at dusk the sky over the sea
holds the Earth's shadow rising with the pink band above it, not the sunset, which is behind the viewer.
The lookout above the Neck is a memorial to Truganini and the Nuenonne people
(https://www.brunyisland.org.au/about-bruny-island/the-neck/); the toy shows only the beach and the dunes,
nothing of the memorial and no Aboriginal art.

## The look: Ludwig Hirschfeld-Mack's colour light plays

- Center for Visual Music, *Kinetic Sculpture / Light Art* (https://centerforvisualmusic.org/CKSLAexc.htm):
  "At the Weimer Bauhaus School in 1922, Ludwig Hirschfeld-Mack and Kurt Schwerdtfeger experimented with
  reflected light projections from a mechanical, hand-operated color organ. (A recreation of these
  performances was filmed with Schwerdtfeger's supervision in 1966)." "Hirschfeld-Mack performed the
  Reflektorischen Farbenlichtspiele at events including film shows in Berlin and the Vienna Music
  Festival", including the May 1925 UFA "Der Absolute Film" programme.
- Yamane Chiaki, "A new art form for common experience: Hirschfeld-Mack's Farbenlichtspiele" (Keio
  University, 2011,
  https://koara.lib.keio.ac.jp/xoonips/modules/xoonips/download.php/KO12002001-20110331-0343.pdf?file_id=52698):
  "Farbenlicht projects onto a screen through a handmade apparatus equipped with colored filters, electric
  bulbs, and cardboard patterns. The colored lights are rear-projected from behind the screen by hand and
  move sequentially, in a Spiel accompanied by original organ music. In a darkened room, the observers
  watch the image move, transform, and disappear on the screen." He "manipulated the edges of color-forms
  by manipulating the intensity of light, creating either a 'soft surface texture' or a 'hard surface
  texture.' The former has a blurred edge, and the latter has a sharp edge."
- Museum of Brisbane, *MoB Sunday Stories*
  (https://www.museumofbrisbane.com.au/mob-sunday-stories-ludwig-hirschfield-macks-light-colour-plays/):
  "a large square frame with a set of moveable lights positioned on the back. The lights shone through the
  apparatus, and through a set of stencils at the front of the machine"; "You could slide the stencils on
  the front of the apparatus, to form exciting new patterns"; "The original artwork was accompanied by
  music".
- Museion, Bolzano (https://www.museion.it/en/exhibitions/134-ludwig-hirschfeld-mack-colored-light-plays):
  "one of the very first to combine electrical light and movement"; the apparatus shown is "an authorised
  reproduction of the original that was lost in the 1930s."
- University of Melbourne Library, *Ludwig Hirschfeld-Mack and the Bauhaus* (2019,
  https://blogs.unimelb.edu.au/librarycollections/2019/09/30/ludwig-hirschfeld-mack-and-the-bauhaus/):
  "Musical accompaniment heightened the experience." He "was deported to Australia on the ship HMT Dunera in
  1940 as an enemy alien", and "was employed as art master at the Geelong Church of England Grammar School
  until his retirement in 1957". Wikipedia (https://en.wikipedia.org/wiki/Ludwig_Hirschfeld-Mack): he died
  in January 1965 in Allambie Heights, Sydney. Australia's tie to the style is his: Tasmania has no
  documented animation history of its own before the television era that we could find.

**As built, the long way** (`cards.rs`, `lamps.rs`, `screen.wgsl`). There is no drawing: the picture is
the front of a translucent screen in a dark room, lit from behind by five lamps, each with its own gel and
its own stencil: an ultramarine lamp through the sky's card, a rose lamp through a slot whose lower edge is
a second card (the Earth's shadow) that rises as the light falls, an ultramarine-green lamp through a
slatted card that slides toward the shore (the swells), a warm lamp through the beach's and the dune's
cards, and the torch, a small lamp with no gel, white, whose pool is the finger's. The hands behind the
screen carry the four coloured lamps slowly along, each at its own pace, so their light moves behind the
cards and the cards' shadows swing round. No lamp lights
one stencil alone: the sky's, the sea's and the sand's lamps stand at different corners and each spills
onto the others' fields. Every bird, penguin and grass blade is a cut card held close in front of the
screen: the card itself is one crisp black shape, and the sky's lamp, the sand's lamp and the torch, which
stand off to the side, each throw a crisp shadow of it onto the screen behind, offset away from the lamp
as far as the card is held from the screen (a point source's shadow, scaled about the lamp's foot by
D / (D - z)) and filled by the other lamps' colours: a penguin on the beach throws a cold shadow up the
sand, a shearwater overhead a dark one across the sky. The torch also leaves a white rim on the edges of
the cards that face it. The dimming lamps are the evening; moving the hand-held torch moves its shadows. The screen's plain weave and the bulbs' faint flicker are there; there is no
camera, no film grain and no frame rate of its own, since the plays were performed live.

Ours, not attested: the number of lamps and their colours (Yamane says coloured filters and electric bulbs,
not which), a stencil per lamp, the birds as figures at all (his plays were abstract colour-forms), cards
held at different depths to throw offset shadows (ours is the geometry of a shadow), the pinholes for stars, the penguins drawn 2.4 times and the shearwaters 1.5 to 1.6 times larger than life (to read on a phone), and the warm and cold shadow pairs as a principle (a summary
of a source we could not open says he noticed them; we use only the optics).

## The sound

Yamane (above) writes that the plays were "accompanied by original organ music"; the University of
Melbourne's collection "contains complete designs of the organ, as well as instructions for how to set up
and use, and scores for the musical component" (that "organ" may be the colour organ itself; the archive's
catalogue lists "colour sonatine" pieces, among them a red and an ultramarine-green, without naming the
instrument). The toy's sound is a small pipe organ in a hall (`sound.rs`): four stops (flute, principal,
reed, stopped pedal) made of a few sine partials each, a chiff of breath as a pipe speaks, a tremulant, the
bellows' wind, and a Schroeder reverberator (four combs, two all-passes) for the room. None of his music is
quoted; the tunes are ours, on D major's pentatonic scale.

What plays: each lamp holds its notes while it burns (the sky's lamp D and A low on the flute, the rose
band F sharp and A on the principal), so the chord thins as the dusk comes on; a shearwater landing is a
short low pedal note and the key's knock; a penguin splashing back into the sea is a puff of the bellows and two high pips; the colony calling from the burrows at night is two reed notes a
third apart, in and out with the tremulant, after the croon's rhythm of breath; shearwaters wheeling at
dusk cry to each other on a reed and a principal, with the tremulant; penguins still in the water call on a
low reed's three short notes; penguins walking up the beach
are soft flute pips rising with them up the sand; one home is a short braying run down on the reed, one
startled three falling pips; a wave turning is the bellows' sigh; the torch holds a chord, a principal over
a flute, pressed anew a step higher or lower as the finger moves up or down. All of this, the stops and their partials included, is our reading.
