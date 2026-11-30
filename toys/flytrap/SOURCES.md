# Flytraps: sources

The toy is drawn from code: no data files. What follows says what each part rests on, quoting the pages
as fetched (November 30, 2026), and what is invented.

## The place

- Wild Venus flytraps grow only around Wilmington, North Carolina. NC State's College of Natural
  Resources ([five things about Venus flytraps](https://cnr.ncsu.edu/news/2021/01/five-things-about-venus-flytraps)):
  "They only occur naturally within a 75-mile radius around Wilmington, North Carolina." and "Venus
  flytraps live in the wet, open longleaf pine savannas, which need frequent fires to keep the stands
  open." (Other sources give 70 to 100 miles; the toy says "near Wilmington".)
- The Green Swamp Preserve (The Nature Conservancy, Brunswick County) is where Davis et al. (2019) and
  Youngsteadt et al. (2018) watched wild traps. The toy's place: about 34.07° N, 78.28° W.
- The scene: sand and sphagnum under longleaf pines, wiregrass in bunches, pitcher plants (*Sarracenia
  flava*) at the back, a flower stalk rising out of the frame. Laid out by hand, not mapped.

## The rule the traps follow (trap.rs)

- **Counting to two.** Böhm et al. 2016, *Current Biology* 26: 286–295
  ([PMC4751343](https://pmc.ncbi.nlm.nih.gov/articles/PMC4751343/)): "two mechano-electric signals
  received within about 30 s of each other are judged sufficient to close the trap", and "Note that
  after the first applied AP, the trap was still open; to close the trap, the first and second stimuli
  needed to be consecutively applied". The introduction gives "within 15–20 s of each other"; the toy
  uses the discussion's 30 s.
- **Why two: calcium.** Suda et al. 2020, *Nature Plants*, as reported by NIBB
  ([press release](https://www.nibb.ac.jp/en/pressroom/news/2020/10/06.html)): "the first stimulation
  increased the intracellular calcium concentration in the leaf blade", "the second stimulus further
  raised the calcium ion concentration", "the trap only closes when the intracellular calcium
  concentration exceeds a certain threshold", "the intracellular calcium concentration decreased with
  the passage of time after the initial burst", and the trap stays open if the interval "exceeded about
  30 seconds". The toy keeps one number for the calcium: each touch adds one, it decays exponentially,
  and the threshold is 1.5, with the time constant set so one touch falls to 0.5 in 30 s. The real
  curve's shape is not this simple. Suda's team saw the calcium as green fluorescence spreading from
  the touched hair; the toy shows the count instead in gold on the trap: the touched hairs, and a group of
  three of the jaw's teeth for each touch, the gold drawing back tooth by tooth as the calcium falls (below).
- **Five to seal.** Böhm et al. 2016: "five APs necessary for significant gene expression" (of the
  prey-digesting enzymes), counted from the first touch, including the two that close the trap; and
  "Ongoing mechanical stimulation of the trigger hairs by the insect as it tries to escape initiates the
  hermetical sealing of the capture organ into a green stomach." **The brief said "five more seal and
  digest"; the paper counts five in all.** The toy seals at five in all.
- **The snap.** Forterre, Skotheim, Dumais & Mahadevan 2005, *Nature* 433: 421–425, "How the Venus
  flytrap snaps": a snap-buckling instability of the doubly curved lobes, closing in about 100 ms
  (from the abstract as summarised by search; the HAL page refused the fetch). The toy's lobes bulge
  one way open and flip to a cavity as they shut, hardly moving at first and then all at once
  (`snap_curve`).
- **Snap times, reopening, death.** Davis, Linehan, Martin et al. 2019, *The American Naturalist*,
  "Testing Darwin's hypothesis about the wonderful Venus flytrap: marginal spikes form a 'horrid prison'
  for moderate-sized insect prey" ([PDF](https://ib.berkeley.edu/labs/martin/papers/Davis2019AmNat.pdf)):
  "The average trap closure time was 283 ± 29 ms (mean ± SE) for the first closure, 383 ± 43 ms for the
  second, and 528 ± 62 ms for the third, and the few traps that survived to four closures took 772 ±
  374 ms"; "If the trap fails to capture an insect, it takes between 2 and 3 days for the trap to
  reopen"; "after a few closings, traps rapidly die." The toy uses those four snap times by closing, and
  kills a trap after its fourth; a new leaf then grows from the heart (compressed).
- **Small prey slips out.** Davis et al. 2019, quoting Darwin's *Insectivorous Plants* (1875, p. 312):
  "small insects will be able to escape between the spikes, a moderately sized insect will be 'pushed
  back again into its horrid prison with closing walls'". The chances an insect slips out of a loosely
  shut trap (an ant most likely, a spider least) are invented.
- **What gets caught.** Youngsteadt et al. 2018, *The American Naturalist*, "Venus flytrap rarely traps
  its pollinators" (EurekAlert release): pollinators "a green sweat bee" and beetles; "Venus flytrap
  flowers are elevated on stems that stand fairly high above the snap traps of the plant". Press
  coverage of the paper names crawling prey, spiders and ants, as most of the catch. Davis et al. found
  "similarly low prey capture rates in the Green Swamp Preserve": most insects in the toy drink at the
  rim and leave.
- **Compressed.** Digesting (a week or more) takes 38 s, an empty trap's two or three days about 20 s,
  a new leaf's growth 16 s. The snap and the insects run at their own speed. The insects are drawn a
  little larger than life against the traps, so they read on a phone.

## The style: an F. Percy Smith nature film, stencil-coloured (render.rs, print.wgsl, stencil.wgsl)

- **Smith.** F. Percy Smith made nature films for Charles Urban's companies (Kineto) from 1910;
  *The Birth of a Flower* (1910) "was the film that brought Percy Smith firmly into the public eye"
  ([Traum und Exzess](https://traumundexzess.com/2016/08/06/time-lapse-and-color-2/)). His plant
  machine (Science Museum Group Journal, "Tinkering with nature"): "This contraption enabled Smith and
  his assistants to take pictures, at equal intervals, of a plant's development." The toy shoots as he
  did: low and close on the plant, shallow focus, on orthochromatic stock, at about 16 frames a second,
  the plant's slow movements in time-lapse.
- **Orthochromatic stock.** [Panchromatic film](https://en.wikipedia.org/wiki/Panchromatic_film):
  orthochromatic film was "insensitive to red", rendering blue skies "as perpetually overcast" and red
  lips "nearly black". So the toy's print gives the traps' red insides a dark grey, the sky white, the
  yellow pitchers darkish, before any colour is laid on.
- **Pathécolor stencils.** [filmcolors.org, Pathécolor / stencil coloring](https://filmcolors.org/timeline-entry/1218/):
  "Stencil coloring required the manual cutting, frame by frame, of the area which was to be tinted onto
  another identical print, one for each color. Usually the number of colors applied ranged from 3 to 6.";
  "the acid dye was applied by a continuous velvet band"; "Stencil colored films can be identified by
  the sharp outlines that define the colored areas."; "Color hues were most often soft pastels."
  [The Bioscope](https://thebioscope.net/2008/04/06/colourful-stories-no-9-they-do-it-with-stencils/)
  on Pathé's pantograph (1908): a master print rear-projected onto a "ground glass screen", the operator
  moving "a pointer over the screen" while "a needle at the other" cut the stencil; "About one metre of
  film per colour was produced in an hour." [Wikipedia, Pathécolor](https://en.wikipedia.org/wiki/Path%C3%A9color):
  the operator traced with "a blunt stylus".
- **As built.** Each drawing is made twice over, as the print and its stencils were: first the
  black-and-white positive at half size (the greys orthochromatic stock would give, the lens's shallow
  focus), then six stencils (carmine, green, blue, yellow, amber and a gold), each cut for this frame from
  what is in it: following a simplified outline, not every tooth and hair, its edge wandering a pixel or
  two as a traced line does, and cut anew every frame, so the colour's edges boil while the picture holds
  still. Each stencil is laid nearly in register (a set offset for each colour, a slow drift, a small jump
  each frame), and its dye goes on flat, multiplied into the print, a little uneven down the film where
  the velvet ran. Then the print's dirt: grain new every frame, the exposure's flicker, the gate's weave,
  specks of dust, a scratch.
- **Invented.** Smith worked for Urban, whose colour was Kinemacolor, not Pathé's stencils; this pairing
  is the brief's, and no Smith film is known to have been stencil-coloured or to show a flytrap. The gold
  stencil, on the touched hairs and a group of teeth for each touch the trap holds, is the toy's own: a colourist cut what was in the picture,
  and the count isn't. The dye colours are chosen by eye toward the pastels the sources describe.

## The sound (sound.rs, piano.rs, traps.rs)

- **Live accompaniment.** Films of 1910 had no soundtrack; the hall played. *Film Index*, 10 December
  1910, as transcribed by [Hearing the Movies](https://hearingthemovies.blogspot.com/2009/07/traps-and-effects.html),
  lists the drummer's rack: "Sand Blocks", "Castanets", "Crash Cymbal", "Wood Block", "Tom Tom",
  "Triangles", "Tambourine"; behind the screen a "Mocking Bird Whistle", "Chimes", "Gongs". The
  [Silent Cinema Society](https://www.silentcinemasociety.org/the-american-fotoplayer) on the
  American Fotoplayer (from about 1912): pull cords for the "crash cymbals", telegraph-type keys for the
  "triangle, castanets, tambourine, wood block, snare drum, and cowbell", push buttons for the "bird
  whistle". These effects were called traps, which is the toy's pun.
- **As built.** A tired upright piano (two strings a key a few cents apart, each key a little out of
  tune, stretched partials, a felt hammer's knock) played by a pianist who keeps a light waltz in F until
  a trap holds a count, then goes to an agitato tremolo on a diminished seventh and back; the drummer
  catches each event: a wood block for a hair touched (with one high piano note), a snare roll while a
  count is held, the slapstick, crash cymbal and a crashing chord for the snap (duller as the trap ages),
  a snare tap and a rising note for each struggle, a chime and a low chord for the seal, the bird whistle
  and a run up the keys for an insect slipping out, a falling arpeggio as a trap reopens, the sand
  blocks for a probe on the sand. The hall has a short echo; the projector ticks faintly at sixteen
  frames. All synthesised.
- **Invented.** The flies' buzz (a reed through a comb-and-paper's formant): no source lists one. The
  waltz and the cue choices are the toy's; period cue sheets recommended stock moods like these, but
  none is followed note for note.

## The museum card (for `fn museum`, once the kit has it)

Each link fetched November 30, 2026:
- **Look:** *The Birth of a Flower*, F. Percy Smith for Kineto, London, 1910: "a sepia- and cobalt-toned
  series of flowers bursting into bloom", "a watershed moment in the use of what we now know as timelapse"
  ([BFI, 10 great natural history films](https://www.bfi.org.uk/lists/10-great-natural-history-films)).
  The BFI's Screenonline page for the film is archived and Smith's plant films aren't on BFI Player, so
  the card reads about it rather than shows it.
- **Look:** Pathécolor stencil colouring, Pathé Frères, Vincennes, from 1905: "Stencil coloring required
  the manual cutting, frame by frame, of the area which was to be tinted" (the Timeline of Historical
  Film Colors, Barbara Flueckiger, with frames from archive prints:
  [filmcolors.org](https://filmcolors.org/timeline-entry/1218/)).
- **Real:** the count, Böhm et al. 2016, *Current Biology*, "The Venus Flytrap *Dionaea muscipula* Counts
  Prey-Induced Action Potentials to Induce Sodium Uptake" ([PMC4751343](https://pmc.ncbi.nlm.nih.gov/articles/PMC4751343/)).
