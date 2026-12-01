# Naneghat: sources

What is measured, what is drawn, and from where. No data file is bundled: the scarp, the water, the clouds
and the sound are made from code (src/). Quotes are from the pages listed at the foot, as fetched on
November 30, 2026.

## The place

- **Naneghat** is "a mountain pass in the Western Ghats range between the Konkan coast and the ancient
  town of Junnar in the Deccan plateau", at 750 m, 19°17′31″ N 73°40′33.5″ E (Wikipedia, *Naneghat*;
  the toy's `PLACE`). It was a trade route from the coast's ports inland; its cave holds Satavahana
  inscriptions of the 2nd–1st century BCE (the same page). None of that is drawn.
- **Nanacha Angtha**, the thumb of rock by the pass, is named in a photograph's caption on Outlook
  Traveller's page ("Nanacha Angtha at Naneghat in Maharashtra"). Its shape and place in the view are drawn, not measured: a pale
  thumb on the plateau beyond the edge.
- **The scarp**: the Ghats have "steeper western slopes facing the sea" (Wikipedia, *Western Ghats*).
  The face is drawn in steps, as the Deccan's basalt lies in flows stacked one on another; the steps'
  height (4.5 m), the moss and ferns under each, the wet streaks and the plateau's grass, puddles and karvi
  are drawn, not measured.

## The phenomenon

- **The reverse waterfall**: "The reverse flow of water occurs when a cataract descends towards the river
  body and strong monsoon winds push a large volume of its water upwards. The spray created is dense enough
  to match a mini waterfall in volume" (Amusing Planet); Naneghat is "the most popular sight for catching a
  reverse waterfall" in India (the same page). "The wind pushes the water backwards forcing it to rise in a
  misty spray" (Onmanorama). The pass funnels the "monsoon wind [that] arrives compressed and rising";
  "When that rising air column meets a thin stream of falling water, it breaks the stream into droplets and
  mist"; best "Mid-July to late August"; "wind tends to build through the day as the plateau heats"
  (StayVista). It happens in the monsoon (all four pages); none gives a wind speed.
- **The monsoon wind**: the Ghats "block the rain-bearing monsoon winds flowing eastward from the Arabian
  Sea"; "the rising air cools and brings about orographic precipitation along the western coast"
  (Wikipedia, *Western Ghats*). So here the wind comes from the valley side (the left), up the face.

## The rules as built (src/air.rs, src/water.rs)

- **The air** (drawn from physics, not measured at Naneghat): ideal flow round the cliff's edge, a right
  angle in profile, whose complex potential is U·z^(2/3) (the three-quarter turn of air round the edge mapped
  onto a half-plane): an updraft along the face, fastest at the lip, falling off as r^(−1/3). Over the top
  the flow is taken to leave the sharp edge upward rather than follow the plateau (it separates), so the
  turn's share fades within a few metres; to it are added the whole scarp's rise (the face is hundreds of
  metres tall, far more than the view, so the air is still rising over the top, bending level over about
  ten metres of plateau), a little wind straight across, the monsoon's flow carrying what rose away over
  the plateau higher up, and eddies (the curl of a drifting noise). The strengths are chosen: a gust of
  1 is 15 m/s; at the lip the air rises at about 20 m/s, ten metres down the face at about 15. These are
  inventions in the right range for a monsoon gale, not measurements.
- **Gusts**: a slow random swell (an Ornstein–Uhlenbeck process, 2.6 s memory, ±22%) and now and then a
  lull to about half strength for three seconds, every ten to twenty seconds. Drawn, not measured.
