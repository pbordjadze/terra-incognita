# The Brocken Spectre: sources

What is measured, what is drawn, and where each came from. Quotes are only from pages fetched while
building the toy (November 30, 2026); translations from French and German are ours.

## The place

- **The Brocken**, the Harz's highest summit, Saxony-Anhalt, Germany (10.6157° E, 51.7991° N).
  German Wikipedia, *Brocken* (https://de.wikipedia.org/wiki/Brocken): the summit "liegt auf 1141,2 m ü.
  NHN"; "dass auf dem Brockengipfel an über 300 Tagen im Jahr Nebel auftritt" (on average about 306.6 fog
  days); it is "vorwiegend aus Granit" (the Brocken granite), with "rundlichen Verwitterungsgebilde"
  (the rounded woolsack blocks) formed in the Quaternary; it is the only summit of Germany's uplands
  "oberhalb der natürlichen Waldgrenze", with at most "sehr kleinwüchsige Fichten" (stunted spruce).
  The toy's granite blocks, stunted spruce and the sea of cloud below come from these lines.
- **The view east at sunset** (where a shadow falls when the sun sets in the west): the antitwilight
  arch (Belt of Venus) above the Earth's shadow on the horizon, and the Harz's lower tops standing out
  of the cloud. The hills' shapes, the valley and its few lit windows are **invented**, not surveyed.

## The phenomenon

