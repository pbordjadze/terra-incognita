# Waitomo: sources

Everything the toy shows and plays is made by code; it loads no data. What follows is what each part rests on:
**attested** means a fetched source says it (quoted or closely paraphrased, with the page); **reading** means it
is this toy's choice where the sources are silent; **unverified** means only a search summary said it, the page
itself could not be fetched.

## The place

- The Glowworm Grotto of the Waitomo Glowworm Caves, Waitomo, New Zealand: 38.2608° S, 175.1036° E
  (`PLACE` in lib.rs). Attested: Wikipedia, *Waitomo Glowworm Caves* (fetched Nov 30, 2026) gives
  38°15′39″S 175°06′13″E; showcaves.com, *Waitomo Glowworm Grotto*, gives -38.260993, 175.103774.
- The grotto is on the cave's lowest level, roughly 30 m long and 10 m wide, its ceiling covered in glowworms;
  the Waitomo Stream runs through the lower level; visitors are taken through it by boat, "a guide pulls the
  boat along an overhead wire", and the only light is the glowworms' (Wikipedia, as above). Visitors are asked
  to keep quiet because noise disturbs the glowworms (showcaves.com).
- The vault's shape, its height (about 3.3 m), the far end closing on the water and the rock's lumps are a
  reading (`cave.rs`).

## The glowworms (`colony.rs`)

- *Arachnocampa luminosa* larvae glow blue-green, peak 487 nm (`GLOW`); each hangs "up to 30 silk threads"
  from a nest on the ceiling, with "small sticky droplets" along them; prey is "largely ... small Diptera
  (especially midges)"; "the larva pulls it up by ingesting its own snare"; larvae "adjust their light output
  to synchronise with neighbouring individuals"; in crowded places they may eat one another. Attested:
  Wikipedia, *Arachnocampa luminosa* (fetched). Here each larva has 5 to 13 threads (the ones that would show).
- "the worms glow brighter when they're hungry" and "the deeper you go into the cave, the longer the threads"
  (wind tangles them near the mouth); the larva reels its snare up through its mouth, the prey usually still
  alive. Attested: KQED Deep Look, *These Carnivorous Worms Catch Bugs by Mimicking the Night Sky* (fetched).
  Wikipedia's *Arachnocampa* says the same of hunger with "citation needed"; the primary paper usually cited,
  Broadley & Stringer 2001 (*Invertebrate Biology* 120: 170–177), could not be fetched.
- Cave colonies' light follows a daily, synchronised sinusoid, and the synchrony may be a group-foraging
  strategy, "allowing the colony to glow most brightly when the prey are most likely to be active".
  Attested: Maynard & Merritt 2013, *Integrative and Comparative Biology* 53(1): 154 (abstract, fetched). The
  toy does not show the daily cycle: a day is too long to see; it is a reading that the colony here is at its
  evening peak.
- Disturbance: a disturbed larva's light "seems to go off suddenly" because it slips into a crevice, but it
  "takes several minutes" to shut its light off (Te Ara, *Glow-worms*); larvae doused by bright light recovered
  after about an hour. **Unverified**: both from a search summary; Te Ara refused the fetch. The toy keeps the
  shape (a dimming spreading from the noise, nearest most, each relighting in its own time) and compresses the
  time from minutes to seconds (`DARKEN_TAU`, `RELIGHT_TAU`): a reading.
- Midges flying to the brightest light they see, sticking on a thread when they meet one, the haul's speed, a
  larva's hunger in a minute and a half: readings, timed for the screen.

## The style: Vortex (`projector.rs`, `water.rs`, `dome.wgsl`)

Jordan Belson (visual director) and Henry Jacobs' Vortex concerts, Morrison Planetarium, California Academy
of Sciences, Golden Gate Park, San Francisco, May 28, 1957 to January 1959, five series and over 35
performances. Attested, from Cindy Keefer, *"Raising the Dead" ... Cosmic Cinema* (Leonardo Electronic Almanac
16(6), fetched as PDF, leonardo.info/LEA/CreativeData/CD_Keefer.pdf):

- "In the blackness of the planetarium's 65 foot dome, Belson created spectacular illusions layering abstract
  patterns, lighting effects and cosmic imagery"; "up to 30 projection devices including the planetarium's 13
  foot starfield projector; kaleidoscope, rotating and 'zoomer' projectors, strobes, slide projectors, rotating
  prisms, 16mm film projectors, a flicker machine, a spiral generator, and four interference pattern
  projectors"; "occasionally of the planetarium effects themselves – stars and comets".
- "No images touched the edges, no frame lines were ever visible"; Belson: "Just being able to control the
  darkness was very important. We could get it down to jet black, and then take it down another twenty-five
  degrees lower than that ... things would come pouring down from the center, sliding along the walls."
- He shot interference-pattern projections on 16 mm; some are in *Allures* (1961).

The star projector. A Zeiss-type star sphere is lit by a lamp at its centre; its plates are foil pierced with
holes "ranging from 0.023 to 0.452 mm", a larger hole a brighter star, each field imaged by its own lens
(Wikipedia, *Planetarium projector*, fetched: the Zeiss Universal 23/6). Morrison's own Academy Projector was
built by the Academy's staff (1947–51, opened November 8, 1952), with "32 star cells", each with "a flat lens
surface in its optical path" used as the starplate, and projected nearly 4,000 stars. **Unverified**: from
search summaries of calacademy.org pages, which refused the fetch.

