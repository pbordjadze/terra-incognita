# Flamingos: sources

Every page below was fetched on December 3, 2026; quotations are from those pages. What the toy invents is
said under each heading.

## The place: Lake Bogoria, Kenya

- Wikipedia, *Lake Bogoria* (https://en.wikipedia.org/wiki/Lake_Bogoria): 0°15′N 36°06′E, Baringo County,
  in the Gregory Rift; about 200 hot springs, "mostly along the shoreline", and "at least 10 geysers" erupting
  "up to 5 m"; springs over 40 °C and "up to 99 °C at vents"; a soda lake of pH 10.5, salinity about 40‰;
  *Arthrospira fusiformis* (spirulina) dominates the phytoplankton and the flamingos feed on it; the
  cyanobacteria support "up to 2 million flamingos"; the Siracho Escarpment to the east.
- Key Biodiversity Areas, *Lake Bogoria National Reserve* (https://www.keybiodiversityareas.org/site/factsheet/6435):
  "a series of spectacular hot springs and geysers" on the western shore; the Siracho escarpment "rises
  abruptly from the lakeshore"; "The water usually supports a dense bloom of the cyanophyte Spirulina sp.";
  "Spectacular congregations (estimated at up to 2 million birds) occur at times."
- Wondermondo, *Loburu* (https://www.wondermondo.com/Countries/Af/Kenya/RiftValley/Loburu.htm): "Loburu Hot
  Springs form the largest geothermal field at Lake Bogoria"; "Temperature of springs is between 39 and
  98.5 °C"; one geyser in 1995 "up to 3.5 m high, erupting every 5 – 8 minutes".

Drawn: the view is from the sinter beside the Loburu springs, looking east across the lake to the
escarpment. Two springs are on the beach; their pools, rust-stained rims, how often they spout (every
25–40 s here, much more often than the real ones, so a visitor sees one) and how high (2.6 and 1.8 m) are
invented within the measured range. The wind off the shore is invented.

**A fact in the brief corrected:** the brief calls the lake "pink with algae". Its bloom is *Arthrospira*,
a blue-green cyanobacterium; the pink is the flamingos, whose colour comes from the pigments in what they
eat. The toy paints the water a pale green and the far water pink with birds.

## The real thing: lesser flamingos marching

- Animal Diversity Web, *Phoeniconaias minor* (https://animaldiversity.org/accounts/Phoeniconaias_minor/):
  "males initiate and perform ritualized group displays"; side-to-side neck swinging "is known as head
  flagging"; "Some individuals perform wing salutes"; flock noise "Vocal roaring, which resemble the roar of
  surf"; "continuous goose-like honking calls"; feeding "with their head inverted and their bill floating on
  the surface of the water"; plumage "pale pink to red with black primary and secondary wing feathers";
  "thin, pink legs"; bills "dark red … which appears black when seen at a distance".
- Wildfowl & Wetlands Trust, *Flamingo breeding activity, a few insights*
  (https://www.wwt.org.uk/news-and-stories/news/flamingo-breeding-activity-a-few-insights-1): head-flagging
  "is most often started by the tallest, pinkest males"; wing saluting, where "the flamingo lowers one wing
  to the side and flashes it open"; "you may see the birds charge up and down … This is called marching";
  "Lesser flamingos are the species that excel at marching."
- Wikipedia, *Lesser flamingo* (https://en.wikipedia.org/wiki/Lesser_flamingo): the smallest flamingo,
  80–90 cm tall; "feeds primarily on Spirulina"; "the much more extensive black on the bill".

Drawn (the simulation, `src/flock.rs`): the rules are a model, not measured. Marchers keep a body's
width apart, steer toward and match the heading of neighbours within 1.9 m, and the group's heading is
carried by its front; strides are coupled as Kuramoto's oscillators so legs fall into step (the "conveyor
belt" a search summary quoted from Live Science, whose page refused our fetch: not quoted here); flagging
comes in bouts that spread from neighbour to neighbour, and each turn of a head is a call. Feeders join a
group that passes them and a crowded group sheds birds at its edge. Pace, stride rate (1.9 a second),
group size and turn timing are invented.

## The look: Ryan Larkin, *Walking* (NFB, 1968)

- NFB, *Walking* (https://www.nfb.ca/film/walking/): Larkin "employs a variety of techniques--line drawing,
  colour wash, etc.--to catch and reproduce the motion of people afoot"; animation camera Raymond Dumas and
  William Wiggins; music David Fraser, Pat Patterson, Christopher Nutter.
- ONF, *En marchant* (https://www.onf.ca/film/en_marchant/): « Les couleurs en détrempe sont l'une des
  techniques impressionnantes utilisées dans ce film » ; « Pas de commentaires. Une trame sonore qui comble
  le silence. »
- An article on Larkin in *Take One* (September–December 2004; its author not legible in the fetched PDF), via Athabasca University
  (https://takeone.athabascau.ca/index.php/takeone/article/download/1274/1259/1274-5044-1-PB.pdf): Larkin's
  proposal was "a film based on sketches he had drawn of people walking around"; it took two years: "I was
  developing my Oriental brush work with water colours and human figures … I had mirrors in my little office
  and I would go through certain motions with my own body"; "Larkin abandoned background movement for a
  blank white screen"; "Using a combination of line drawing and colour wash". Earlier, for *Cityscape* and
  *Syrinx*, charcoal on "a dense sheet of paper".
- Wikipedia, *Walking (1968 film)* (https://en.wikipedia.org/wiki/Walking_(1968_film)): two years, "perfecting
  new ink wash painting techniques"; nominated for the Academy Award at the 42nd Academy Awards.
- TIFF, Canadian Film Encyclopedia (https://cfe.tiff.net/content/films/walking): "charcoal drawing and colour
  wash".
- Psyche (https://psyche.co/videos/an-oscar-nominated-animation-that-celebrates-walking-with-humans): "The
  film starts with slightly melancholic music" and "an upbeat shift in the music ushers in a bevy of
  different types of walks and walkers".

As built: every bird is drawn anew twelve times a second, each in one of three manners kept for that bird
(`src/figure.rs`): a pen line in thinned ink (outline, the neck's two contours, single-line legs); a flat
pool of rose wash; or calligraphic carmine brush strokes with an off-register wash under them. The washes
are laid as pigment (absorbance, the most any brushful left: one wet wash does not darken where its strokes
cross) and dried by `src/paper.wgsl`, which carries pigment to each wash's rim, settles it into the paper's
tooth and lets its edge creep. The pen and brush lie over the dried wash. Then the sheet is shot by the
camera (`src/camera.wgsl`): a little jiggle on the pegs a drawing, weave, grain, an exposure's flicker,
dust. The setting is held from one seed (an animator's held background), and kept pale; Larkin had none.

Invented or not documented: what paper and which inks (the sources name colour wash, détrempe, brush with
watercolour and line drawing, not makes); whether *Walking* was shot on ones or twos (twos here); the film
stock; the three manners being kept one to a bird (in the film the manner changes from sequence to
sequence, not bird to bird in one shot); the colours.

## The sound

- **The sound:** the sources name the film's composers and its "trame sonore" but not its instruments; the
  Psyche page describes its music as first melancholic, then upbeat as the walkers arrive. NFB prints of
  1968 carried an optical track (the kit's `voice::optical::Track`: highs gone past 7 kHz, a faint hiss);
  that is an assumption, not a fetched fact. Everything in the sound is drawn from the simulation
  (`src/sound.rs`): each head turn while flagging is a call, a buzzing reed through two formants (the
  "goose-like honking"), and the whole lake chatters with them, more while the group flags; the far flocks are pink noise in two bands, the "roar of surf"; each footfall of
  the group (its mean stride) is a slosh of the shallows, as loud as the feet are in step, a patter when
  they are not; a plucked string (Karplus and Strong, 1983) plays a note every stride while the group
  marches, walking up D major pentatonic, and rests with the feet when it halts (after Psyche's
  "upbeat": the instrument is invented); the springs bubble and roar. Mono, as one optical track is.
