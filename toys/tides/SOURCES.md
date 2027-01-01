# Tides: sources

Every page below was fetched on December 28, 2026; quotations are as fetched (French where the page is
French, with an English gloss). Nothing is bundled from any of them: no data file, picture or sound. The
bay, its channels, the Mount, the walkers and the sound are all made in code.

## The place and the tide

- **The bay of Mont-Saint-Michel**, French Wikipedia, https://fr.wikipedia.org/wiki/Baie_du_Mont-Saint-Michel
  - The range: "Le marnage très important dans la région (jusqu'à 15 mètres)"; "d'une amplitude moyenne de
    10 mètres, il atteint 12 mètres en vive-eau moyenne".
  - The speed of the flood: "le flux de la marée montante est de 3,6 km/h, soit 1 m/s (proche de la vitesse
    d'un homme qui marche)"; "Sur l'estran, ce flux diminue autour de 0,6 m/s, excepté dans les chenaux
    estuariens où il dépasse 2 m/s" (on the flats about 0.6 m/s, in the estuary channels over 2 m/s).
  - The rivers: "Trois cours d'eau se jettent dans la partie orientale de cette baie"; "le Couesnon,
    maintenant endigué à l'ouest du mont Saint-Michel, la Sée et la Sélune"; "La traversée de la Sée et de la
    Sélune n'oppose qu'une maigre difficulté".
  - Quicksand: "Les sables mouvants se rencontrent surtout en période de vive eau dans les zones estuariennes
    sédimentologiquement instables", "là où les courants viennent de combler brusquement un chenal
    abandonné", "Ils correspondent à des sablons déposés en masse, encore gorgés d'eau en profondeur" (mostly at
    spring tides, where the currents have just filled an abandoned channel: sand laid down at once, still
    soaked underneath). And the romantic legend: "Les auteurs romantiques ont joué un rôle important dans la
    légende de l'enlisement total".
  - The bore (fetched December 29, 2026): "la formation d'un mascaret (“barre”) dans ces rivières"; "Le
    phénomène du mascaret ne se produit que pour des marées de coefficient supérieur à 80".
  - The crossing: "Groupe de randonneurs effectuant la traversée de la baie du Mont-Saint-Michel à pied
    depuis Vains ou Genêts"; "depuis une vingtaine d'années la traversée des grèves avec un guide est devenue
    une approche du Mont".
- **Mont-Saint-Michel Bay**, English Wikipedia, https://en.wikipedia.org/wiki/Mont_Saint-Michel_Bay: Victor Hugo's
  tide "à la vitesse d'un cheval au galop", and that "its actual speed is closer to a walking human, the
  fastest observed being around 6.1 km/h".
- **Routard, La marée du siècle**, https://www.routard.com/fr/mag/dossier/a/la-maree-du-siecle-au-mont-saint-michel:
  the sea comes in "à 6 km/h"; "Le marnage atteint jusqu'à 14 m … en 6 h"; at spring tides "le
  Mont-Saint-Michel redevient une île"; "Il est extrêmement dangereux de s'aventurer seul dans la baie".
- **Tourisme Bretagne, Découverte de la baie (Genêts)**,
  https://www.tourismebretagne.com/preparer-mon-sejour/bouger-visiter/toutes-les-activites/decouverte-de-la-baie-du-mont-saint-michel-genets-fr-2315779/:
  "Les plus courageux parcourront 13 km"; "La Maison du guide des Genêts connaît le chemin"; the guides lead
  "jusqu'au pied du mont".
- **NOAA, the lunar day**, https://oceanservice.noaa.gov/education/tutorial_tides/tides05_lunarday.html: "a
  lunar day is 24 hours and 50 minutes"; "High tides occur 12 hours and 25 minutes apart".
- **NOAA, what causes tides**, https://oceanservice.noaa.gov/education/tutorial_tides/tides02_cause.html: "the
  sun's tide-generating force is about half that of the moon". The switch "The moon pulls the tide", off,
  leaves the sun's tide alone (4.2 m here: the springs are the moon's 10 m and the sun's 4.2 added, the neaps
  the one less the other).
- **NOAA, spring and neap tides**, https://oceanservice.noaa.gov/facts/springtide.html: spring tides at the
  full and new moons, "Neap tides occur during the first and third quarter moon", the sun and moon at right
  angles "seven days after a spring tide".

