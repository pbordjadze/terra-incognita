# Battir: sources

Battir (a working title) is the terraced valley below the village of Battir, south-west of Jerusalem,
Palestine: the springs fill a stone pool by night, its water goes down the channels to one family's
terraces a day, and eight families take the days in turn. Every page below was fetched on December 31,
2026 and is quoted (or, where marked, paraphrased) from that fetch. Nothing is bundled: the toy loads no
files; the valley, its slides, the lantern and the sound are all made by code.

## The real thing: the water of Battir

- ICOMOS's evaluation of the nomination, May 2014 (https://whc.unesco.org/document/152796): "Near the
  village of Battir is a network of irrigation channels fed from ten underground springs. The water is
  collected in a retaining pool known as the Roman pool, and then shared equally between the eight
  families of the villages, every eight days, by a traditional, equitable system using a stick to measure
  the depth of the pool. The distribution of the shares among the family members also rotates in order to
  avoid differences." Also: "stone terraces, some irrigated for the production of vegetables, other drier
  ones planted with vines and olive trees"; "Dry-stone terrace walls in Battir are the predominant
  characteristic of the whole landscape"; "the irrigated [terraces] ... are mainly around the village, and
  those that are dry ... further away"; "All the irrigated terraces are fully functioning, mainly worked
  by women"; "the famous Battiri aubergine attracts buyers from outside the area"; "the stone
  watchtowers, manatir"; "The terraces were traditionally shaded by Palestine oaks."
- The nomination's executive summary, State Party: Palestine (https://whc.unesco.org/document/167422):
  "The spring water is controlled by a unique system of distribution among the families of the village,
  using a very unique system of measurement to make sure that water benefits all the community"; "A
  railway link between Jerusalem and Jaffa, still in use today, winds its way along the lowest part of the
  valley."
