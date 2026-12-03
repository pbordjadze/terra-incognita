# Perito Moreno: sources

The Perito Moreno glacier's front where it meets the Península de Magallanes, Lago Argentino, Parque Nacional
Los Glaciares, Santa Cruz, Argentina (about 50.47 S, 73.03 W). Every page below was fetched on December 3, 2026;
quotations are verbatim (the Spanish ones as printed). What is drawn or invented rather than measured is said
under each heading.

## The real thing

**The outburst.** Guillermo A. Chinni and Charles R. Warren, "The 2004 outburst flood at Glaciar Perito Moreno,
Argentina", Journal of Glaciology 50 (171), 2004, 615–616 (https://doi.org/10.3189/172756504781829792, the
Cambridge University Press PDF):

- "It terminates at an active, grounded calving front some 5 km long and 55–80 m high"; "It flows across and
  bisects an inner fjord of Lago Argentino, the northern front calving into Canal de los Témpanos and the
  southern front into Brazo Rico. The eastern point of the terminus intermittently comes ashore onto Peninsula
  Magallanes."
- "These occur when the terminus advances onto Peninsula Magallanes to form an ice dam which cuts off the
  southern arms of Lago Argentino from the main body of the lake. Water levels then rise until the eventual
  failure of the dam precipitates catastrophic drainage."
- "Water levels in the impounded lake arms of Brazo Rico and Brazo Sur rise 10–26 m"
- "A combination of water pressure and melting eventually creates sub- and/or englacial conduits through the ice
  dam and these rapidly evolve into a subaerial tunnel as the dam fails. The outbursts then discharge some
  3.0–4.0 km3 of water in the space of several hours to days. During drainage, the tunnel is rapidly enlarged by
  melting and calving, followed by collapse of the tunnel roof."
- "Outburst floods raise the level of Lago Argentino, a lake some 100 km long, by several metres"
- 2004: "the level of the dammed lake rose at a rate of 0.3 m d–1 to reach 10.5 m above the pre-impoundment
  level"; "The tunnel rapidly grew in size as mechanical and thermal erosion at the waterline undermined the
  side-walls, initiating frequent blockfalls within and adjacent to the tunnel"; "Although the rate of water
  discharge then progressively decreased, ongoing thermomechanical erosion and calving continued to increase the
  size of the archway until the tunnel roof suddenly and spectacularly collapsed at 1910 h on 14 March, leaving
  walls of ice standing either side of a narrow channel"; "an estimated 10 000 tourists came to watch".
- "From 1988 to 2003 no closures occurred. Winter advances onto the peninsula did occur, but water continued to
  drain through subglacial conduits near the shoreline."
- "The first recorded outburst flood occurred in 1917."