- **Mont-Saint-Michel**, English Wikipedia, https://en.wikipedia.org/wiki/Mont-Saint-Michel: "its highest point
  is 92 m (302 ft) above sea level"; the abbey builders "daringly placing the transept crossing at the top of the
  mount"; "a long curtain wall-terrace overlooking the woods"; "A statue of Archangel Michael atop the spire".
- **Abbaye du Mont-Saint-Michel**, French Wikipedia, https://fr.wikipedia.org/wiki/Abbaye_du_Mont-Saint-Michel:
  the Merveille's "six salles réparties sur trois étages (40 m de hauteur)"; the tower and spire "s'élevant à plus
  de 170 mètres au-dessus de la mer"; "dont la croisée du transept est établie sur le sommet du rocher". The
  Mount's silhouette (`sands.wgsl`) follows these proportions: the granite to a little over half the height, the
  buildings as a few blocks stacked over it (the Merveille the tallest), the church's roof across the summit,
  its tower and spire with the archangel; where each block stands is drawn, not surveyed.

### What is real, what is drawn

- Real: the flood at walking pace, slower on the sand and faster in the channels (the edge creeps on at
  1.1 √depth m/s, which gives the page's 0.6 m/s in 0.3 m of water and about 2 m/s in 3 m); the channels
  filling first; quicksand where a channel has just been abandoned and filled, more of it at the big tides;
  the range from neaps to springs (about 6 to 14 m here, 10 at the mean); the moon's age from the mean
  synodic month (29.53 days) counted from the new moon of 6 January 2000, so the toy opens on today's moon;
  each round moving the moon on by one tide (12 h 25 min); the Mount an island only at the big tides; the
  crossing from Genêts with a guide.
- Drawn: the ground's heights (the flats, the salt meadows, the slope toward the open bay), the channels'
  shapes and how far they move from one tide to the next (the real ones wander; these follow sine curves);
  the depth of river water at low tide; the positions are approximate (the Mount about 5.8 km from Genêts,
  as the crow flies); the time is 240 times the real one (a six-hour flood in about 93 seconds); a walker
  sinks only to the knees and is pulled out by a guide standing beside them; a walker in water past the
  waist turns back to Genêts rather than drowning; the springs fall exactly at new and full moon (the real
  bay's lag of a day or two is left out). The walking pace (3 km/h with the party) is ours.

## The look: Florence Miailhe

- **CNC, Découvrez « Au premier dimanche d'août »**,
  https://www.cnc.fr/cinema/actualites/decouvrez-au-premier-dimanche-daout--le-bal-des-sons-et-des-couleurs_1343258:
  "Au premier dimanche d'août est peint au pastel gras"; "Florence Miailhe a dessiné ses personnages sur
  une planche de verre éclairée par en dessous" (on a sheet of glass lit from below); "Pour les faire bouger à
  24 images par seconde, elle a effacé à chaque fois une partie du dessin" (to move them, she wiped part of
  the drawing each time); "son animation à base de peinture, de pastel ou de sable".
- **CNC, Florence Miailhe, l'art et les matières**,
  https://www.cnc.fr/cinema/actualites/florence-miailhe-lart-et-les-matieres_1349326: "Certains films ont été
  faits avec du pastel sec, d'autres avec du sable"; "l'animation directe sous la caméra"; she "modèle
  artisanalement ses figures sur une plaque de verre placée devant l'objectif de la caméra".
- **CNC, « La Traversée », une aventure de seize ans**,
  https://www.cnc.fr/cinema/actualites/la-traversee--une-aventure-de-seize-ans_1550843: the sets on a rostrum
  stand, lit from behind; "Trois plaques de verre sont disposées entre ces décors et la caméra"; "je peins
  moi-même les personnages à l'huile sur la dernière plaque"; "C'est cette création qui est filmée image par
  image".
- **Dossier pédagogique, La Traversée (Séances spéciales)**,
  https://seances-speciales.fr/wp-content/uploads/2023/09/DM_La_Traversee_web.pdf: her first short,
  "Hammam (1991), créé au pastel sec animé"; the oil paint "permet de poursuivre une peinture d'un jour à
  l'autre, en effaçant, en estompant la peinture, en ajoutant de nouvelles traces … procédant par
  recouvrement. Chaque image d'un plan recèle l'histoire de tous les mouvements du personnage que l'on ne voit
  plus, puisqu'ils ont été recouverts" (each image of a shot holds the history of all the movements no longer
  seen, because they were covered); the glass "disposées sous une caméra fixée au-dessus, en plongée
  verticale, un dispositif appelé « banc-titre »"; "Une photo est prise après chaque transformation".