- **The water**: the stream goes over the lip as lumps 2–4 cm across, sixteen a second. Each lump feels
  gravity and the air's drag, quadratic in its speed through the air and scaled so that in still air it
  falls at its terminal speed: 9.65 − 10.3·e^(−0.6·D) m/s for a drop D mm across (Atlas, Srivastava &
  Sekhon 1973, as given by the arXiv paper and CloudMicrophysics.jl's documentation below; checked against
  Wikipedia's "a droplet with a diameter of 3 mm has a terminal velocity of approximately 8 m/s"); below
  0.6 mm a straight line to zero. A lump moving through the air tears apart once its Weber number
  ρ_air·v²·D/σ passes 12, "the usual onset of bag breakup" (the review and studies found by the search
  below: below 12 a drop is aerodynamically stable, 12 to 50 bag breakup), over a time of about
  D/v·√(ρ_water/ρ_air), into two of half the volume and sometimes a puff of mist. Raindrops are capped
  near 6 mm by breakup (Wikipedia, *Raindrop*), so none falls faster than about 9.4 m/s, and an updraft
  faster than that carries every drop up: the reverse waterfall. A lump left whole (the second switch off)
  falls as a lump faster as it grows (drawn: 9.4·√(D/6 mm) m/s), too heavy for the wind.
- **What lands on the plateau** is let go (it would run back into the stream); a parcel is followed for
  eleven seconds, then let go into the cloud (it fades first). Large numbers of small drops are followed
  as parcels standing for many.
- **Rain**: drops of 1 to 3 mm falling across the view, caught by the same air. Drawn.
- **Clouds**: ride the same air at a little under half its speed (a cloud is the air), up the face and over.

## The style: Yuri Norstein, *Hedgehog in the Fog* (Soyuzmultfilm, 1975)

What the sources say of how it was made:

- "He animated Yarbusova's cutouts atop several sheets of glass layered below the camera"; "The titular fog
  was made with thin tracing paper. When placed directly over the hedgehog, the paper is almost invisible.
  Move it several layers up, closer to the camera, and the hedgehog disappears" (Animation Obsessive, *A
  Guide to Yuri Norstein*).
- "The fog effects were created by putting a very thin piece of paper on top of the scene" and "slowly
  lifting it up toward the camera frame-by-frame until everything behind it became blurry and white"
  (Wikipedia, *Hedgehog in the Fog*). Camera operator Aleksandr Zhukovsky; production design Francheska
  Yarbusova; music Mikhail Meyerovich; 10 min 29 s (the same page).
- Norstein's stand: "several glass panes arranged a few inches above one another", "with a tripod-mounted
  camera perched on top, pointing down at the panes"; for *Hedgehog* "the fixed animation camera is replaced
  with a movie camera, modified to capture single frames", which "allowed tilting movements in addition to
  basic horizontal and vertical movements" (Haggart, *Animation Studies* 10, 2015, quoting Kitson 2005).
- The figures: "drawing the figure on celluloid and cutting out the limbs, but leaving some blank cel around
  the figure", and "This extra cel was then painted black to avoid reflecting light when recorded";
  "characters and even elements of the background tended to consist of more than one layer of textured cel"
  (Kitson 2005, pp. 42, quoted by Haggart).
- Dust: "Norshtein's aversion to cleaning the glass panes, instead allowing them to collect dust",
  "organically thickening the fog" (Kitson 2005, p. 47, quoted by Haggart).
- The fog's motion: "Dessinées sur différents calques placés devant et derrière le calque du cheval, les
  nappes de brouillard défilent horizontalement à des vitesses différentes" (drawn on different tracing
  sheets in front of and behind the horse's, the banks of fog slide horizontally at different speeds), and
  "ces calques défilent aussi dans des sens différents" (they slide in different directions too); the fog is
  "transparente, elle se floute à proximité et, opaque, elle devient nette dans les lointains" (Lécole
  Solnychkine, *Slovo* 48/49). The water in *Hedgehog* was filmed live and combined with the cut paper
  (the same article); here the water is not filmed but drawn as white gouache and torn tracing paper,
  which is our invention.
- Norstein on layers (of *Tale of Tales*): "The house in Tale of Tales, for example, is made of about ten
  layers … If you painted the same thing on a flat surface you wouldn't get the same optical effect"
  (Animation Obsessive, *Magic Paper*).

How it is built here (src/glass.rs, src/stand.rs, src/cuts.rs, src/weather.rs):

- Four sheets of glass. Each drawing (12 a second: shot on twos) is made from the bottom glass up: what is
  already there is seen through the tracing paper lying on the next glass, blurred as far as the paper is
  lifted from what it covers and whitened by the lamps' light the paper catches, layer on layer; then that
  glass's own cut-outs are laid on top. The projector shows the last drawing 24 frames a second, with the
  stock's grain fresh each frame, the gate's weave and a little flicker, and the lamps' fall-off toward the
  corners.
