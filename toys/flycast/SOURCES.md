# Duffer's Fortnight: sources

What the toy follows and what it draws. It loads no data: the river is a few functions (`src/river.rs`,
mirrored in `src/glass.wgsl`), the line a chain of beads (`src/cast.rs`), the trout and the hatch a few
rules (`src/trout.rs`), the picture painted by code (`src/ground.rs`, `src/glass.wgsl`, `src/scene.rs`).
Every quotation below is from the page named, fetched on December 28 or 29, 2026.

## The place

- **The River Test at Stockbridge, Hampshire, in the mayfly.** Wikipedia, "River Test"
  (https://en.wikipedia.org/wiki/River_Test): "The River Test is a chalk stream in Hampshire in the south of
  England"; "The river is used for fly fishing for trout from its source to its tidal limit"; "From
  Chilbolton the river goes through the villages of Leckford, Longstock, Stockbridge and Houghton".
- **The Houghton Club.** The Grosvenor, Stockbridge (https://thegrosvenorstockbridge.com/sporting/fishing):
  "Home to The Houghton Club, the oldest fly fishing club in the world, founded in 1822". (Whether it is
  the oldest is disputed elsewhere; the museum card says only that it has fished there since 1822.)
- **The mayfly.** Wikipedia, "Ephemera danica" (https://en.wikipedia.org/wiki/Ephemera_danica): "The
  adults mainly can be found in May–June (hence the common name of mayfly)"; "in subimago they are dull and
  yellowish with brown veins"; "The lifetime of adults is very short (around four days at the most)"; they
  "usually are food for swallows, trout". The toy's duns are dusky yellow with upright wings.
- **Duffer's fortnight.** Sportfish, "Mayfly chalkstream fishing guide"
  (https://www.sportfish.co.uk/blog/mayfly-chalkstream-fishing-guide): "The peak weeks of the season are
  often referred to as 'duffer's fortnight'", "that magical period when the mayfly hatch reaches its
  crescendo and, supposedly, anyone can catch!" The brief's "late May" is kept as the museum's "from
  mid-May" (the search's summaries give mid-May to early June; no fetched page gives the dates).
- **Gin clear.** G. E. M. Skues, *Minor Tactics of the Chalk Stream* (1910; Project Gutenberg #76776,
  https://www.gutenberg.org/ebooks/76776): "The result is a glassy glide, gin-clear, with an air of unusual
  smoothness".

## The rules it follows

- **Faster water mid-stream, and drag.** Skues, the same book: "such a pace that there is an immediate
  drag upon any floating fly which is laid upon the current"; "if one pitched a fly over their noses, it
  was past them before they could rise to it, and if one pitched it up enough to give the fish a chance to
  take it they wouldn't, because there was a prompt and streaky drag if the line were, as it could hardly
  help being, the least little bit across stream. Even the natural fly would sail over them unmolested."
  And: "Of all trials of the chalk-stream angler, perhaps drag is the worst." In the toy the current is
  fastest in a thread down the middle (`river::current`, 0.3 m/s at the banks to 0.92 in the thread); the
  line lies across it, the middle bellies downstream faster than the fly, and when the fly is pulled
  faster than the water under it, it skates and leaves a wake (`cast::measure_drag`). A trout coming up to
  a skating fly turns away (a refusal). The first switch makes the water one speed: no belly, no drag;
  the second lets a trout take a dragging fly anyway.
- **A line over a trout scares it.** A line or a fly slapped down within a trout's sight sends it down
  for a while (`round::line_events`); the third switch turns that off. The angler's craft as Skues gives it
  above: the fly laid "up enough", the line not over the fish.
- **Rises and the strike.** A trout holds in its lie under the current, rises to what passes over its nose
  (`trout::REACH`) and sips (`trout::SIP`); the strike must come after it has turned down with the fly and
  before it spits it (`round::STRIKE_FROM`, `STRIKE_TO`: 0.3 to 2 s). The numbers are drawn, not measured.
- **The cast.** A back cast must straighten behind before the forward cast (`cast::Timing`): a forward
  stroke too soon cracks the line like a whip and it falls in a heap; too late, the line has dropped on
  the meadow and the cast dies short. Harder strokes carry more line (3 to 15.5 m). The loop's unrolling
  is the rod tip's path, then the line falls as beads under gravity and air (`cast.rs`). The speeds are
  drawn for a 5-weight line.

## What is the toy's own

- The aim is the toy's: the fly goes toward the trout that rose last (`round::aimed`); the reader chooses
  when and how hard. A real angler aims too.
- The trout are drawn two and a half times their size and the angler 1.7 times, to be seen from the bank;
  the kept trout are drawn at one scale, so they compare.
- The hatch is pressed: 45 seconds a round. Left alone, an angler fishes the river (`round::ghost`): its
  trout are returned, never kept.
- A round ends with one trout netted, or with the hatch.

## The look

- **Paint on lit glass, as in *The Old Man and the Sea*** (Aleksandr Petrov, Pascal Blais Studio,
  Montreal, 1999). Wikipedia (https://en.wikipedia.org/wiki/The_Old_Man_and_the_Sea_(1999_film)): "a 1999
  paint-on-glass-animated short film"; "The film's technique, pastel oil paintings on glass, is mastered by
  only a handful of animators in the world"; "Petrov used his fingertips in addition to various
  paintbrushes to paint on different glass sheets", "each covered with slow-drying oil paints"; "to paint
  each of the 29,000+ frames"; made at "Pascal Blais Studio, a Canadian animation studio", "in Montreal over
  a period of two and a half years"; it won "the Academy Award for Best Animated Short Film".
- **As built** (`glass.rs`, `glass.wgsl`, `ground.rs`): the paint is kept on a glass as how much of a
  lamp's light it stops. What doesn't move (sky, willows, meadow, sedge, the gravel) is laid once in
  fingertip dabs, short strokes turned the way a finger sweeps there, each a little varied in colour. A
  dozen times a second a new frame is worked: the picture wanted (the water moved over that ground, the
  shapes over it) is compared with the paint, and only where they differ is the paint moved, a
  fingertip's breadth, the old paint smeared the way the change runs, so a moving thing leaves its ghost
  as Petrov's do. Every frame the glass is lit from below: thick paint dark, thin paint glowing, with the
  ridges a fingertip leaves, the oil's grain, and strokes along the current. The evening light up the
  stream is the toy's own.

## The sound

- **The musical glasses, as Gluck played them in London in 1746.** Wikipedia, "Glass harp"
  (https://en.wikipedia.org/wiki/Glass_harp): "He performed in London in 1746"; his instrument "consisted
  of 26 goblets", "filled with spring water"; it "is played by running moistened or chalked fingers around
  the rim of the glasses"; tuned by "filling the glass with water until the desired pitch is achieved".
- **Made live** (`src/sound.rs`): each glass a few sine partials swelling under a rubbing noise with a
  slow tremolo, tuned to a pentatonic from D (drawn: no source gives Gluck's tuning). A glass sings when a
  trout takes; a chord of them when one is netted. Under them: the river's murmur and gurgle round the
  weed, the line's swish through the air (rising with its speed), the stroke's whoosh, the loop's tick as
  it turns over and a crack when it is whipped too soon, the fly's touch on the water, a rise's bubble and
  splash (panned where it is), the hiss of a dragging fly, and the reel's click check as a trout runs. A
  cuckoo in the willows now and then.

## Pass the phone

Up to four anglers, each in a colour (madder, ochre, cobalt, viridian): the hat band and the fly's hackle
are the angler's colour. A round becomes the next angler's at their first stroke after the last round
ended; each netted trout is kept on the meadow in its angler's row, drawn at one scale, the newest one
replacing their last. A round no one cast in keeps nothing. Kept while the toy is open (and in its save).