**The park's account.** Administración de Parques Nacionales, "Mapa de pasarelas, Glaciar Perito Moreno"
(https://argentina.gob.ar/sites/default/files/2019/06/mapa_pasarelas_-_el_calafate_2024.pdf): "¿Cómo es la
ruptura? 1 Avance del glaciar hacia la costa. 2 El glaciar interrumpe el paso del agua, forma un dique y aumenta
el nivel del Brazo Rico. 3 El agua erosiona el glaciar y se incia la ruptura"; "Imposible de predecir"; the walkways'
balconies on the Península de Magallanes facing the front, El Calafate 80 km.

**Wikipedia** (https://en.wikipedia.org/wiki/Perito_Moreno_Glacier), for the list of years: "The ruptures
occurred in the years, 1917, 1935, 1940, 1942, 1947, 1952, 1953, 1956, 1960, 1963, 1966," and on to 2019; "the
water level on the Brazo Rico side of the lake can rise by as much as 30 meters above the level of the main body
of Argentino Lake" (the toy's ceiling; the paper's measured range is 10–26 m).

**In the toy** (`src/dam.rs`). The arm fills while the dam stands. The conduit under the ice is opened by the
melting of the water running through it (faster the bigger the conduit and the higher the head) and closed by the
ice's weight where the water's pressure does not hold it off: the competition the paper names ("water pressure
and melting"), written in the simplest form that has the instability (while the arm is low the ice wins; once it
stands about 20 m above the lake the melting runs away). Once open to the air the tunnel goes on growing from the water at its waterline
and its falling blocks as the flow drops, and the roof falls when it is thin. The front advances and shuts the
gap. **Invented:** the rates (a cycle of months to years and a drain of days run in about a minute), the exact
form of the melting and closing laws, the roof's breaking thickness, the size of the falling blocks, the view's
proportions (the front's height is the real 62 m against a drawn arm, the tunnel's mouth placed by the shore as
in the photographs of 2004). With the ice's squeeze off, water drains as it did from 1988 to 2003, through the
conduits, and the arm never rises far.

## The look

**Luis Bras** (Rosario, 1923–1995). Spanish Wikipedia, "Luis Bras" (https://es.wikipedia.org/wiki/Luis_Bras):
in 1964 he met McLaren's work and experimented with "el rayado directo sobre película de 16 mm"; *Bongo rock*
(1969) was made "rayada a mano sobre película velada con una púa de fonógrafo, a través de 9000 fotogramas"; he
took fogged film, washed it with bleach and coloured over it; *Bolero* (1992) "rayado a mano sobre película
velada de súper 8 mm, pintado cuadro por cuadro con tinta china". Arnoldo Gualino, "Luis Bras, pionero del cine
artesanal en Rosario" (http://arnoldogualino.blogspot.com/2012/12/luis-bras-pionero-del-cine-artesanal-en.html):
"Utilizó la decoloración de la película con cloro"; "pintadas cuadro por cuadro con tintas transparentes y
collages"; "dibujada manualmente a través de un rallado con púa de viejo tocadiscos, sobre película velada en 9000
fotogramas". Centro Cultural Cine Lumière, Rosario, "100 años de Luis Bras"
(https://lumiererosario.gob.ar/web/100-anos-de-luis-bras-cortometrajes-historieta/): "rayado directo cuadro por
cuadro sobre la emulsión"; *Toc, toc, toc* (1965), *Bongo rock* (1969), *Puntos* (1970, unfinished).

**As built** (`src/needle.rs`, `src/scene.rs`, `src/projector.wgsl`): every frame (24 a second) is made anew: a
black frame of fogged film; the needle scratches the lines through the emulsion (each stroke skids, digs in, skips,
and never lands where it did on the last frame); bleach washes the emulsion off where a region needs light (the ice
face, the water through the tunnel, the dusk), unevenly; transparent inks lie over the frame and colour only where
the black has been opened (the lenga forest's red shows only in its scratched trees). The projector lets a little
light through the black, takes each ink's colour out of its lamp, shows dust in the gate and the wear of a print.
**Invented:** the palette (Bras's ink colours for these films are not described in what was fetched), the bleach's
mottling, the composition; the frame is drawn at half the screen's resolution, as a 16 mm frame scratched by hand
is coarse.

## The sound

- **The sound**: a pencil knocking on a table, and sound drawn on the track. The same Wikipedia article: *Toc,
  toc, toc...* was made "rayando y pintando sobre película en sincronía con el único sonido del golpe de un lápiz
  sobre la mesa" (Gualino: "original sincronismo de figura y fondo con un compás producido por el básico golpe de
  un lápiz"); McLaren gave him "datos técnicos muy valiosos sobre cómo trabajar directamente la banda de sonido".
  **As built** (`src/sound.rs`): the ice creaks as a pencil's point and end knocking in turn, slowly while the dam
  holds and quicker as the tunnel's roof thins; the dammed arm is a hand-drawn cycle on the track, a semitone a
  metre of head, so you hear it rise and drain; the water's roar is the track's noise, fluttering at the 24
  frames a second of a track made frame by frame; blocks are scratches across the track and bursts of noise for
  their splash; the roof's fall all of them over a low drawn boom; while the dam is shut the arm's weight on it
  is a low groan on the track, swelling as it rises, with the ice cracking now and then. All through a 16 mm optical track's narrow
  band and hiss. **Invented:** every pitch and level; no recording of Bras's tracks was heard.