- **delpire&co, Florence Miailhe**, https://www.delpireandco.com/en/author/florence-miailhe/: "She creates her
  films using paint, pastel or sand, directly under the camera, in a process of overlapping."

### As built

One plate (a texture never cleared) under a camera. Twelve times a second a few sweeps of the hand (nine
long, bent, ragged strokes, `sands.wgsl` `hand_at`) wipe the last drawing where they pass and lay the bay again
in their own marks: the pastel dragged along the stroke, or along the forms where they are plain (the shore, a
channel, a patch of quicksand), each sweep with a stick a little warmer or cooler than the last, the rag's
ridges leaving lines of the old drawing through it. Outside the sweeps the old drawing stays, only breathed on
(running water a little more, since it moves), so the plate is a patchwork of drawings of different moments, as
an image on her glass "recèle l'histoire de tous les mouvements". The walkers are painted on in pastel where
they now stand; so whatever moves leaves its smear and each image holds a little of the ones before. The camera then
shoots the plate twenty-four times a second, lit from below: thin paint glows, the pastel's grain lets the
lamp through, the glass keeps its dust (`camera.wgsl`). The colours are ours, chosen for the bay; the
figures (dark coats, a coloured scarf, legs in stride, the guide's staff) are ours too. A figure that moves has its pastel dragged a little along
the way it came (as a wiped figure smears on the glass), and is drawn again a little differently each time (the
hand never puts it down twice in the same place); the foam at the sea's edge is laid in broken strokes that change
from drawing to drawing. The water's edge is painted where the water, a signed depth between the cells, crosses
zero, so the shore runs smooth and moves on as the flood creeps rather than a cell at a time. High water, the
tide's end, brings a dusk over the plate, the Mount's windows brighter in it. The rivers' water is drawn running out to sea until the flood's edge
reaches it, then running in, and that edge climbing a channel is drawn as a broken line of white water (the
bay's bore, the mascaret, comes only at the big tides, coefficient over 80; here every flood's edge is drawn so). The sand the ebb leaves
is painted soaked and dark. What is invented: the
sweeps' number, sizes and slants, the exact palette, and that the bay itself is repainted at each drawing (in her
films the sets often stay while the figures change).

## The sound

- **CNC, Au premier dimanche d'août** (above): the film "s'écoute (à partir de sons d'ambiance et de dialogues
  issus directement des bals de village"; it moves into dream "porté par les créations musicales du
  compositeur et clarinettiste Denis Colin", "d'une ambiance musette à des rythmes africains".

Attested: the place's own sounds under a clarinettist's music, in Miailhe's own film. Drawn: everything here
is made in code from the bay as it plays (`sound.rs`): the wind over the flats and the sea's edge as filtered
noise, louder as more water moves; each walker's footfalls, a soft thud on dry sand and a slap in water; a low
gulp when the sand takes someone; the Mount's bell (a church bell's partials, struck) for each walker who
reaches it, lower and three times when the sea closes round the Mount; a clarinet (a reed tone of odd
harmonics with breath and vibrato) answering each lead of a finger, higher the further out it leads, in D
dorian; a friend's lead as a lower clarinet on the other side. Nothing from Denis Colin's music is used or
imitated beyond the instrument.

## Together

Friends on their own phones each lead a party across the same tide. The keeper (toy-kit `together`) keeps the
round, the tide's progress, the moon and the bay's seed; everyone sends their guide and walkers five times a
second. A guide standing beside anyone's stuck walker pulls them out (two guides twice as fast). Alone, the
bay's own guide crosses beside you with a party in undyed wool. That this is how the real guides work
together is not claimed: the pulling rule is ours.

What a friend does is painted where it happens, in their party's colour (each guide carries a pennant of it):
rings opening at Genêts as their party comes out, a dab of chalk where their finger leads, a ring pulsing round
any walker stuck, the sand thrown up as one is pulled out (in the colour of the guide who pulled), a ring at the
Mount's foot as one comes across, and as they leave a ring closing where their guide stood and a low bell; their party is
not taken away but taken on by the bay from exactly where it stood, so it walks on to the Mount (or turns back
from the sea) on both phones alike: the friend's phone keeps the keeper's party the same way. The walkers they
brought across keep their windows lit. Every phone paints the same
water: the flood runs on the tide's own clock in steps all of one length, the keeper tells the moon the round's
bay was laid at and the rules switched on (a switch flipped on any phone is the room's), and a phone that joins
late, or comes back after its line dropped, floods on from the start of the tide to the keeper's moment before it
paints.