- Glass 0: the sky painted on paper and the far hills; glass 1: the nearer ridge and the thumb, with fog
  bands under it slid sideways each drawing, each band its own speed and direction (Lécole Solnychkine);
  glass 2, the one in focus: the scarp, seen from out over the valley, aslant, a broad wall of basalt cut
  from card going away to the right in perspective. Its flows are stacked: each flow's top a ledge, moss and
  ferns on cel hanging under it, joints down its body; threads of water run down it, little falls further
  along the lip are blown back up in the gusts, and it pales the lower it goes, into the valley's cloud.
  Under glass 2 lie the clouds, tracing paper riding up the face and lifted toward the camera as each comes
  over the top. Glass 3: the stream going over the lip in white gouache, drawn along where its water has
  just gone (so it bends back up in a gust and pours down in a lull); the water's lumps and drops, torn
  scraps near the lip, flecks higher up; and, while the gust can turn it, the fall at the lip as one white
  cut-out over the edge and a few metres down the face, curled out and back up and torn there into scraps
  (drawn by hand for the sheet of water the parcels leave, not computed: the pages describe the stream
  going over and being pushed back up, but none gives its shape); grass close to the lens, out of focus; the rain's streaks; and
  under them the spray, laid as torn tracing paper, more sheets where it is thicker and thickening only as
  it rises, and the valley's cloud in long torn sheets over the wall's foot. Glass 3's pieces cast soft
  shadows on what lies beneath, from the lamp above.
- The hand: what moves is placed a fraction of a point off each drawing; what is fixed to the glass stays.
  The camera creeps on its tripod and each glass slides by its own share (the parallax a multiplane is for).
- Dust on each glass, softer the further the glass is from the one in focus.
- Invented: the colours (a monsoon afternoon, not *Hedgehog*'s night), the light from above (no source
  says how Norstein lit *Hedgehog*), the number of glasses, the film stock's look, and drawing water as
  paper rather than film.

## The sound: the ANS synthesizer (Evgeny Murzin, Moscow, 1937–1957)

- "A photoelectronic musical instrument created by Russian engineer Evgeny Murzin from 1937 to 1957";
  sine waves printed on five glass discs, 144 tracks each, 720 pitches over ten octaves (1/72 of an octave
  apart); the score a glass plate "covered in non-drying opaque black mastic", scratched through so light
  passes; time runs across, pitch up the plate; "The speed at which the score scans has no relation to
  pitch"; Eduard Artemiev used it for Tarkovsky's *Solaris* (Wikipedia, *ANS synthesizer*).
- Here every voice is a sine on that grid (72 to the octave from 20 Hz), sounded as if scratched: the
  updraft a band of neighbouring lines whose centre rises and width grows with the gust, each flickering as
  an uneven scratch would; the spray aloft a thin high band; a gust turning or a drag a glissando stepping
  through the grid a whole tone at a time, five steps a second (the band itself moves a semitone at a
  time), so it is heard as a stair; rain and drops landing single picked dots; a tap's surge a vertical scratch (every third
  line of two octaves at once); the photocells' hiss and a 50 Hz hum underneath. Not recorded.
- Not attested: the ANS in Soviet animation of the period. *Hedgehog in the Fog*'s score is Mikhail
  Meyerovich's, for orchestra (Wikipedia). The ANS is the same city and decade (*Solaris*, 1972), chosen
  as the brief suggests.

## Museum card

`fn museum` in `src/lib.rs`. Every link fetched November 30, 2026, and resolving.

- **Look**: https://www.youtube.com/watch?v=HPTkvoQZYlg — "Ёжик в Тумане 💎 Золотая коллекция
  Союзмультфильм HD", on the channel "Союзмультфильм" (https://www.youtube.com/@Soyuzmultfilm). That it is
  the studio's own: the studio's site, https://souzmult.ru/ ("Союзмультфильм | Мультфильмы, новые серии,
  игры и новости"), links to that channel (checked through YouTube's oEmbed, which gives the video's title
  and its author's URL). Not the "Мультики студии Союзмультфильм" channel (@ClassicCartoonsMedia) listed
  before, which the studio's site does not link. The label's line on the fog is Animation Obsessive's
  (› The style).
