# Chasqui: sources

Chasqui (a working title) is the relay of runners on the Inca road between Cusco and Quito: a message, a
quipu and a few spoken words, carried hut to hut, a runner a stage. Everything is made by code: no data
files, no recordings, no pictures of the originals are bundled. Every page quoted here was fetched on
December 29, 2026, and those the app links to again on December 30.

## The real thing

**Garcilaso de la Vega, *Comentarios reales de los Incas*, Primera parte (1609), the chapter
"Postas y correos, y los despachos que llevaban"** (text from Biblioteca Antológica,
https://www.biblioteca-antologica.org/es/wp-content/uploads/2021/07/GARCILASO-EL-INCA-Comentarios-reales-I-Parte.pdf):

- "tenían a cada cuarto de legua cuatro o seis indios mozos y ligeros, los cuales estaban en dos chozas"
  (the two huts at each post, drawn so).
- "ponían siempre las chozas en alto, y también las ponían de manera que se viesen las unas a las otras"
  (each stage starts and ends on a rise, the next hut in sight).
- "Estaban a cuarto de legua, porque decían que aquello era lo que un indio podía correr con ligereza y
  aliento sin cansarse" (the rule of breath: hold to run, and running hard spends it).
- "Llamáronlos chasqui, que quiere decir trocar, o dar y tomar".
- "El recaudo o mensaje que los chasquis llevaban era de palabra... Las palabras eran pocas, muy
  concertadas y corrientes, porque no se trocasen, y por ser muchas no se olvidasen."
- "El que venía con el mensaje daba voces llegando a la vista de la choza, para que se apercibiese el que
  había de ir... y en llegando donde le podían entender daba su recaudo, repitiéndolo dos, y tres, y cuatro
  veces, hasta que lo entendía el que lo había de llevar; y si no entendía, aguardaba a que llegase y diese
  muy en forma su recaudo" (the call; the words given running side by side; given standing at the door
  when the next runner wasn't ready, whole but late).
- Quipus: "ñudos, dados en diferentes hilos de diversos colores"; smoke by day and fires by night for an
  uprising (not in the toy).

**Felipe Guaman Poma de Ayala, *El primer nueva corónica y buen gobierno* (1615), pp. 352–353, drawing 138,
"Couriers of greater and lesser rank: hatun chaski, chief courier; churu mullu chaski, the courier who
carries a trumpet shell"** (the Royal Danish Library's edition, https://poma.kb.dk/permalink/2006/poma/352/en/text/
and https://poma.kb.dk/permalink/2006/poma/353/en/text/):

- "Y tenía una pluma quitasol de blanco en la cauesa y traýa porque le biese de lejos el otro chasque"
  (the feathers on every runner's head).
- "Y trayýa su tronpeta, putoto a, para llamar para questubiera aparexado" (the conch, blown to call the
  next runner ready: the tap).
- "El dicho churo chasque estaua puesto de media legua".

**Wikipedia, "Chasqui"** (https://en.wikipedia.org/wiki/Chasqui): relay stations "placed at about 2.5
kilometres (1.6 mi) from each other" (after Agurto Calvo, 1987); "no evidence that the chasquis could read
the quipus"; relay huts on high ground in sight of each other.

**Wikipedia, "Inca road system"** (https://en.wikipedia.org/wiki/Inca_road_system): the northern road
"goes through and organizes the most important administrative centers of the Tawantinsuyu outside Cusco",
Vilcashuamán, Xauxa (Jauja), Huánuco Pampa, Cajamarca and, in Ecuador, Tomebamba among them (the pages'
places); "A bridge across the Apurímac River, west of Cusco, spanned a distance of 45 metres" (the
bridge page); a World Heritage Site since 2014, through six countries (Colombia, Ecuador, Peru, Bolivia,
Chile and Argentina); "the Inca Trail to Machu Picchu, which is well known by trekkers".

Where the brief's facts were off: the chasquis ran between their own relay huts (chaskiwasi), two to a post,
not between tambos, which were a day's walk apart (Inca road system, above). Stages differ by chronicler:
a quarter league (Garcilaso, about 1.4 km), half a league (Guaman Poma, about 2.8 km), about 2.5 km
(Agurto Calvo). Garcilaso has the runner shout; Guaman Poma gives him the conch.

**What is drawn, not measured.** The game: breath as one number spent by running hard and on climbs and got
back by jogging; the call heard from within a set distance of the next hut; the words changed by giving
them short of breath (one, two or three of five); a cord of the quipu standing for each word, a changed
word drawn as a tangled cord (the chasquis carried quipus and spoken words both; the cords as words are
ours); a round as one day, six pages from Cusco to Quito and back; the road's lengths, heights and speeds
shortened for the screen; the rope bridge's swing and the stumble on it. The pages' captions are in the
capitals of the Nueva corónica's headings with V for U, the places spelled as the chroniclers commonly did
(not checked letter by letter against Guaman Poma's pages); the leaf numbers are ours.

## The look

**Mario Acha, *El mito de Inkarri* (Lima, 1977).** Ars Electronica, *Hybrid Creations, Explorations and
Exchange in Peruvian Audiovisual Media* (co-curated for the Museo de Arte de Lima and Alta Tecnología Andina,
https://ars.electronica.art/newdigitaldeal/?p=6134): "Black and white animated short film based on the 16th
century drawings by the chronicler Felipe Guamán Poma de Ayala"; "Text selection by poet José Watanabe,
script and plate design (photographic collages)"; "stop-motion with acetates by Mario Acho [sic], music by
Manongo Mujica". A film listing (https://movies.oktaycolakoglu.com/movie/1686390, fetched by the first builder on
December 29; it would not answer on December 30, so nothing in the app's words rests on it): "The Myth of
Inkarri is a short film shot on 35mm high-contrast black and white film", reusing Guaman Poma's drawings
unaltered in traditional stop motion. The high-contrast stock below is drawn from that listing. The Ministerio de Cultura's exhibition of Peruvian animation (Creaciones
imaginarias, realidades animadas, 2026, https://dafo.cultura.pe/sites/default/files/pageint/file/2026-Memoria-ExpoAnimacion-CreacionesImaginarias.pdf)
lists it among the shorts made under Decreto Ley 19327 (Sullana Producciones, 1977).

Built the long way (`ink.rs`, `figure.rs`, `scenery.rs`, `page.rs`, `film.wgsl`): every page is drawn
first as a Nueva corónica page is (a ruled frame, its heading in capitals above, the pen's line swelling and
thinning, paper white, the leaf's other side showing faintly through), the runners drawn after Guaman Poma's
chasqui (drawing 138: the feathers, the knee-length belted tunic, the bundle on the back, sandals, the
conch). Then, as in the film, the drawing is cut: each limb of a runner is its own piece outlined in pen,
pinned at its joint and turned a little between frames (eight poses a stride), each layer of the
landscape its own cutting slid under the camera at its own distance, its paper covering what is behind it.
Then the plate is shot onto high-contrast stock (`film.wgsl`): the grey of the paper goes white, the pen's
grey black, the edge between falls where the grain decides; the frame weaves in the gate, each frame's
exposure is its own, dust and the odd scratch land on the print. Ours: the runners' tunic patterns telling
friends apart (checks, black with a white yoke, a band of squares, stripes, after the Inca tunics; the road's
own runners plain), the stone walls and the keeper of quipus at the arrival, the hatching that brings night.
No frame of the film was seen; its look here is from the descriptions above and Guaman Poma's own pages.

**Cut paper under the camera** (`ink.rs` `Cut`, `figure.rs`). "Photographic collages" moved in
"stop-motion with acetates" means pieces of printed paper cut out and laid on glass under a stand's lamps,
set down again by hand for every frame. Three things such a plate shows were drawn from that process, not
from a frame of the film (none was seen): each cutting keeps a ragged margin of paper outside its drawn
line, as scissors leave it; each casts a shadow onto what is under it, lifted on its acetate, which the
high-contrast stock breaks into grain; and each figure is set down a little off where it was meant, every
drawing, its limbs each nudged by the hand that moved them. The landscape's layers cast their shadow on the
layer behind; the names are lettered on slips of paper laid over the scene, so no hatching runs through
them.

**The breath, seen** (`figure.rs`, `closeup.rs`). As a runner tires, his chest heaves faster and deeper,
his shoulders rise and fall, his feathers droop back, his mouth opens and his breath curls before him; out
of breath, he is bent over, a hand on his knee, walking. A word lost (out of breath on the road, or given
short of breath) is shown in close-up: a roundel of paper laid on the page with the runner's fist and the
quipu drawn large, the cord pushed into its tangle a few drawings at a time, with a sound of fibre pulled
tight. The roundel is laid where it hides no name, runner or hut (high on the right when that is clear,
else the nearest clear ground). All of it is ours: Garcilaso's rule ("con ligereza y aliento sin cansarse") made visible.

**Each page its own place.** The northern road's places, as the encyclopedia gives them (Wikipedia, fetched
December 30, 2026):

- Cusco: terraces stepped down the slope (andenes), the snow peaks far off.
- The Apurímac: the gorge and its rope bridge ("A bridge across the Apurímac River, west of Cusco, spanned a
  distance of 45 metres", "Inca road system", above).
- Xauxa (https://en.wikipedia.org/wiki/Mantaro_Valley): "The broad Mantaro valley is unusual in the Andes as
  it possesses a large amount of arable land", "At the northern end of the valley is the city of Jauja", the
  Mantaro River through it: the road nearly level over fields to a river.
- Huánuco Pampa (https://en.wikipedia.org/wiki/Hu%C3%A1nuco_Pampa): "located at an elevation of 3,625
  metres (11,893 ft) on a plateau overlooking the Vizcarra River"; "The storage area at Huánuco Pampa
  includes 497 qullqas (storehouses)": a flat plateau, rows of round storehouses on the slope, snow coming
  down (the snow is ours, for the height), the wind loudest.
- Cajamarca (https://en.wikipedia.org/wiki/Cajamarca): "on an inter-Andean valley", "hot springs at the
  nearby town of Baños del Inca (Baths of the Inca)": pools below the road, steaming.
- Tomebamba (https://en.wikipedia.org/wiki/Tomebamba): "near the Tomebamba River", stones carried on "Inca
  roads traversing the high and rugged Andes": the river under the road, and a great snow mountain over the
  range on the way to Quito. Its shape is after Chimborazo (https://en.wikipedia.org/wiki/Chimborazo):
  "low slopes at the bottom that gradually get steeper the higher up the mountain", "The top of Chimborazo
  is covered by glaciers"; that it stands on this page is ours (the page does not name the road).
  A few llamas graze on the slope below the road there and lift their heads as the runner passes: ours, a
  sight for the page's long stretch.

The sun rises low over Cusco and climbs over the round's day, high at noon, low again toward sunset.

**Who is who, and the huts in sight** (`marks.rs`). Guaman Poma lettered his figures' names inside the
drawing: drawing 138 carries "HATVN CHASQVI [postillón principal], CHVRV MVLLO CHASQVI [postillón que trae
caracol], CVRACA" over its three figures (the Royal Danish Library's transcription, page 352 above). So each
runner who is someone's has his name over his head in the page's capitals, YOU or FRIEND (the same runner
named so on both phones), and a line under the frame says what is happening to you, as a line of his text
sits under a drawing. Garcilaso's huts were set "de manera que se viesen las unas a las otras", so while the
next hut is beyond the frame it is drawn small on its rise ahead with whoever waits at its door, and comes
down to the road as the giver nears. The words of the names and the line are ours.

**Playing together** (`net.rs`). The keeper's phone runs every runner by the fingers it hears and decides
everything that happens; the others step the same relay as a guess between its words and take its world
when it comes. The relay moves in even steps of a sixtieth of a second on every phone, so two phones at
different frame rates run it alike. A friend's tunic, their conch's pitch and their drum are theirs on both
phones; their call is drawn larger than yours.

## The sound

The film's music was Manongo Mujica's: Alta Tecnología Andina (https://ata.org.pe/persona/manongo-mujica):
"Manongo Mujica, compositor y percusionista, artista visual", with "importantes colaboraciones con proyectos
audiovisuales con artistas como Rafael Hastings y Mario Acha". The score itself was not heard.

The pututu: the Chavín de Huántar Archaeological Acoustics Project (Stanford CCRMA,
https://ccrma.stanford.edu/groups/chavin/pututus.html): marine shell horns (*Titanostrombus galeatus*), cut
and polished for blowing; their fundamental and first overtone measured; near-unison horns played together
beat. Miriam Kolar's summary (https://acoustics.org/?p=560): "a sounding-tone range for these specific
instruments from about 272 Hz to 340 Hz", and "the strong acoustic "beats" that result when shell horns'
similar frequencies" interfere.

Drawn (`sound.rs`), not recorded: each runner's conch a fundamental with its overtones and its breath, its
pitch in that range by tunic (291, 297, 304, 312 Hz; the road's own 283 Hz), so two friends' conchs at the
arrival beat; footfalls struck on a small drum for you, a deeper one for a friend, a knock of wood for the
road's runners (a percussionist's reading of the run: ours); the breath of a tiring runner as noise through a
moving band; the words given as a phrase on a notched flute (quena), a note for each cord, a changed word a
note gone sour (ours); a word lost on the road heard as three rasps of fibre, a knock as the knot draws
tight and the flute's note sliding flat (ours); the wind, stronger on the high grassland; the bridge's ropes creaking as it swings.
