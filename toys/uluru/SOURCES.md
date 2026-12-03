# Uluṟu: sources

Uluṟu (a working title) is rain on the rock, seen from a distance as from the sunset viewing area: a storm
crosses the plain, falls pour off the rock's face, the red rock darkens and shines, claypans at its foot
fill and burrowing frogs wake and call. Every page below was fetched on December 3, 2026 and is quoted from
that fetch. Nothing is bundled: the toy loads no files; the rock, the storm, the plate and the sound are
all made by code.

## The place, and what is not drawn

- Uluṟu-Kata Tjuṯa National Park, *Sensitive photography sites* brochure (August 2021,
  https://api.parksaustralia.gov.au/sites/default/files/2022-11/document/uktnp-document-UKTNP-sensitivephotographysitesbrochure.pdf):
  "When Tjukurpa forbids someone to see a site or an object, it is also wrong for this person to see an
  image or video of this site." "Anangu request that you enjoy the scenery and do not take photographs or
  film sensitive sites." Its map marks the sites round the rock's foot, including the Kuniya area by
  Muṯitjulu Waterhole, as "NO FILMING, PHOTOGRAPHY OR PAINTING".
- The park's photography page (https://uluru.gov.au/things-do/activities/photography/): taking photos of
  sensitive sites "is prohibited"; for the north-east face, Aṉangu ask photographers to "only take wide
  shots from a distance".
- So the toy draws the whole rock from far off, as from the public sunset viewing area to its west, with
  no feature of the face drawn from any picture: the outline (`rock::PROFILE`) is traced from elevation
  data, below, as seen from the toy's `PLACE`; the bigger gullies sit at the notches and re-entrants that
  trace shows, and the runnels between them, the ribs, caves and creases are placed by us. Muṯitjulu Waterhole, which the brief named, is **not** drawn: it sits
  inside the no-filming, no-painting area. Nor is any gorge drawn from a picture: the falls stand only at the rough places the 10 m
  elevation data shows, with nothing of a gorge's detail. The water at the foot is generic claypans on the open plain
  (the trilling frog's own breeding place, below). No Aboriginal art style is used anywhere.
- Terrain Tiles (Mapzen and AWS Open Data, https://registry.opendata.aws/terrain-tiles/), zoom 14 around
  the rock, built from SRTM and other public elevation data: `tools/toys/uluru/profile.py` casts a ray for
  each bearing across the rock from `PLACE` and keeps the skyline's height, normalised (a steep western
  end, a long low dome highest near its middle, a long fall to a steep eastern end). At about 10 m a pixel
  the face's gullies barely show, so their places are rough. The toy draws the rock relatively taller
  than it is (about one to five, not the real one to ten), and its broken foot is ours.
- `PLACE` (the sunset viewing area, about 131.013° E, 25.337° S) is our own reading of the park map,
  rounded; it only places the toy's light.

## The phenomenon: rain on the rock

- Parks Australia, *Rain on the rock* (https://uluru.gov.au/discover/highlights/rain-on-rock/):
  "Waterfalls appear all over Uluṟu during heavy rain"; "skinny streams of water are visible all over the
  rock"; "Rainwater on the rock's surface causes it to change colour." "From dark burgundy to shining
  silver and even black, every side of Uluṟu takes a different shade". "During heavy rain, water filters
  down through the sand and wakes burrowing frogs from hibernation." "These frogs bury themselves deep
  beneath the hot and dry surface for years". "Listen closely for the loud mating calls of trilling frogs",
  "the 'baa-baa' of sheep frogs" and "shoemaker frogs, who make a noise like hundreds of people hammering
  nails into wood." "Within days, waterholes and pools around the park are swarming with tiny shield
  shrimp."
- Parks Australia, *Water-holding frogs* (https://uluru.gov.au/discover/nature/animals/water-holding-frogs):
  the park is "home to four species of frog that have adapted to desert life." "When the rain is heavy
  enough to soak down to where they have burrowed, the frogs know that the waterholes and creeks are full.
  That's when they emerge to breed, often in huge numbers."
- Parks Australia, *Kuniya walk* (https://uluru.gov.au/do/walks/kuniya-walk): "flowing waterfalls during
  and shortly after heavy rain."
- Fox Weather (https://www.foxweather.com/extreme-weather/rare-waterfalls-uluru-ayers-australia): "the rain
  must fall fast enough to pool on top of the giant rock and then stream off in torrents"; the area "sees
  under a foot of rain a year on average".
- Explorersweb (https://explorersweb.com/uluru-waterfall/): "The waterfalls only last a few minutes."
- Trilling frog, Wikipedia (https://en.wikipedia.org/wiki/Trilling_frog): males give a "short trilling
  sound while floating in water after heavy rains", calling "while floating in or sitting at the edge of
  rainwater filled claypans"; the desert form lives "throughout the central Australian deserts".
- Shoemaker frog, Wikipedia (https://en.wikipedia.org/wiki/Shoemaker_frog): *Neobatrachus sutor*, "named
  after the noise they make which sounds like a hammer in use."

**A fact in the brief corrected:** the brief had the falls stop "within hours". The sources say they run
during heavy rain and shortly after, a few minutes (Explorersweb, the Kuniya walk page). The toy stops a
fall a few seconds after the rain over its catchment stops.

How the toy follows them (`rock.rs`), and what is ours:

- Bare rock sheds rain: each of 10 gullies has a catchment on the top; rain on it is held as a film and,
  once the film is full, drains into the gully's fall (`FILM`, `DRAIN`). Three are gorges (the deepest notches in the traced outline) whose catchments
  reach far along the top, so a few big falls carry most of the water and thin runnels, some springing
  from ledges partway down and blowing apart into spray, run between them over stretches of dry rock.
  That matches "pool on top ... and then stream off"; the numbers and the gullies' sizes are ours,
  their places rough (above).
- Wet rock darkens from red to burgundy and black, and shines silver while the rain is on it (`wet`,
  `sheen`), drying back with a half-life of 9 s (our compression of what takes far longer).
- The claypans fill from the falls and the rain and seep away; the sand under them soaks, and when it is
  soaked enough the frogs at that pan come out and call, digging back in when it dries (`AWAKE`,
  `ASLEEP`). The three frogs heard and drawn are the three the park names (trilling, shoemaker, sheep); the
  rates, numbers and thresholds are ours.
- Time is compressed throughout: a storm passes in tens of seconds; the frogs wake in seconds, not days.
- The storms come in from the left (west) on a light wind and the next comes after a calm; the direction
  is our choice.
- The switches: *Rock sheds rain* off makes the rock drink the rain (no falls); *Wet rock darkens* off
  keeps it red; *Frogs wake in wet sand* off sends them back underground.

## The look: Bruce Petty, *Leisure* (Film Australia, Sydney, 1976)

- *Leisure*, Wikipedia (https://en.wikipedia.org/wiki/Leisure_(film)): "a 1976 Australian animated short
  film directed by Bruce Petty", Academy Award for Best Animated Short Film; produced by Suzanne Baker,
  music by Michael Carlos, Film Australia, 14 minutes.
- ACMI, *Leisure* (https://www.acmi.net.au/works/75294): "A fast-paced, humorous film, animated by Bruce
  Petty." Produced by Film Australia.
- Petty interviewed in *Artist Profile* (https://artistprofile.com.au/bruce-petty/): "Early on I made an
  experimental film with cells and paint, a tedious process." "So I devised this apparatus, a Bolex camera
  which was a single frame hanging over a glass plate," "lit from underneath because if you light it from
  the top it's too hot and your pens dry up."
- Lucien Leon, *On the use of the digital moving image in retooling the Australian political cartooning
  tradition* (PhD thesis, ANU, 2013,
  https://openresearch-repository.anu.edu.au/server/api/core/bitstreams/7263d444-817c-4ccc-948f-ac8d6f82f61c/content),
  from his interview with Petty: "he instead focused a relatively small amount of light (500 watts)
  through the transparencies on which he painted and into the camera lens via a pair of strategically
  placed magnifying lenses. Petty also manufactured a mechanical solution that facilitated the placement
  and bringing into the drawing area of the transparencies." "Until 2000, Petty created his animations with
  a 16mm Bolex camera, using a stop-frame technique and drawn in the same free-flowing hand as his
  cartoons", the line work "pared back in his animations". "When complex and intricate detail is introduced
  ... it tends to emerge over time, or in film terms, a number of frames." His line: "the victory dance of a
  fly escaped from an inkpot"; he calls his drawings "just a device, just a calligraphy".
- National Portrait Gallery, *I walk the line* (https://www.portrait.gov.au/magazines/30/i-walk-the-line):
  "apparently simple line kinks into loops and whorls with the endearing complexity of knitting gone
  wrong"; "A single dramatic squiggle of the pen was often enough".

How the toy follows the process:

- The plate (`plate.wgsl`): what is composed is not a picture but a transmittance, how much of the lamp each
  point of the painted transparency lets through. The washes are transparent colour laid with a brush's
  unevenness, a little off the pen line as a quick brush lays it. Where paint is wiped back (the falls, the
  wet rock's silver, the claypans' water) the bare acetate shows the lamp itself.
- The pen (`plate.rs`, `Ink`): one free line, redrawn for every drawing, so it boils as a hand's does; the
  clouds' outlines run in small loops; the pen now and then lifts. Drawn straight ahead at 12 drawings a
  second, shot on twos at 24 frames.
- The transparency is laid on the plate a hair differently each drawing (his feeder for the
  transparencies), so the whole ink layer jumps by under a point.
- The Bolex over the glass (`camera.wgsl`): the plate lit from underneath by a warm lamp focused through
  lenses, a hot middle falling off to the corners; single-frame exposure flicker; the 16 mm gate's weave;
  dust and a hair on the glass; 16 mm grain in soft clumps; a 16 mm print's softness. The washes settle
  into fine granules as pigment does.
- Invented: the palette (we have not seen *Leisure*'s frames: no legitimate stream was found; the Internet
  Archive item is access-restricted), the exact line weights, the loops' sizes, the lamp's falloff. Petty
  also mixed cut-outs and photographs into his films; this toy uses only pen and wash.

## The sound

- Tully (band), Wikipedia (https://en.wikipedia.org/wiki/Tully_(band)): "After Carlos purchased a Moog
  synthesiser, Tully became the first Australian band to use one during live performances." Michael Carlos
  later moved "into session work and arranging" and "In the late 1970s Carlos helped develop the Fairlight
  CMI".
- Michael Carlos scored *Leisure* (Wikipedia, *Leisure*, above).
- What is attested: Carlos composed *Leisure*'s music, and he played Sydney's early Moog. What is drawn:
  that this toy's sound is a Moog modular patch at all (we have not heard *Leisure*'s score), and every
  patch in it (`sound.rs`, on `toy_kit::voice::analog`): rain as white noise through the four-pole ladder,
  drops as a sample-and-hold pinging the ladder near its ring, the falls as pink noise through the ladder
  with its lowest notes taken out, thunder with each stroke of lightning as a crack of noise and a rumble
  swept down, and the three frogs: the trilling frog a pulse wave chopped at
  about 24 Hz, the shoemaker frog a ringing ladder struck in bursts like hammering, the sheep frog a saw
  with a wobble through a ladder that opens and closes on a "baa". All of it through a 16 mm optical
  track's narrow band (`voice::optical::Track`, highs off above about 6.5 kHz) and hiss; the frogs' pitches
  and rates are ours, not measured calls.
