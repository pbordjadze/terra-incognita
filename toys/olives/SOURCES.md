# Olives: sources

The olive harvest in the groves round Jaén, Andalusia, Spain (37.77 N, 3.79 W). Every page below was fetched on
December 28, 2026; quotations are verbatim. What is drawn or invented rather than measured is said under each
heading.

## The real thing

**The vareo.** Olivaterm, the University of Jaén's olive terminology dictionary, "vareo"
(https://olivaterm.ujaen.es/en/word/386/vareo): "olive harvesting method that consists in beating the tree
branches with a pole making the fruit fall on a harvest net." Its note adds that the method is costly and
damages the tree, so it is now kept for hard-to-reach groves and small ones. The Andalusian tourist board's
blog, "The olive harvest, from the verdeo to the botifuera"
(https://en.andalucia.org/blog/post/the-olive-harvest-from-the-verdeo-to-the-botifuera/): "the branches are
shaken using poles or mechanical vibrators to make the olives fall with minimal damage to the tree", and the
"botifuera", "a traditional celebration marking the end of the olive harvest."

**The nets.** El Salto, "Yendo a la aceituna" (https://www.elsaltodiario.com/agricultura/yendo-aceituna-produciendo-genero),
photographed in Jaén in November and December 2022: "la tradición impone que las mujeres recojan las aceitunas
del suelo y que los hombres se encarguen de varear"; "La vara de madera para hombres, la canasta y la criba para
mujeres"; "tirar de los mantones cuesta arriba cuando pesan 100 kg". The toy's net is one of those mantones,
lifted at one end so the olives roll to the other, into a crate.

**The ripe let go first.** The force it takes to pull an olive off falls as it ripens. UC Agriculture and Natural
Resources, "Innovative progress in mechanical harvest of California black ripe olives"
(https://www.ucanr.edu/blog/topics-subtropics/article/innovative-progress-mechanical-harvest-california-black-ripe-olives):
the Manzanillo olives picked for black ripe processing are still physiologically immature, so they need a higher
pull force (about 0.5 kg) to come off than mature fruit (our paraphrase: the page's passage is long). M. I.
Ghonimy et al., "Development of Olive Harvesting Machine by Shaking", Turkish Journal of Agricultural Engineering
Research 3(1), 2022 (https://dergipark.org.tr/en/download/article-file/2268769): "Fruit detachment force (FDF)
and fruit fresh weight were used to predict harvesting efficiency, although during harvesting process, fruit is
subjected to bending and twisting movement besides pulling forces"; the fruit-stem system's natural frequency
"of full mature stage was 33.9 Hz, half-ripe olive was 31.9 Hz, and 28.0 Hz for full-ripe olive"; their own
table gives full-ripe detachment forces of 5.8 to 6.7 N on fruit of 3 to 5 g.

`tree.rs` keeps that rule and nothing finer: each olive is green, turning (purple) or black, and the shaking a
round's hand must give before it lets go is 0.55 g for black, 1.25 g for turning and 2.25 g for green, each
olive within -15% to +20% of its kind, and it goes once shaken past its hold for 0.1 to 0.7 s. The numbers are
chosen so a gentle hand (1 g) brings only the black down and a hard one (2.5 g and more) most of the green: a
hand on a phone is not a trunk shaker, and no source gives these in g. The pole's knock counts for more near
where it strikes. Invented: that the sunny top of the crown has the riper olives (they ripen in the sun, but the
share here is drawn), a crop of 240 drawn olives worth 30 kg in all (a fair crop for an old tree is our choice,
not a measurement), and the leaves a hard shake strips. The net's drag is a rolling ball's on cloth (it starts
rolling on a slope of about 5.6°, a rolling ball taking five sevenths of the slope's pull).

**Jaén.** Universidad de Jaén and the press round it give the province about 550,000 hectares and 66 million olive
trees, the largest olive-growing area there is; Picual is its main variety (a search's summary of several pages,
not quoted here; the rules say only "the groves round Jaén"). The harvest's months: the brief said November to January. El Salto's photographs of it in Jaén are dated
November and December 2022, and the tourist board's blog puts the verdeo, the green olives for the table, "between
September and November"; a Universidad de Jaén study of the Cazorla district (found by search; its file was too
large to fetch, so not quoted) puts the oil harvest there from December 8 into February or early March. The place label says "late autumn into winter".

## The look

**Garbancito de la Mancha** (Arturo Moreno and José María Blay, Balet y Blay, Barcelona, 1945). Alejandro Montiel,
"¿Los cipreses creen en Dios? Acerca de Garbancito de la Mancha (Arturo Moreno, 1945)", Con A de animación
(Universitat Politècnica de València, https://riunet.upv.es/bitstream/10251/14877/1/1053-2283-1-SM.pdf):
"el primer largometraje animado en color europeo, Garbancito de la Mancha, un risueño film de 85 minutos
inopinadamente producido en Barcelona"; its makers "se emplean laboriosamente en el raspado de la emulsión de
placas de rayos X ... para reciclar el valioso celuloide que se utilizó para el casting de los cerca de 80
dibujantes de ambos sexos" (so the scraped X-ray celluloid was for the artists' trials; the film's own sheets
came from Switzerland); "toneladas
de celuloide adquirido en Suiza –aproximadamente 400.000 planchas–"; "la estampa de veinte señoritas, al mando
de las cuales se situaba Ana María Melero, coloreando 350.000 imágenes durante 427 días de un trabajo iniciado
en 1943"; and the rolls shot in Barcelona were developed "en un Londres asediado por la aviación alemana donde se
situaban los Laboratorios Dufay". Wikipedia, "Garbancito de la Mancha"
(https://en.wikipedia.org/wiki/Garbancito_de_la_Mancha): "the first cel-animated feature film produced in
Europe" and "8 of the 10 original dufay reels" found again in 2019 and 2020.

**Dufaycolor.** Timeline of Historical Film Colors (https://filmcolors.org/timeline-entry/1257/): "a greasy ink
resist was printed in diagonal lines at an angle of 23°"; "the pattern was very, very fine with 19 to 25 lines
per millimeter"; "a pattern was formed that consisted of blue and green rectangles in combination with thinner
red lines"; "the Dufaycolor dyes had flat overlapping spectral transmission curves" "which led to the
desaturation of the colors. Thus the hues appear muted."; "up to 80% of light was absorbed by the filters"; the
pattern "was still visible on the screen due to the high degree of magnification in projection." Wikipedia,
"Dufaycolor" (https://en.wikipedia.org/wiki/Dufaycolor): "the bit of emulsion behind each colour element
recorded only the amount of light of that primary colour", and "the réseau serves to filter the white projection
light".

How it is done here, the long way (`cels.rs`, `cart.rs`, `camera.wgsl`): every moving thing is a cel, an ink
line traced round the figure on the front with a pen, flat gouache on the back, a new set for every one of the
film's 24 frames a second. Each shape is painted the way a cel's back is filled: flat gouache laid in
close strokes of the brush across the outline, stopping at its edge (`Cel::fill`), never stamped from circles;
then the pen goes round the outline on the front (`Cel::trace`), its weight swelling where the edge faces away
from the light (the lower right) and thinning where it faces it, wavering a little along the line and from
sheet to sheet, as a tracer's hand does. The crown (`crown.rs`) is nine big masses of leaves, each outlined
as a whole and feathered at its rim into the narrow points of olive leaves, painted in three flat tones (its
shade below, its body, its light on the upper left) with sprays of leaves drawn in its shade with the pen; a
shaken crown shows the silver of its leaves' undersides (olive leaves are grey-white beneath) as flecks that
grow with the shaking. The trunk is twisted, tapered limbs, each filled and inked down both sides, its lit
side a flat stripe, the bole's fissures drawn with the pen; the mule in the cart's shafts (`mule.rs`) is made
the same way, part by part, its far legs a shade darker. The olives, the crates and the wheels are round, so
they are inked round as discs. A
shadow on the earth (under the lifted net, under the cart) is a cel of its own in the earth's shade. Under
them a painted background (sky, the Sierra Mágina, hills of olive groves dabbed in rows with a round brush, the
ploughed earth and the cart track) in the camera's shader, as gouache on paper. The camera shoots it through a
réseau ruled at 23° (a thinner red line, then a row of green and blue squares, about 3 px a line on a phone),
each point exposing only its own filter's share on a black-and-white reversal stock with grain new each frame;
the projector shines back through the same filter. Seen from a seat, part of each point's colour comes from
its neighbours through the other filters (the shader keeps a sixth of the mosaic, the rest merged), so up
close the picture is a mosaic and from arm's length a soft, muted colour. Invented: the cels' faint
scratches, the filters' exact colours (flat, overlapping), the gate's weave and the lamp's flicker. The
figures' design (round, inked, glossy, after the Disney features the film followed) is drawn, not copied
from any frame.

## The sound

**The sound.** Montiel (above) on the score: "musicado por un extraordinario maestro de nuestro género chico,
Jacinto Guerrero (1895-1951), creador de piezas tan célebres y populares como Los Gavilanes (1923)"; "La
discutible pertinencia de envolver abundantemente los avatares del facundo Garbancito con melodías folclóricas
tomadas del acervo español"; and Joaquín Bisbe's lighter songs, "el fox trot de los gusanitos". Here (`sound.rs`)
a nylon-strung guitar (a plucked string, Karplus and Strong's way) plays on the chords of the descending
Andalusian cadence, A minor, G, F, E, round once in about seven seconds, picked softly by the guitarist under everything (bass, then the chord's
notes) so the grove is never silent; every olive that lands on the net plucks
a string, the black ones low and the green high, one at a time a little apart, so a shower of olives is a run; a
player's crate set down on the cart is a strum down six strings on E, each kilo chalked on it a dry scratch,
and the sprig laid on the fullest crate a rasgueado on E, the cadence come home. The crown rustles as hard as it is
shaken (filtered noise), the cloth takes each olive with a soft thump and bare earth with a duller one, the
pole clacks on the branches (two wooden resonances), the tipped net's olives rumble down it and clatter into the
crate. When the next tree is reached a bandurria (the Spanish rondalla's tremolo lead) calls the next
player with a rising E, G sharp, A; the sprig landing on the fullest crate brings a roll of castanets. All of it
passes through a film's optical track (its highs gone above about 5 kHz, its hiss) and then a picture house
of 1945: the projector's slow wow (a delay line swayed under a third of a percent), a speck of dust on the
track now and then, and a horn speaker's narrow voice (no deep bass, a forward middle). Invented: those
amounts are chosen by ear, not measured from a print or a period theatre.
Invented: no recording of the film's score is used or followed; the cadence is the region's commonplace, not a
tune of Guerrero's.

## The players

Pass the phone: each round is one tree and one player. When the net is empty the crate at its end is
carried down to the mule cart on the cart track and set on its bed, painted red, blue, green or yellow, up to
four kept while the toy is open (and in its saved state; a fifth pushes the oldest off the back). The olives
show heaped over its rim as high as it is full (one drawn for four of the tree's), and its kilos are chalked
on its boards a stroke each, in fives, as tallies are kept; the fullest crate on the cart gets an olive sprig
laid on its heap: it drops in on the first crate, and flies over from the crate it lay on when a fuller one
comes (invented: the sprig, and chalking a crate's kilos, are ours, not a custom of Jaén's groves). When the
crew walks on to the next tree the mule walks the cart on with them, and the new tree stirs: the next
player's turn; a shake or a touch while the crate is chalked or the crew walks makes the next tree theirs as
soon as it comes. Left alone for 12 seconds, an unseen picker beats the tree gently with his pole and tips
the net, and his crate goes off along the row with no colour: the toy plays itself. A player who takes the
tree from him takes the net with what is on it, never his crate; a pole beaten faster than a man swings it
knocks less, so one tap brings down a handful and only a shake and a tip pick a tree clean
(`tests/scores.rs`).
