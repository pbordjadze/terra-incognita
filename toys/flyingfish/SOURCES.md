# Flying Fish: sources

The sea off Speightstown, on the west coast of Barbados (13.25 N, 59.65 W). Every page below was fetched on
December 28, 2026; quotations are verbatim, as the fetch returned them. What is drawn or invented rather than
measured is said under each heading.

## The real thing

**The flying fish.** Wikipedia, "Flying fish" (https://en.wikipedia.org/wiki/Flying_fish):

- "They can travel at speeds of more than 70 km/h (43 mph)."
- "The flights of flying fish are typically around 50 m (160 ft)," and they "can use updrafts at the leading
  edge of waves to cover distances up to 400 m (1,300 ft)."
- "Maximum altitude is 6 m (20 ft) above the surface of the sea."
- "The fish spent 45 seconds in flight." "The previous record was 42 seconds."
- They "drop their tails into the water to push against the water to lift for another glide, possibly changing
  direction."
- "their periods of flight expose them to attack by aerial predators such as frigatebirds."
- "Barbados is known as "the land of the flying fish", and the fish is one of the national symbols of the
  country."

The taxi's tail beat: a search (not a fetched page; bioRxiv refused the fetch twice, 429) summarised a bioRxiv
preprint, "Why does a flying fish taxi on sea surface before take-off? A hydrodynamic interpretation"
(https://www.biorxiv.org/content/10.1101/765560.full.pdf), as giving tail beats of 50 to 70 a second with the
lower lobe in the water and a peak taxi speed of about 15 to 20 m/s, and a 2024 APS March Meeting abstract
(https://meetings-archive.aps.org/mar/2024/s27/13) as giving about 13.5 Hz. The toy follows the first (50 Hz
plus a hertz per metre a second of speed); the disagreement is open.

`game.rs` is a small model on those numbers, tuned rather than measured: a taxi from 8 m/s toward 22 m/s at up
to 22 m/s², lift going as the square of speed and holding the fish's weight at 15 m/s, drag taking it from 18 to
about 11 m/s in four seconds, so a single glide goes 30 to 60 m and climbs 1 to 4 m; lift a little stronger
under 0.8 m (the ground effect, named in the gliding literature but not quantified here), and, with the switch
on, the wind rising up the face of each wave lifting it when it is low. A taxi is limited to 1.5 s (0.85 s when
the tail drops in again), and a tail dropped in on a crest gains 2.5 m/s: both invented, for the game.

**The fish's look.** The fourwing flying fish (*Hirundichthys affinis*) is the Barbados fishery's fish; its
shape here (four large fins, a longer lower tail lobe, a blue back and silver belly) is drawn from general
knowledge of the family, not from a fetched description. The fish, the dolphinfish and the bird are drawn
far larger against the sea than they are (the fish 1.9 m on the screen's scale, against about 25 cm), as a
cartoon draws its actors.

**The dolphinfish.** Wikipedia, "Mahi-mahi" (https://en.wikipedia.org/wiki/Mahi-mahi): "Mahi-mahi are
carnivorous, feeding on small, pelagic bony fish (such as flying fish"; "mahi-mahi are fast swimmers, swimming as
fast as 50 knots"; "golden on the sides, and bright blues and greens on the sides and back"; "Mature males have
distinctive "foreheads""; "one very long dorsal fin extending from the head almost to the tail fin." Its chase
(12 m/s, quickening a metre a second every 100 m of the run and harder when far behind, a lunge within 3.2 m
while the fish is in or on the water) is invented; that it waits under a gliding fish and takes it where it
comes down is how the chase is commonly told, not from a fetched source.

**The frigatebird.** Wikipedia, "Frigatebird" (https://en.wikipedia.org/wiki/Frigatebird): "Frigatebirds remain
in the air and do not settle on the ocean"; "They do not land on the water but snatch prey from the ocean surface
using their long, hooked bills"; "They catch mainly small fish such as flying fish"; "The males have inflatable
red-coloured throat pouches called gular pouches"; "male wingspan can reach 2.3 metres". Invented: its stoop
(the wings folded for half a second, then a 0.95 s dive at where the fish will be, steering through its first
half), and that it can't take a fish skimming on its tail, only one clear of the water by 0.3 m: the page says
they do snatch from the surface, so this is the game's mercy.

**The sea.** Two trains of deep-water swell (34 m and 14 m, their speeds √(gλ/2π)) and a chop, growing as a
round goes on: invented numbers for a trade-wind day. The sargassum clumps on the surface are invented here.

**The floats.** Invented: a cork float with a pennant every 25 m of the run, the pennant going up as the fish
passes, a regatta's string of pennants across the card counting them (the best round's count in outline), and
a day boat with a fisherman at the best run's distance. They are the score, in the world. The pale paint on the
swell's tops marks where a tail dropped in counts as on a crest (the game's line, not a sea's).

**The hits.** Invented, as the cartoon's grammar: the held beat on a crest's touch and on a catch, the printed
sunburst, the ink burst, the column of a fish gone in. Invented too: the frigatebird steering its stoop for
most of the way down, and a fish that drops to the water escaping it.

## The place

Wikipedia, "Speightstown" (https://en.wikipedia.org/wiki/Speightstown): "It is situated 12 miles (19 km) north of
the capital city of Bridgetown, in the northern parish of Saint Peter"; "the second largest town in Barbados".
The coast drawn behind (low hills, palms, a parish church with a square tower, a jetty on piles, boats moored
off it) is drawn from nothing more particular than that: that Speightstown is in the parish of Saint Peter, so
has St Peter's church, and is a fishing town; the shapes are not drawn from any picture of them.

## The look

The style is the first animation of ICAIC, the Cuban film institute, in Havana. From "The History of Cuban
Animation: From ICAIC Cartoons to a Distinct National Art", Cinema Without Borders
(https://cinemawithoutborders.com/the-history-of-cuban-animation-from-icaic-cartoons-to-a-distinct-national-art/),
as the fetch summarised it: a small group began experimenting with animation in 1959, ICAIC's first year, Jesús
de Armas, Hernán Henríquez, José Reyes and Eduardo Muñoz Bachs among them; *El maná* and *La prensa seria* were
begun that year; "early animators had no large departments and no unlimited equipment or materials", and
Cuban poster, caricature and political cartoon traditions supplied their vocabulary. Wikipedia, "Cinema of Cuba"
(https://en.wikipedia.org/wiki/Cinema_of_Cuba), has the later line: "In 1974, Juan Padrón gave birth to Elpidio
Valdés".

Not from a fetched page: that *El Maná* was drawn under UPA's influence, and that Henríquez called the early
work colourful and simple, come from search summaries of Hernán Henríquez's interview with Animation World
Network (https://www.awn.com/animationworld/chat-hern-n-henriquez), which this session could not fetch. UPA's
manner itself, from Wikipedia, "United Productions of America" (https://en.wikipedia.org/wiki/United_Productions_of_America):
"its very flat, stylized design"; "UPA pioneered the technique of limited animation."

So this is a reading, done the long way where the process is known and invented where it isn't:

- **Paint on cels over a painted card.** Every animal is flat opaque paint (`cel.rs`: triangles of one colour,
  no shading) with an ink line on only some of its edges; the sky, the sun, the clouds, the coast and the far
  sea are the background card. The colour sits a few pixels off its ink (`View::off`), as the posters and
  UPA-school cartoons laid it: our reading, not documented for *El Maná*.
- **Limited animation.** The animals are redrawn twelve times a second and each drawing held for two frames
  (`DRAWINGS`, `cast_now`), their tails in two-drawing cycles; the card slides under them on every frame of 24
  (a pan, which costs no drawings). A cel holds its place against the camera of its drawing, so the animals
  don't shiver against the pan.
- **A few jars of paint.** `palette.rs`: about thirty colours in all, flat.
- **The rostrum and the print.** `camera.wgsl`: the stack a hair out of register each exposure, the lamps'
  pool, the gouache's uneven body, each exposure a touch lighter or darker, a 1960 colour print's dyes
  (shadows lifted and warm, colours a little mixed), grain new each frame, dust white and black. The stock is
  not documented; Eastmancolor-like print colour is assumed.
- **The end of a round.** The camera pulls back over the run, as a cartoon's last shot pulls back, and a touch
  cuts straight back to the start.

## The sound

A small son band on a 35 mm optical track (`sound.rs`; the track is `toy_kit::voice::optical::Track`, its highs
cut at 6.5 kHz with a faint hiss). Wikipedia, "Son cubano" (https://en.wikipedia.org/wiki/Son_cubano): "The basic
son ensemble of early 20th-century Havana consisted of guitar, tres, claves, bongos" (with marímbula or botija
and maracas); "A marímbula, the "bass" instrument used by changüí ensembles"; "Around 1910 the son most likely
adopted the clave rhythm from the Havana-based rumba"; "The tres plays the typical Cuban ostinato figure known as
guajeo"; the güiro is named with the guaracheros. What the soundtrack of *El Maná* was is not known here: the son
band is our choice for a Havana cartoon of 1960.

Attested: the instruments and the clave. Drawn here: every instrument is synthesised (struck partials and noise
through a band for the claves, bongos, conga, bell, tres, marímbula and timbal; a sine with breath for the
flute; a scraper's ridges for the güiro), the son clave three-two at 104 beats a minute, a guajeo-like tres
figure on I–IV–V–IV, the bass on the and of two and on four. The game's own mapping is invented: the güiro's
ridges are the tail's beats (50 to 72 a second), the flute's note the fish's height in the pentatonic, the band
coming in a player at a time as the flights chain (bongos at one, the tres at two, the marímbula at three, the
bell at four), a tres note for each float, a flute's run for the best, a falling marímbula for the dolphinfish's
take and a rising flute for the frigatebird's. The chase's end leaves the claves playing quietly.

## The tools

- `toys/flyingfish/examples/rounds.rs`: the chase without pictures, the pilot playing rounds (their length, end,
  relaunches), or one round played by given holds with its events timed.
- `tools/toys/flyingfish/look.sh`: a plan played and chosen shots laid side by side at half size.
- `FLYINGFISH_EVENTS=1` on the check prints the toy's events with their times, to time a plan's touches.