- **The spectre.** English Wikipedia, *Brocken spectre* (https://en.wikipedia.org/wiki/Brocken_spectre):
  the enlargement is "an optical illusion"; "The ghost can appear to move (sometimes suddenly) because of
  the movement of the cloud layer"; Ulloa: "each one saw the phenomenon only around the shadow of his own
  head"; Coleridge's *Constancy to an Ideal Object* ends "An image with a glory round its head;".
  German Wikipedia, *Brockengespenst* (https://de.wikipedia.org/wiki/Brockengespenst): the shadow is cast
  "nicht durch eine feste Fläche … sondern durch jeden Wassertropfen des Dunstes einzeln", so the eye
  "überschätzt die Größe deutlich"; first "auf dem Brocken von Johann Esaias Silberschlag im Jahre 1780
  beobachtet und beschrieben"; the name "soll auch auf Goethe zurückgehen".
- **The geometry, as built** (`stage.rs`, `project.wgsl`): the shadow's head sits at the antisolar point,
  as far below the horizon as the sun is above it, so as the sun sinks the giant climbs toward the
  horizon and fades when the sun is gone. A shadow `h` m tall on cloud whose near edge is `d` m off spans
  atan(h/d); the cloud is laid in depths behind that edge, each depth's shadow smaller (d/(d+z)) and
  dimmer with the cloud's visibility, so the shadow is a tunnel converging on the head and its edges are
  the nearest cloud's. The distances (cloud 2.6–6.6 m below the crag, 7 m deep, 6 m visibility) are
  **chosen**, not measured, to make the giant read on a phone.
- **The glory** (`tools/toys/brocken/glory.py`, `src/glory_table.rs`): computed, not drawn. Mie theory for
  water droplets (the BHMIE recursions of Bohren & Huffman, 1983), 31 wavelengths 400–700 nm, the index
  of water by a two-term fit, the light within 12° of the antisolar point, divided by the cloud's plain
  backscatter at 9–12° and taken to colour through the CIE 1931 observer (Wyman, Sloan & Shirley's 2013
  fit). For 10 µm droplets its bright rings fall at 1.6°, 3.3°, 4.8° and 6.3° from the centre, each
  bluish inside and red outside, as English Wikipedia, *Glory (optical phenomenon)*
  (https://en.wikipedia.org/wiki/Glory_(optical_phenomenon)) has them: "red on the outside and bluish
  towards the centre", with the number of rings set by "the uniformity of droplet size". The rings scale
  as 1/radius; each bank's droplets are 7.5–13 µm (**chosen**, about a stratus cloud's typical size) and grow slowly as it ages, so its glory slowly shrinks.
  Mixed sizes smear the rings: the toy shows that by throwing the glory out of focus (a lens's blur is
  even across the rings, where a spread of sizes smears the outer rings more: a stand-in).
  The glory slide itself is painted from droplets spread 8% in size (no cloud is all one size), so its
  outer rings are fainter than its first.

## The style: Robertson's Fantasmagorie

Primary source: Étienne-Gaspard Robertson, *Mémoires récréatifs, scientifiques et anecdotiques du
physicien-aéronaute E. G. Robertson*, vol. I (Paris, 1831), the Internet Archive's scan
(https://archive.org/details/mmoiresrcratifss01robe, text `mmoiresrcratifss01robe_djvu.txt`), chapter XII
"Procédés de la fantasmagorie" and chapter XIII, pp. 325–360. Also French Wikipedia, *Fantasmagorie
(spectacle)* (https://fr.wikipedia.org/wiki/Fantasmagorie_(spectacle)), and English Wikipedia,
*Phantasmagoria* and *Étienne-Gaspard Robert*.

- **The hall and the screen**: a room "peinte ou tendue en noir"; the apparatus behind "un rideau blanc de
  percale fine bien tendu", hidden by a black curtain until the show, "enduit d'un vernis composé d'amidon
  blanc et de gomme arabique choisie, afin de le rendre légèrement diaphane". The toy: a black hall; the
  percale's weave a faint grain over the light (`project.wgsl`).
- **The slides** (p. 328, note): "Les grands clairs s'obtiennent par la diaphanéité du verre qui n'a pas
  reçu de couleur, et les parties ombrées se font à l'huile avec des couches transparentes. Les fonds de
  ces peintures sont tout-à-fait opaques; il n'y a d'apparent que l'image". The toy paints every slide so
  (`glass.rs`): clear glass, transparent oil glazes multiplied by their thickness, lamp black for the
  ground, brushwork as streaks in the glaze. The pigments (Prussian blue, indigo, gamboge, madder,
  copper-resinate green, sienna, bistre) are ones a painter of the 1790s had; their glaze colours are
  **our estimates**. The scene sits in an oval of black (the mat), as his figures floated in the dark, and
  the sky above the dusk band is the glass's opaque ground.
- **The fantascope** (pp. 325–330): a box "de deux pieds dans tous les sens", a "fort quinquet" (Argand lamp)
  with "un bon réflecteur parabolique en argent", a half-ball condenser, an objective "sur un diaphragme
  qu'on rend mobile au moyen d'une crémaillère"; two copper blades opening "comme les branches de ciseaux"
  to let through "plus ou moins de lumière selon que l'image l'exige"; "Pendant la marche de la table M qu'on
  appelle aussi chariot, c'est avec la plus minutieuse attention que le physicien doit faire concorder les
  progrès de l'objectif et les mouvemens des lames." The table runs on copper rollers along "deux coulisses
  en bois PP, bien parallèles, de quinze à dix-huit pieds de long": close to the screen the image is "la
  grandeur de l'original", rolled back "neuf ou dix pieds de hauteur". The toy (`stage.rs` `Chariot`): the
  giant's size is the carriage's place on its runners, with a top speed and braking; the lens is racked
  after it a beat late (a move blurs, then sharpens); the blades lag a fast move (the beam dims a little).
- **Projection on smoke** (p. 354): incense thrown on a brazier, "à l'instant apparaît sur cette vapeur
  légère et ondulante … l'ombre d'un ami". The toy's cloud is that smoke (`mist.rs`): the fantascope's
  light shows only where there is smoke, wavering with it; thin smoke scatters bluish, thick white
  (**our** physics, not Robertson's words).
- **The apparition** (p. 282): "Dans un lointain très reculé, un point lumineux semblait surgir : une
  figure, d'abord petite, se dessinait, puis s'approchait à pas lents, et à chaque pas semblait grandir".
  The toy opens on a bank of cloud climbing and the giant growing out of a small figure in a disc of light,
  and each new bank repeats it.
- **The lever slide**: the walker is a figure on glass with its arms and legs on glasses of their own
  turned on pivots (the common lantern's moving slide). How Robertson's own moving figures were built is
  not in the pages fetched; this is **our** choice.
- **What is invented**: the sun's colour as tinted glasses, the second (glory) lantern rolled by droplet
  size, the mat's oval, and the evening's end as the hall going dark while the slides are changed.

## The sound

From the same chapter, "Accessoires de la fantasmagorie" (pp. 356–360), and Robertson's account of the
show (pp. 213–214, 282):

- **Franklin's armonica**: "Les sons mélodieux de l'harmonica de Franklin contribuent puissamment aux effets
  de la fantasmagorie … par une mélodie si douce qu'elle irrite quelquefois très énergiquement le système
  nerveux"; once "les sons trop doux et trop pénétrans de l'harmonica" made a woman faint. English
  Wikipedia, *Glass harmonica* (https://en.wikipedia.org/wiki/Glass_harmonica): "37 bowls were mounted
  horizontally on an iron spindle", "touching the rims of the bowls with water-moistened fingers", "a
  flute-like tone that can hold long notes". The toy's bowls (`sound.rs`): a slow-speaking fundamental with
  its glass's faint higher modes (ratios 2.76 and 5.4, **ours**, typical of a wine glass), a twin a hair
  off for beating, and the wet finger's breath of noise; D minor (**ours**). The giant's size picks the
  low bowl, raised arms the high one, and a fingertip set on the glass ticks at once.
- **The tam-tam**: "Qu'on use avec réserve de cet instrument au bruit éclatant et terrible, et seulement
  dans les momens importans … frappé violemment au moment où cette tête aura acquis son plus grand
  grossissement." Struck once a bank, when the giant has stopped growing. Its partials are **ours**.
- **The rain**: a spiral of card circles "on y introduit une demi-livre de pois secs"; "la monotonie du son
  était favorable aux illusions"; the noise serves "à dissimuler le mouvement, la présence même des
  hommes et des choses". The toy turns the rain cylinder while the fantascope rolls, as cover.
- **The wind**: "un cylindre en bois … de trois pieds de diamètre", slats "à quatre pouces de distance",
  turning on taffeta, "un sifflement plus ou moins fort, selon le mouvement qu'on imprime à la manivelle".
  Cranked as a bank climbs or drains: a band of noise rising with the crank, chopped at the slats' rate.
- **Also ours**: the carriage's rollers rumbling on their runners, and footfalls on the granite.

## Licences

Robertson's *Mémoires* (1831) are in the public domain. The Wikipedia pages are CC BY-SA 4.0; only short
quotations are used here. Everything the toy shows and plays is made by its code.