- **Sound**: https://en.wikipedia.org/wiki/ANS_synthesizer — Wikipedia, *ANS synthesizer*: Evgeny Murzin,
  1937–1957; "This yields a resolution of 1/72 octave (16.67 cents)"; the one instrument is "now located in
  the Glinka State Central Museum of Musical Culture". Wikipedia, because nothing better answered: the
  Glinka museum's site (glinka.museum) and muzelectron.ru did not connect from here (the proxy's tunnel
  failed, 502), and no university page on the ANS was found.
- **Real**: https://en.wikipedia.org/wiki/Reverse_waterfall — Wikipedia, *Reverse waterfall*: "water is
  blown upward due to strong wind in waterfalls"; "Strong blowing of wind above about 75 km/h can cause
  such phenomena"; India: "A waterfall at Naneghat in Malshej Ghat Road near Mumbai". No museum,
  university or government page on the phenomenon was found; the others are news and travel pages.
- **Place**: https://en.wikipedia.org/wiki/Naneghat — Wikipedia, *Naneghat*: "about 120 kilometres
  (75 mi) north of Pune and about 165 kilometres (103 mi) east from Mumbai"; "an ancient stone laid hiking
  trail to the Nanaghat plateau"; its cave "management is listed under the Archaeological Survey of India".
  The season is StayVista's "Mid-July to late August" (› The phenomenon). Not reached: UNESCO's Western
  Ghats page (whc.unesco.org/en/list/1342, 403); Maharashtra Tourism (maharashtratourism.gov.in) has a
  Malshej Ghat page ("seasonal waterfalls, which come alive during the monsoon season (June to
  September)") but nothing on Naneghat.

## Pages

- Wikipedia, *Naneghat*: https://en.wikipedia.org/wiki/Naneghat
- Wikipedia, *Western Ghats*: https://en.wikipedia.org/wiki/Western_Ghats
- Amusing Planet, *Reverse Waterfalls: When Water Flies Up* (2022): https://www.amusingplanet.com/2022/04/reverse-waterfalls-when-water-flies-up.html
- Onmanorama, *Reverse waterfall, Maharashtra* (2022): https://www.onmanorama.com/travel/outside-kerala/2022/09/03/reverse-waterfall-maharashtra-westernghats-naneghat-malshej-ghat.html
- Outlook Traveller, *Monsoon musings: all about the reverse waterfall in Naneghat*: https://www.outlooktraveller.com/amp/story/explore-maharashtra/destinations/india/monsoon-musings-all-about-the-reverse-waterfall-in-naneghat-maharashtra
- StayVista, *Reverse waterfalls in India*: https://www.stayvista.com/blog/reverse-waterfalls-in-india-naneghat-sinhagad/
- Wikipedia, *Raindrop*: https://en.wikipedia.org/wiki/Raindrop
- Atlas et al. (1973)'s fit, as given in arXiv 1707.05225 (https://arxiv.org/pdf/1707.05225) and CloudMicrophysics.jl, *Terminal velocity* (https://clima.github.io/CloudMicrophysics.jl/dev/TerminalVelocity)
- Critical Weber number ≈ 12 for bag breakup: e.g. arXiv 2204.06036 (https://arxiv.org/pdf/2204.06036) and arXiv 1803.02989 (https://arxiv.org/pdf/1803.02989), as summarised by a web search
- Wikipedia, *Hedgehog in the Fog*: https://en.wikipedia.org/wiki/Hedgehog_in_the_Fog
- Animation Obsessive, *A Guide to Yuri Norstein*: https://animationobsessive.substack.com/p/a-guide-to-yuri-norstein-hedgehog
- Animation Obsessive, *Magic Paper*: https://animationobsessive.substack.com/p/magic-paper
- S. Haggart, *Nature and Technological Innovation in the Films of Iurii Norshtein*, Animation Studies 10 (2015): https://journal.animationstudies.org/article/id/72/ (quoting C. Kitson, *Yuri Norstein and Tale of Tales*, 2005)
- S. Lécole Solnychkine, « Voir le brouillard de l'intérieur », *Slovo* 48/49: https://slovo.episciences.org/5232/pdf
- Russian Film Hub, *Yuri Norstein* (the tracing paper "topped with a thin layer of dust"; Norstein's
  remark that he took the technique from Chinese puppet theatre, not checked against a primary source):
  https://russianfilmhub.com/yuri-norstein-greatest-animator-of-all-time/
- Wikipedia, *ANS synthesizer*: https://en.wikipedia.org/wiki/ANS_synthesizer