How the toy does it, the long way:
- Each larva is a hole in one of 32 star cells (arranged as a truncated icosahedron's faces: a reading) on a
  sphere that stands in the stream beside the boat. The hole's diameter runs over Zeiss' range with the
  larva's light (`HOLE_MIN`/`HOLE_MAX`): attested that holes set brightness; a reading that they open and close.
- Each hole's spot is worked out by the optics: the hole imaged at the rock's distance (magnified r/F), the
  blur where the rock is nearer or farther than the cell's lens is focused, the stretch where the beam meets the
  rock at a slant, the lens' cos⁴ fall-off toward the edge of its cell's field (the faint seams between cells),
  and the light the rock round a spot returns; the floor of light the whole dome returns lights only the
  water's rings and the boat's rim, the rock left black: standard optics, a reading as to its use.
- A disturbance is drawn only by the holes themselves: darkness spreading through the colony as they close,
  then each hole opening again on its own. The rock between the spots stays black: Belson's "jet black".
- The boat's bow is a black shape against the reflection, its rim lit only by the colony's light: a reading.
- The stream is a second projection of the same plate: every spot and every snare thrown again upside down where
  the mirror shows it, moved by the ripples' tilt. The water gives back at least `MIRROR` of the light whatever
  the Fresnel term says (calm water, eyes adapted to the dark): a reading, so that the colony is seen doubled.
- The midges are the planetarium's comets: a head and a short trail. A reading.
- The water's rings (a drip, the oar, a midge leaving, the hull as the boat rocks) are each a plate of
  concentric clear and dark rings, and the reflection is seen through all of them at once, so two sets crossing
  make moiré fringes, the interference projector's means: two patterned plates overlapping (the mechanism is
  a reading from how moiré works; that four such projectors were used is attested).

## The sound: Vortex's means (`sound.rs`, `tape.rs`)

- "The planetarium's sophisticated sound system had 38 speakers in a circular configuration, and an
  electronics expert constructed a rotary mechanism with a handle so that Jacobs could 'whirl' the sound around
  the room"; "The name – Vortex – is derived from the ability to move the sound around the dome in either
  clockwise or counterclockwise rotation, at any speed. Since a single program source is used this is not a
  stereophonic sound" (Keefer, as above, quoting the program). Jacobs played musique concrète from his tape
  collection: Stockhausen, Henk Badings, Gordon Longfellow, David Talcott and others, and his own.
- Jacobs remembered "a dozen sound speakers surrounding the periphery", and a hand-operated "motorman
  control ... you could rotate a lever ... in any direction and it would rotate the audio"; his tape loops: "a
  piece of magnetic tape - say a small piece, physically 10 or 12 or 14 inches long - and just splice it at the
  end", and combining loops into "asymtodic rhythms - rhythms that bend the mind a bit because of the regularity
  of their irregularity". Attested: Henry Jacobs interviewed by Mark Holmgren, Smithsonian Folkways Magazine,
  Fall/Winter 2012 (fetched PDF).
- A 1957 *San Francisco Chronicle* review describes "36 loudspeakers grouped in stations of three speakers
  each" round the dome's perimeter and two bass speakers (as quoted on the blog *hardly baked*, fetched; a
  secondary copy).

How the toy does it: twelve speakers in a ring (Jacobs' dozen), each sound sent to the two its lever's wiper
rests between, dipping as it crosses a contact, those behind duller; the stream (two loops of different
lengths), and the colony's chord (sine oscillators in beating pairs, sagging in pitch like a dragged tape as the
colony dims) on the one program the lever turns, slowly, spun by a knock or the rocking boat; each stalactite a
drip loop of its own length, so they fall together only now and then (Jacobs' loops); a tap's oar or voice
from its tape, slowing as it plays (varispeed); a catch, a plucked thread played backwards; each meal a drip at
half speed; the midges' whine from oscillators where they fly; wow and flutter, tape hiss and a spring reverb
over all. The tapes are synthesised when the toy starts (`Tapes::record`). Which instruments Vortex used for
reverberation is not in the sources: the spring is a reading of the period's means.

## Museum card

For `Toy::museum` (the kit's museum card), to go into `lib.rs` once that API is on `main`. Both links were fetched
on Nov 30, 2026: the Center for Visual Music (Los Angeles), the archive that holds Belson's films and runs the
Vortex research, its Belson pages naming the concerts at Morrison Planetarium; and the paper's page at Oxford
Academic, whose abstract says synchrony lets the colony "glow most brightly when the prey are most likely to be
active". The Smithsonian Folkways page of the *Highlights of Vortex* album refused the fetch (403), so there is no
sound exhibit.

```rust
fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Vortex",
            "Jordan Belson and Henry Jacobs, Morrison Planetarium, San Francisco, 1957",
            "Star, interference and zoomer projectors thrown on a black dome, the sound whirled round it by hand.",
        )
        .see("See it at the Center for Visual Music", "https://www.centerforvisualmusic.org/Belson"),
        Exhibit::real(
            "Cave glowworms glowing together",
            "Andrew Maynard and David Merritt, University of Queensland, 2013",
            "A cave colony's light rises and falls as one, so it glows brightest when the prey are flying.",
        )
        .see("Read the study", "https://academic.oup.com/icb/article/53/1/154/627390"),
    ]
}
```

Wired in on November 30, 2026, with two more labels. The sound: the Center for Visual Music's Belson page, on "Jordan
Belson and Henry Jacobs' experimental concert series at Morrison Planetarium" (Folkways' album page still refused).
The place: Discover Waitomo's page for the Glowworm Caves ("take a boat ride through the glowworm grotto"; "Open daily";
"Pre-Booking is Essential"), fetched that day.
