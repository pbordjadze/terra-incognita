# Spawning: sources

Spawning (a working title) is the reef flat at Heron Island, on the southern Great Barrier Reef, on one of
the few nights after the November full moon when its corals spawn, seen from under the water: the polyps
set their bundles of eggs and sperm, the colonies let go together in the dark, the bundles rise and open at
the surface, and eggs are fertilised where they meet another colony's sperm while fish eat what they can
see. Every page below was fetched on December 28, 2026 and is quoted or summarised from that fetch. Nothing
is bundled: the toy loads no files; the reef, the water, the light and the sound are made by code.

## The place and the night

- UQ News, "Colourful coral spawning event captured on film", March 3, 2014
  (https://news.uq.edu.au/2014-03-03-colourful-coral-spawning-event-captured-film): the spawning at UQ's
  Heron Island Research Station is reproduction "on a massive scale", one of the reef's most colourful
  events, and typically happens five to seven nights after the November full moon.
- UQ News, "Coral puts on a show at Heron Island", November 25, 2003
  (https://news.uq.edu.au/2003-11-25-coral-puts-show-heron-island): the station's staff watch it each year;
  it usually comes five to eight nights after the November full moon, though weather and temperature can
  delay it; worms and fish spawn at the same time.
- The toy's nights are four to seven after the full moon (`night.rs`; the first night it opens on is the
  fifth). Its reef spawns a little under two hours after sunset on screen; that hour is ours (see below).

## The phenomenon

- Bay, Heyward and Negri (AIMS), "Explainer: mass coral spawning, a wonder of the natural world", The
  Conversation, November 15, 2017
  (https://theconversation.com/explainer-mass-coral-spawning-a-wonder-of-the-natural-world-87253): most
  spawning corals are hermaphrodites that pack eggs and sperm into bundles; corals release their gametes
  after dark; the timing is linked to seawater temperature, the lunar phase and the daily light-dark cycle;
  "The bundles float to the surface and open, allowing the eggs meet compatible sperm"; fertilised eggs
  become larvae that settle and start new colonies; the event was first described on the central Great
  Barrier Reef in 1984.
- Setting: AIMS image captions and a study found through a search (AIMS, https://www.aims.gov.au/node/4122/
  and its neighbours) describe colonies about 30 minutes before spawning "in a 'setting' mode, in which
  egg-sperm bundles are already visible at the mouth-opening of each polyp". The toy's colonies set for
  four seconds on screen (about 36 minutes) before they let go (`reef::SET_S`).
- Lin, Takahashi, Mulla and Nozawa, "Moonrise timing is key for synchronized spawning in coral Dipsastraea
  speciosa", PNAS 118(34), 2021 (https://pmc.ncbi.nlm.nih.gov/articles/PMC8403928): "moonrise timing shifts
  an average of 48 min each day"; after the full moon there is a dark interval between sunset and moonrise;
  shading corals shifted spawning ("spawning always occurred 5 d after shading commenced"); moonlight
  suppresses spawning and the dark period triggers it. Synchronisation "is thought to have evolved in order
  to increase gamete density and ensure high levels of fertilization"; predator satiation "acts to increase
  the likelihood of survival"; spawning in near-complete darkness "may reduce the risk of visual predatory
  fish preying on spawned gametes". Their corals spawned about 21:00 to 22:00. The paper is about one
  merulinid; a 2025 study (Coral Reefs, found by a search, not fetched) notes that for Acropora moonlight is
  thought the main cue. The toy's moon rises 48 minutes later a night (`night::MOON_LATER_MIN`), and with
  "Wait for the dark" on the reef's colonies don't spawn once the moon is well up.
- Heyward and Babcock, "Self- and cross-fertilization in scleractinian corals", Marine Biology, 1986 (JCU
  ResearchOnline, https://researchonline.jcu.edu.au/24209/), at Orpheus Island, November 1984: "In all
  species, cross-fertilization was the dominant mating pattern"; cross-fertilisation was possible "until at
  least 6 h after spawning"; *Montipora digitata* "cross-fertilized exclusively", while *Acropora tenuis*
  and two *Goniastrea* "were capable of self-fertilization, but to varying extents". The toy's eggs are
  fertilised only by another colony's sperm while "Need another colony" is on (a simplification: some
  Acropora self a little); off, a colony's own sperm counts as much as any.
- Pratchett, Gust, Goby and Klanten, "Consumption of coral propagules represents a significant trophic link
  between corals and reef fish", Coral Reefs 20, 2001 (https://researchonline.jcu.edu.au/1455/): "Thirty-six
  species of diurnal reef fish were seen to consume coral propagules released during mass coral spawning";
  two damselfish "feed almost exclusively on coral propagules during mass coral spawning". Westneat and
  Resing (Coral Reefs, 1988; its abstract seen only through a search, the page refused) found two reef fish
  (*Acanthochromis*, *Abudefduf*) satiated, stomachs over 90% full, while spawn was in the water. The toy's
  fish are damselfish-shaped cut-outs; each is full after 22 bites and empties over two minutes
  (`water::BITES`, `DIGEST_S`, ours).

How the toy follows these (`reef.rs`, `water.rs`, `night.rs`):

- Fifteen Acropora colonies (tables, staghorn, corymbs, fingers) in two rows, their shapes drawn, not
  surveyed. Each lets go of 64 bundles (the back row 32) over 1.6 s; a real colony lets go of far more.
- Bundles rise in about seven seconds on screen and each opens into three eggs and a share of sperm. The
  sperm spreads along the surface, drifts with the current and a finger's wind, and halves every nine
  seconds (`SPERM_HALF`). An egg is fertilised at a rate in proportion to the other colonies' sperm where
  it floats (`FERTILISE`). These numbers are ours, chosen so that colonies spawning together fertilise most
  of their eggs and a colony alone none. The dawn's count is of the toy's drawn eggs, not a real colony's.
- The fish see a drop from about a tenth of the screen's width by day and a thirtieth in the dark (`SEE_DAY`,
  `SEE_DARK`), so bundles let go in the twilight or the moonlight are eaten and those let go in the dark
  mostly are not.
- Invented: the time scale (nine minutes a second), the reef spawning a little under two hours after sunset
  (from 11.5 to 14 s on screen), the spread of colonies' times (about a second on screen), the larvae count,
  and their settling at dawn: the explainer says fertilised eggs become larvae that settle and start new
  colonies, which takes days of drifting, not one night; the toy's dawn shows where they will go.

## The look: Bill Ham's light paintings

- Bill Ham's own pages (https://billhamlights.com/?p=81): in fall 1964 "He experimented with kinetic
  materials, and built a 4′ x 6′ light mural 'programmed' to operate indefinitely", installed at the Red
  Dog Saloon, Virginia City, Nevada; "The transparent overhead projector provided a projection system
  uniquely suitable"; he "developed a technique of spontaneous projection painting"; at the Avalon Ballroom
  in 1966, "his own distinctive use of the overhead projector with liquids"; Alfred Frankenstein (January
  1966): "What I like most about Ham's method is that is is the artist's hands at all times"; at SFMOMA in
  February 1967, a composition "with six or eight projectors".
- Liquid light show, Wikipedia (https://en.wikipedia.org/wiki/Liquid_light_show): "American shows were
  generally built around the overhead projector with the liquids in large clock cover glasses"; layers of
  glass "with one or two liquids" (oil and water-based); "different coloured water based dyes were used in
  each layer, which slowly boiled"; "The surface tension of the liquids largely retained the mixtures";
  "Ham pioneered kinetic lighting and actually used this technique at the Red Dog Saloon back in 1965."
- A San Francisco Chronicle piece (found by a search, its text not fetched) has Ham using clear wall-clock
  crystals and food colouring; we use food colouring's water dyes, which the Wikipedia page supports.

How the toy follows these:

- One projector, its stage a stack of glasses (`dye.rs`, `oil.rs`, `water.wgsl`): water dyed with food
  colouring (cyan, magenta and yellow, which take away the red, the green and the blue of the lamp's white
  light, so they mix as dyes do, darker, never lighter), and drops of oil in it. Oil and water don't mix:
  each drop is held round by its surface tension, pushes the water and its dye aside, presses against its
  neighbours with a fine meniscus between them, and runs into one that it is pushed deep into, their dyes
  mixing. Each drop is a lens, brighter and more deeply coloured where it is thick, with a thin dark line
  just outside its edge and the light gathered just inside. The water's dye "slowly boiled" in the lamp's
  heat (the Wikipedia page's words): it gathers a little thicker at the walls of drifting convection cells.
  The water is a grid carried along one slow flow, the lamp's heat stirring it in eddies; the drops ride
  the same flow, rise slowly (oil is lighter) and pool under the surface. Above the surface is a glass of
  its own, the sky's dye.
- "The artist's hands at all times" (Frankenstein, above): the hand at the projector adds a drop of clear
  oil every few seconds, rocks the dish now and then so a slow swirl turns somewhere, and at dawn wipes the
  dish, the drops shrinking away, before the next night's drops are laid.
- When a colony lets go, drops of oil in its colour come from among its polyps and from its bundles on the
  way up, and its dye washes into the water over it, so the water fills with cells of colour that the
  bundles shoulder aside. Each reader's colony has a strong colour; the reef's own are paler (lilac, peach,
  coral, violet, cream). The sperm on the surface dyes the water under it its colony's colour. Where a
  reader's colony's eggs meet another colony's sperm, the two dyes run together in a drop that opens there,
  and the light gathers in it for a few seconds (strongest for two readers' colonies).
- The bundles and eggs are drops of tinted oil on the stage glass: each a small lens with a bright eye, no
  outline. The reef is ink on the lowest glass, the far reef and the sea bed ink thinned with water so the
  dye shows through; the fish are black cut-outs on the glass, moved by hand. A second projector throws the
  moon, a clear white spot.
- The sky's glass changes as a second projector's slide is dissolved into the first: their light mixed,
  not their dyes (which would muddy to brown between dusk and night). At dusk the sunset's yellow goes
  from the water first, its rose after it, so the night's cyan comes in through violet, never green.
- The throw on the wall (`projector.wgsl`): the clock glass's round rim cuts the corners, the liquids
  climbing it in a dark meniscus and its thick edge catching the light, the bare wall beyond; the Fresnel
  lens's rings faintly in the light, colours parting a little toward the edges, specks on the stage glass.
- A finger is the hand on the glass: pressed, the drops under it are pushed out and a faint ring of light
  spreads; dragged, the dish swirls as hard as the finger moves, winding a thread of its reader's dye.
- Invented: what each liquid stands for (blue the night and the depth, rose and orange the sunset, a
  colour for each reader's colony), the oil coming from the colonies, the reef and fish as ink and cut-outs (Ham's pages name liquids, slides and film, not these), the lens's
  look, the bloom where two colonies meet, the convection cells' size, the hand's rhythm.
- Why not Yoram Gross (the brief's suggestion): his aerial image is claimed by another toy of the same
  batch week (bowerbirds, Bunya Mountains). Other Australian styles fetched or checked (Bruce Petty, Harry
  Julius, the Cantrills, Dušan Marek, Hirschfeld-Mack) are claimed. Ellis D Fogg, Sydney's liquid light
  show pioneer, was the first choice, but no fetched page describes how his shows were made
  (https://en.wikipedia.org/wiki/Ellis_D_Fogg names his shows and their years, not their method), so the
  toy follows the American who is documented.

## The sound

- Fred Calvin Marshall, Encyclopedia of Arkansas
  (https://encyclopediaofarkansas.net/entries/fred-calvin-marshall-3759): Marshall, a bassist and inventor
  of instruments, with Bill Ham and the drummer Jerry Granelli formed "Light Sound Dimension (LSD), which
  gave its first public performance in San Francisco in 1967"; its performances combined Ham's visual
  displays with experimental jazz.
- A 1968 review quoted on a fan archive (found by a search, not fetched) says light and sound improvise
  together for an hour a showing.

How the toy follows these (`sound.rs`, `toy_kit::voice`):

- A bass and a drummer, nothing recorded. Each colony's letting go plucks the bass at its own note (E minor
  pentatonic from E2, left to right), a string in Karplus and Strong's manner; the reef spawning together
  is a run of notes. A held finger is a mallet roll on a cymbal, louder as the polyps set; each egg
  fertilised is a small ping of the ride's bell, so a rich slick glitters; a fish's bite is a stick on the
  rim; brushes circle a snare from the first light, more in the dark; a finger on the dish is a mallet's
  stroke on the cymbal at once, with a struck note of its bell; a friend's touch is a higher bell of its
  own; brushes swish a stroke a beat; the twilight is the bass bowed low on its open E, fading as the dark
  comes, and from the first light the bassist walks, a soft note on the scale every second or two while
  nothing else is plucked; the moon coming up is a bowed harmonic. Where a reader's colony meets another
  in a bloom, the bell rings both colonies' notes. A friend's colony is heard where it stands; a friend
  leaving is their note and then the fifth under it.
- Attested: a bass and drums, experimental jazz, improvised beside Ham's light. Drawn: every sound's shape
  and which event plays which (the recordings were not heard).

## Played together

Friends on their own phones (`friends.rs`, `toy_kit::together`) each keep one colony: the first the middle
table, the next its neighbours on the left and on the right (near enough that their slicks meet), then the staghorn further left. The keeper (the
lowest seat) sends the night (its round, seed and clock) three times a second; the others follow it,
starting that night if it is another one. Each reader's holding and letting go are sent as they happen;
the wind on the slick five times a second at most; at dawn the keeper sends the night's larvae. A friend
who leaves hands their colony back to the reef's own, which spawns on the reef's time if it hasn't yet.

What shows a friend, the same on every phone: each seat has its colour (the first rose, then gold, green
and orange), its colony lit from behind in it, its bundles, eggs and oil in it, and its sperm dyeing the
surface in it. A friend coming pours a drop of their colour over their colony, opening, with a ring
spreading from it; their touches are rings in their colour where they touch (sent as places), with their
own bell; their drags swirl the dish with a thread of their dye; where their colony and another meet at the
surface their colours run together in a drop that opens there. At dawn the larvae swim down and settle on
the reef, specks of each colony's colour on the ink (the count, in the world), still lit as the next night
begins; the line at the top gives the numbers. A friend leaving: their colony's light gathers and goes out
over four seconds, a last drop of their colour lets go of it and rises, a ring closes on it, and their note
falls.

Both phones keep the same night: the dish, the water and the reef step thirty times a second of the night's
clock, not of the frame's; every random draw in them comes from the night's seed (a stream for each colony,
and hashes of the step), never a phone's own; a new night lays the same dish on every phone. A follower
measures how long a word takes to come (it asks, the keeper answers at once, half the time there and back)
and keeps the keeper's clock that far ahead; a reader's letting go carries the night's time it happened,
and a phone that hears it late lets go at once what the colony would have let go already, as far up as it
would have risen. A reader's letting go, like a touch, takes effect a quarter second after it, at the same
step on every phone. A friend who came in the middle of a night laid their dish fresh, so every two seconds
(and at once when a friend comes) the keeper sends its oil's drops and its fish, all of one step, and the
others take them as their own (the fish slide there over a few steps).
Everything heard is checked (finite, in range, the right length) before it is used.

## A fact in the brief that the research corrected

- The brief has the colonies release "at dusk". They release after dark: at Heron Island on a night five to
  seven after the November full moon, and in the PNAS study two to three hours after sunset. The toy's dusk
  is when the polyps set; the release comes in the dark.
- "Bundles from different colonies must meet": mostly, but not strictly. Cross-fertilisation dominates, and
  some species (among them an Acropora) self-fertilise to an extent (Heyward and Babcock, 1986).