- UNESCO's World Heritage List entry 1492, *Palestine: Land of Olives and Vines – Cultural Landscape of
  Southern Jerusalem, Battir* (https://whc.unesco.org/en/list/1492): the museum's link (fetched, HTTP 200).
- Wikipedia, *Battir* (https://en.wikipedia.org/wiki/Battir): "Battir's eight main clans take turns each
  day to water the village's crops", "Hence a local saying that in Battir 'a week lasts eight days, not
  seven'"; "Battir is renowned for its distinctive local eggplant variety, known as the Battiri
  eggplant"; "Battir is situated just above the modern route of the Jaffa–Jerusalem railway"; "Ein
  al-Balad, the village's spring, is encased in a spring house"; inscribed in 2014.

What the toy adds or simplifies (ours, not the sources'):
- Eight plots, one a family, on four irrigated terraces each side of one channel. The real valley has many
  more fields, and a family's shares are spread among its members; the order of the families' days
  (`valley::TURN`) is ours.
- When in the day the pool is let down, how fast it fills and empties, how the soil dries: the sources give
  no numbers. A day is 15 seconds; the pool fills over the night and is let down from soon after sunrise.
- Why a pool rather than the springs straight onto the fields: the sources don't say. The toy's model is
  the general one for night storage (a small flow creeps along its channel and soaks into the bed, a
  stored one goes down in a stream that loses little), so with the pool switched off the springs' trickle
  dies out before the lowest terraces. The rules page puts it as a question and that answer.
- The walls switched off: the plots can't hold the water and it runs down the slope taking soil. True of
  terraces in general; not something the sources describe at Battir.
- The 1930s train on the valley floor fits the slides' years (the line opened in 1892, after the
  nomination's "still in use today"); its engine and coaches are generic, drawn from no picture.
- The women at the sluice wear a long embroidered dress and white head veil, drawn from no particular
  picture; the irrigated terraces "mainly worked by women" are why it is a woman.
- Nothing about borders, walls or the line of 1949 is drawn: the toy keeps to the water and the terraces.

## The look: Khalil Raad's lantern slides

- Jerusalem Story, *Khalil Raad* (https://www.jerusalemstory.com/en/bio/khalil-raad): "Khalil Raad was born
  in Bhamdoun, Lebanon, in 1854"; he "opened his own studio opposite Krikorian's in 1895 on Jaffa Road,
  Jerusalem"; he worked "through mediums including glass plates, postcards, films, and photographs"; "His
  portrayal of life in Palestine depicted farmers in their villages"; his archive "is now preserved in the
  Institute for Palestine Studies in Beirut." The museum's link.
- Rona Sela, *Resilient Resistance: Colonial Biblical, Archaeological and Ethnographical Imaginaries in the
  Work of Chalil Raad (Khalīl Raʿd), 1891–1948*, in *Imaging and Imagining Palestine* (Brill, 2021; open
  access, https://pdfs.semanticscholar.org/fe45/629417b229613287094d71e0a9d6fa9e45d8.pdf): Raad's
  stationery from 1914 "bears the description 'Photographer of historical places in black, colour and
  sepia'"; in 1920 he advertised "A large Collection of Lantern photographs"; and the catalogues: "Chalil
  Raad and John Krikorian, 1930 Catalogue of Lantern Slides and Views made by C. Raad & J. Krikorian of
  Sites, Scenes, Ceremonies, Costumes, etc. of Palestine & Syria ... (Jerusalem: The Commercial Press,
  1930)" and "Chalil Raad, 1933 Catalogue of Lantern Slides and Views ... (Jerusalem: Beyt-Ul-Makdes
  Press, 1933)". The style's year, 1930, is the first catalogue's.
- Palestinian animation itself begins late: the first Palestinian animated film is *Fatenah* (Ahmad Habash,
  2009, 3D; Animation Obsessive, https://animationobsessive.substack.com/p/animating-gaza: "first-ever
  Palestinian animated commercial film"). So the toy takes the moving pictures Palestine had before film
  animation: the lantern, with Raad's views on its glass.
- Wikipedia, *Magic lantern* (https://en.wikipedia.org/wiki/Magic_lantern), paraphrased from the fetch:
  dissolving views align two projections of matching slides and dim one while bringing up the other, day
  to night a usual subject; a slipping slide moves a glass with figures over a fixed one, by hand or a
  small drawbar; a lever slide moves its part with a lever, for repeated movements; lamps went from
  limelight (1820s) to the electric arc (1860s) to the incandescent lamp.

How it is made here, the long way:
- The photograph (`slide.wgsl`): a tonal print of the view, not an outline drawing; its sky blank and pale
  as the blue-sensitive plates of the day printed it (that the toy's plates are so is our assumption from
  the period, not from a Raad source), the print toned sepia (warm black to clear glass), then thin washes
  of the colourist's dyes over its light parts, which multiply (a dye on glass only takes light away).
- Two plates of one view for a dissolving view: the night plate the same photograph printed down and washed
  blue, its lamps painted in yellow (`glass::Pen::lamp`). The day and night are two lanterns' light,
  crossfaded, the second a little off register (`projector.wgsl`).
- The print is treated as a photograph under the dyes (`slide.wgsl` `photograph`): the air of a view
  across a valley paling and flattening what is far, the print's tones a little uneven, a toe and shoulder to
  its curve; the lens and the contact print soften it by most of a point, the highlights bleeding a little
  light (`projector.wgsl`). The dyes are laid a hair off the print's lines and unevenly, by brush.
- What moves is on slipping glasses laid over both plates (`glass.rs`): the water is a banded glass drawn
  under the cut channels, so light marches down them; the women, goats and birds are lever slides of two
  poses; the train slides across as a strip. The photograph itself is printed again only six times a
  second (the pool's level, the soil), as it changes.
- The lantern: an incandescent lamp's warm light with a hot middle, a hair of mains flicker; grain and dust
  fixed in the glass (they don't dance as film's do); the opening cut in black paper by hand, arched; a
  cloth screen.
- Invented: the colourist's palette, the night plate's blue, the exact arch, everything in the view
  (the houses, terraces and trees are placed by code, from no photograph).

## The sound

- **The sound** is a 78 rpm shellac disc heard beside the lantern, as a gramophone might accompany a lantern
  evening of the 1930s (the pairing is ours: no source here says Raad's slides were shown with music).
- Wikipedia, *Mijwiz* (https://en.wikipedia.org/wiki/Mijwiz): "two, short, bamboo pipes with reed tips
  put together", each with "around five or six small holes for fingering"; "It requires a special playing
  technique known as 'circular breathing' ... a continuous tone, without pausing to take a breath"; from
  "the Levant": Palestine, Syria, Lebanon and Jordan. The museum's link.
- As built (`sound.rs`): at each sunrise a short phrase on two pipes a few cents apart (so they beat, our
  choice), one unbroken breath, in the bayati mode on D (its second a quarter tone flat; bayati is common
  in Levantine folk music, the phrases are ours), a different phrase for each family's day. The water:
  pink noise through bands as loud as the water running, its gurgle resonant blips in the stones; the
  springs' trickle always; the outlet's stone lifted and dropped, a sluice stone scraped; crickets at
  night; and each touch's answer (sparrows, swifts, chukar partridges whirring up and calling, olives
  dropping, a wooden door, a goat, the stick's notches, a flute's call from the watchtower, the train's
  chuffs and two-note whistle). All through the disc: a band of about 140 Hz to 5 kHz, hiss, crackle, and
  the swish of 78 turns a minute (1.3 Hz).

## Tested

- `cargo test -p battir`: every family drinks within eight days, none more than 1.6 times another; with no
  pool the lowest terraces dry out; with no turns the top plot drinks and the bottom one doesn't; a finger
  opens the pool at night and sends the water to a plot; garbage restored is refused.
