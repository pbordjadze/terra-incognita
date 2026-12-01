# Ararat: sources

Ararat (a working title) is Masis (Greater Ararat) and Sis (Little Ararat) seen from the Cascade in
Yerevan, across the Ararat plain, with a west wind crossing them. The air bounces in standing waves behind
the mountain, and lenticular clouds and Ararat's cap stand still in those waves while the wind blows
through them. Every page below was fetched on November 30, 2026 and is quoted from that fetch. Nothing is
bundled: the toy loads no files, and the mountain, the air, the cels and the sound are all made by code.

## The place

- Mount Ararat, Wikipedia (https://en.wikipedia.org/wiki/Mount_Ararat). Greater Ararat is "with an
  elevation of 5,137 m (16,854 ft)", Little Ararat's "elevation is 3,896 m (12,782 ft)", the two "volcanic
  cones, which lie 13 kilometers (8.1 mi) apart", with the Serdarbulak lava plateau, about 2,600 m, between
  them. Ararat is "located some 65 km (40 mi) south of the city" (Yerevan). The page's photograph from
  Yerevan puts Little Ararat on the left and Greater Ararat on the right: that is the toy's layout, and why
  a west wind crosses the picture from right to left.
- The heights of the two summits, their 13 km spacing and the saddle are from that page (`air::PEAKS`,
  `air::ground`). The slopes' shapes are drawn, not surveyed. The Ararat plain under Yerevan is put at
  850 m (`air::ZB`); that figure is our own round number.
- Ararat's cap cloud is a known sight: Daily Sabah, November 23, 2023
  (https://www.dailysabah.com/turkiye/lenticular-cloud-this-time-adorns-mount-agri-in-eastern-turkiye/news):
  "A lenticular cloud, in the shape of a hat, has formed on the snowy summit of Mount Ağrı, Türkiye's
  highest peak". The article explains the cloud the way the toy models it: when the air is moist enough,
  rising and sinking air changes pressure and temperature, so water vapour condenses and then evaporates
  again.

## The phenomenon: lee waves and lenticular clouds

- Stull, *Practical Meteorology*, §17.7 Mountain Waves (LibreTexts,
  https://geo.libretexts.org/Bookshelves/Meteorology_and_Climate_Science/Practical_Meteorology_(Stull)/17%3A_Regional_Winds/17.7%3A_Mountain_Waves).
  Statically stable air flowing over a ridge "is set into oscillation at the Brunt-Väisälä frequency,
  NBV", with natural wavelength λ = 2π·M/N_BV (Eq. 17.30). "Longer wavelengths occur in stronger winds, or
  weaker static stabilities." "If sufficient moisture is present, clouds can form, called lenticular
  clouds"; "The first cloud, which forms over the mountain crest, is usually called a cap cloud"; standing
  lenticular clouds are "stationary while the wind blows through them!" The worked example uses
  M = 30 m/s, N_BV = 0.0129 s⁻¹ and gets λ = 14.62 km.
  - The toy's wavelength is exactly λ = 2πU/N with N = 0.011 s⁻¹ (`air::N_BV`, a typical stable
    troposphere; our choice), so the finger's wind of 7–38 m/s gives waves 4–22 km long. The test
    `wavelength_is_two_pi_u_over_n` holds it.
- UBC ATSC 113, Lenticular clouds
  (https://www.eoas.ubc.ca/courses/atsc113/flying/met_concepts/01-met_concepts/01b-special-clouds/lenticular.html):
  "These clouds form in the crests of mountain waves (lee waves) if the air is relatively humid." "In the
  upward-moving portion of the wave, the air cools to the point where clouds form." "But when the air
  descends back down the lee side of the wave, the air warms and the clouds evaporate." "these clouds are
  weird because they remain stationary relative to the mountain while the wind blows through the cloud."
  "For the first wave, which is over the mountain, the lenticular cloud is often called a cap cloud". And
  "you can see a stack of lenticular clouds that look like stacked dinner plates".
- Lee wave, Wikipedia (https://en.wikipedia.org/wiki/Lee_wave): "Multiple lenticular clouds can be
  stacked on top of each other" when relatively dry and moist layers alternate aloft; "Wave clouds do not
  move downwind as clouds usually do." Strong waves need "A gradual increase in windspeed with altitude",
  "Wind direction within 30° of perpendicular to the mountain ridgeline" and "Strong low-altitude winds in
  a stable atmosphere".

How the toy follows these (`air.rs`):

- Each streamline of the oncoming air, by its height upwind, is lifted over each peak as over a witch of
  Agnesi (the hill shape used in classic mountain-wave theory), widening and fading with height. Where the
  stable-air rule is on, each peak also trails a train of waves at λ = 2πU/N. The train decays slowly
  downwind, and its vertical shape is half a sine up to about 13.5 km, as a trapped lee wave's is. The
  amplitudes (17% then 11.5% of a peak's height above the plain, growing with the wind and saturating) are
  invented to look like the photographs, not solved for. Masis' and Sis' trains add linearly, so they
  reinforce or cancel by how many wavelengths fit in the 13 km between them.
- A parcel condenses when it is lifted further than its dew-point depression allows. The toy keeps that as
  a "lift needed" of 0.14 km in the moistest air and 1.7 km in the driest, plus more below 3.5 km, where
  the plain's warm dry air crosses the slopes clear. Each streamline's cloud water is followed downwind:
  it forms over 0.25 km of travel and evaporates over 0.9 km, so a cloud is always being made at its
  upwind edge and unmade at its downwind one. The rates are invented; the edges are what the sources
  describe.
- The day's air has moist layers at about 4.3, 6.3, 7.9, 9.5 and 11 km (invented), so the crests stack
  into plates, and the lowest wraps Masis' summit as its cap. With the layers switched off the air is
  evenly moist, and the plates run together into towers.
- The waves' lift is drawn at half the picture's height exaggeration (`air::DRAW_LIFT`). The picture is
  4.3 times taller than wide, as Ararat looks to the eye from Yerevan. At that stretch the plates would
  bend into chevrons no one has seen, so only the drawing is halved; whether a parcel condenses still
  uses the whole lift.
- The wind's streaks travel 160 times faster than the real wind (`cel::LAPSE`), as a time-lapse. The real
  wind would take an hour to cross the picture.
- Invented, not from any source: the wind's slow gusting of a few percent, how breathed moisture spreads
  (±0.4 km) and dries back (about 30 s), and the plates' colours.

## The look: Robert Sahakyants' cels (Armenfilm, Yerevan)

- Robert Sahakyants, Wikipedia (https://en.wikipedia.org/wiki/Robert_Sahakyants): an "Armenian animator
  in the former Soviet Union and Armenia" (1950–2009). He worked at Armenfilm from 1970 as an animator and
  from 1972 as a director. Films include *Wow, a Talking Fish!* (1983) and *In the Blue Sea, in the White
  Foam...* (1984). Russian Wikipedia
  (https://ru.wikipedia.org/wiki/Саакянц,_Роберт_Аршавирович) adds that he "Является автором сценариев и
  художником-постановщиком практически всех своих фильмов" (wrote the scripts and was the art director of
  almost all his films).
- Animatsiya (https://www.animatsiya.net/director.php?directorid=4) lists his technique film by film:
  *Wow, a Talking Fish!* (1983) and *Deep Blue Sea, Light White Foam* (1984) are "drawn (cel)". So are
  *Kikos* (1979), *Three Lakes of Deepest, Darkest Blue* (1981) and the rest of that decade.
- Animation Obsessive, "In Flux with Robert Sahakyants"
  (https://animationobsessive.substack.com/p/in-flux-with-robert-sahakyants), quoting him in 2005: "In the
  '70s and '80s, when computers were not available to me, I employed a huge number of transformations,"
  "which in many ways anticipated the technique discovered later thanks to computer animation." Yuri
  Norstein on *The Fox Book* (1975): "so much action per square centimeter that sometimes the brain just
  couldn't handle it."
- Animation Obsessive, "The Strangest Strange Cartoon"
  (https://animationobsessive.substack.com/p/the-strangest-strange-cartoon): "He made *Wow, a Talking
  Fish!* at the state-owned studio Armenfilm, located in the city of Yerevan"; "Even as he developed his
  wild humor and transformation technique, and animated more and more of his films by himself"; "From the
  start, he worked alongside his wife Lyulya".
- Onliner, 2018 (https://tech.onliner.by/2018/06/29/multfilmy-roberta-saakyanca): he "подвергал своих
  героев всевозможным трансформациям" (put his characters through every kind of transformation) and "не
  постеснялся задействовать все буйство доступных красок" (did not hold back from the whole riot of
  colours available).
- Animation Obsessive, "Animating by Candlelight"
  (https://animationobsessive.substack.com/p/animating-by-candlelight), on the cels themselves, from a
  2001 interview: "I had to start over the film *The Axe* four times because the cels on which we made it
  back then…" "we didn't have time to finish [the film], and in the winter [the cels] simply froze, the
  paint crumbled." So his paint sat on the cels, as gouache does. The same piece credits a photo: "Robert
  Sahakyants in the studio with Lyulya Sahakyants (his wife) and the team circa the early-to-mid-1980s."
- Traditional animation, Wikipedia (https://en.wikipedia.org/wiki/Traditional_animation), on how a cel is
  made: "The outline of the drawing is inked or photocopied onto the cel"; paint "is used on the reverse
  sides of the cels to add colors in the appropriate shades"; cel paints "were actually manufactured in
  shaded versions of each color to compensate for the extra layer of cel"; the cels are stacked with "the
  background at the bottom of the stack" and "photographed in stop motion by a special animation camera,
  also called rostrum camera"; and on twos, "One drawing is shown for every two frames of film".

How the toy follows that process:

- **The board** (`paint.wgsl`) is painted once, in flat gouache with a wash's unevenness: the sky in
  bands, the low western sun, Ararat with its snow cut into gullies and its eastern flanks in shade, the
  plain's striped fields, Yerevan's pink and apricot tuff blocks with poplars, and the Cascade's balustrade
  in front. It never moves, as a background under the camera doesn't.
- **The cloud cel** is redrawn for every drawing, twelve a second, shot on twos at 24 frames
  (`lib.rs`, `cel.rs`), and never in-betweened by a machine. The "animator's drawing" is the air
  itself, every streamline followed through the waves. The **inker** traces the plates' outlines and the
  streamlines inside them onto the cel's front in dark ink. Their line boils from drawing to drawing as a
  hand tracing makes it (`cel::boil`). The **painter** fills the cel's back in flat gouache, one colour a
  plate with a shadow colour on its underside, the paint stopping a hair short of or past the line
  (`paint.wgsl`). The whole cel lays its faint cast over the board.
- **Metamorphosis**, his signature, is done the way the sim makes it: a wind streak that reaches a
  plate turns into one of the plate's inner lines and comes out of the far side a streak again. A breath
  is a curl that unwinds into a streak. And as the wind changes, the plates flow from one shape into the
  next, drawing by drawing, because each drawing is a new one.
- **The camera** (`camera.wgsl`) shoots the stack on 35 mm: the film's weave in the gate, a little
  exposure flicker, grain, dust and a hair on the cel (the same for both frames of a drawing), and light
  falling off toward the corners.
- With Reduce Motion the drawings come three a second and the camera holds still.
- Invented: the palette. The sources speak of "the whole riot of colours" and flat colour, but no still of
  his was fetched (Wikimedia refused the requests), so the colours are our own reading of that. So is the
  exact ink colour, and the choice to show the streamlines as inner lines.

## The sound

- Duduk and its music, UNESCO (https://ich.unesco.org/en/RL/duduk-and-its-music-00092), inscribed 2008:
  "The duduk, the Armenian oboe, is a double-reed wind instrument characterized by a warm, soft, slightly
  nasal timbre." "One player creates the musical environment for the lead melody by playing a continual
  drone held by circular breathing." Duduk, Wikipedia (https://en.wikipedia.org/wiki/Duduk): "The second
  plays a steady drone called _dum_".
- Who scored Sahakyants: ivi's credits for *Wow, a Talking Fish!* (https://www.ivi.tv/watch/41510/person)
  name the composer Robert Amirkhanyan (Роберт Амирханян). A search of ivi's credits gives him for *In the
  Blue Sea, in the White Foam* (1984) too. Robert Amirkhanyan, Wikipedia
  (https://en.wikipedia.org/wiki/Robert_Amirkhanyan): "an Armenian composer and songwriter" who wrote
  "soundtracks of films, animation cartoons, operettas". Onliner calls one of the films "рок-балладой на
  основе армянских сказок" (a rock ballad on Armenian tales) and says "Художник любил «Битлз»" (the artist
  loved the Beatles).
- Polivoks, Wikipedia (https://en.wikipedia.org/wiki/Polivoks): a Soviet synthesizer "manufactured and
  marketed in the Soviet Union between 1982 and 1990", "duophonic", "2 with triangle, saw, square and two
  different pulse settings", "a filter that can be switched from low pass to bandpass". No source says
  Armenfilm used one.

What the toy plays (`sound.rs`), sim-driven:

- **The wind is the dam**: a reed's buzz held on A2, louder and brighter the harder the wind blows, with
  noise bowed through its harmonics as the wind's breath.
- **The forming clouds** swell a duophonic chord, two saws a fifth apart through a low-pass filter that
  opens as the plates condense, in the manner of the Polivoks of the period. **The evaporating edges** are
  a hiss, as loud as the cloud water leaving them.
- **A touch** speaks a duduk note at once, higher the higher in the sky. **A held finger breathes**, and
  the duduk plays while it does. A new plate joining a stack strikes one too.
- All of it goes through a 35 mm optical track's narrow band (rolled off above 6 kHz) and its hiss floor.
- Invented: the mode (A minor with a raised seventh), the dam's pitch, and the pairing of a duduk with a
  Polivoks. Amirkhanyan's actual scoring for these films, a pop and rock band as far as the sources say,
  was not heard. A listen to the films would settle it.

## A fact in the brief that the research corrected

- *The Lion and the Bull* (1983) is not Sahakyants' film. It is Fyodor Khitruk's, made at Soyuzmultfilm
  (Animatsiya, https://www.animatsiya.net/film.php?filmid=213, and ivi's credits).
