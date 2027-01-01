# Iguaçu: sources

What the toy shows, what is measured or attested, and what is drawn. Every page below was fetched while the
toy was built (Dec 3, 2026); quotations are from those pages.

## The real thing: great dusky swifts at Iguaçu

- **The species.** *Cypseloides senex*, the great dusky swift. Wikipedia (en, "Great dusky swift"): "the
  largest member of genus *Cypseloides*"; "chocolate brown crown and throat with pale gray edges to the
  feathers"; it "roosts around waterfalls and is known for flying through the Iguazu Falls"; it "nests in
  large colonies on a cliff, either beside or behind a waterfall", the nest "made of moss and pebbles
  cemented with mud"; its call "a ti-ti-ti sound followed by a buzz, tirr-tshaarr"; it "often feeds in
  flocks". https://en.wikipedia.org/wiki/Great_dusky_swift
- **Flocks of hundreds; a fluttery flight.** Birds of the World / Neotropical Birds (C. Rosenblatt, 2014):
  "Regularly congregate and roost in flocks of hundreds at waterfalls (Pacheco and Olmost 2005)" [sic]; "This
  species has a rather fluttery flight (Chantler 2000)"; "spends most of its time in flight, landing only
  to roost or at the nest". https://birdsoftheworld.org/bow/historic/nb/grdswi1/1.0/behavior
- **Through the water, behind it, and when.** iguazufalls.com, "Swifts Behind the Waterfalls of Iguazu":
  "Great Dusky Swifts can fly directly through sections of falling water to reach protected rock walls and
  ledges", "disappearing through the white curtain and later emerging from what seems to be solid water";
  "They use protected irregularities, ledges and recessed sections of the rock wall"; "The birds do not
  remain directly beneath the heaviest part of the cascade"; "early morning and late afternoon may provide
  especially interesting movement as birds leave or return to roosting areas".
  https://iguazufalls.com/?p=7207
- **Why there.** BBC Wildlife (Discover Wildlife, D. Graham): the steep walls and falling water "offer good
  protection against both climbing and flying predators"; "A group of swifts clings to a damp cliff face at
  Iguazu Falls". Size "about 18 centimetres". https://www.discoverwildlife.com/animal-facts/birds/great-dusky-swift-iguazu-falls
- **The falls.** Wikipedia (en, "Iguazu Falls"): the edge "about 2.7 km long"; the biggest falls "between
  60 and 82 m"; the number of falls "fluctuates from 150 to 300, depending on the water level"; average
  flow about 1,750 m³/s, 45,700 m³/s in the June 2014 flood, 300 m³/s in the 2006 drought.
  https://en.wikipedia.org/wiki/Iguazu_Falls

**Drawn, not measured.** The swifts' numbers on screen (56), their speeds and how long each stays on its
ledge are drawn, and the evening's coming and going is compressed into a minute's cycle: in life they come
back in the late afternoon and leave in the morning. The switch "Avoid the heaviest water" is the
source's "do not remain directly beneath the heaviest part of the cascade"; how a swift in the toy picks its
water (the lightest of a few looks) is drawn. That water too heavy beats a swift down and it tumbles out of
the spray is this toy's game, not a fact about the birds: no source describes it, and the toy says so
nowhere as fact. The view is the Garganta do Diabo's U from its open end, its far middle high and short and
its arms coming forward down both sides, the throat full of spray; its heavy sheets, the few thin places
where the rock shows through, two slim rock islands and the ledges are drawn after photographs of the falls
in general, not a survey. The low sun is drawn behind the falls, so the spray is lit at its rim: the Brazilian
walkways are on the river's east bank, looking west across to the Argentine side, where an afternoon sun
would stand (reasoned from the map, not from a source that says it). No rainbow is drawn, since one stands
opposite the sun. The flood a held finger pours is the river's real range in kind (a drought's 300 m³/s to a flood's
tens of thousands), not in measure.

## The look: Ypê Nakashima's *Piconzé* (Telstar, São Paulo, 1966–72)

- Eduardo (UFMG master's dissertation, 2022, ch. 2.2, from the documentary *Ypê*, Helio Ishii, 2009): the
  film "foi feito por poucos artistas nos fundos de uma casa em São Paulo, no estúdio Telstar"; "o primeiro
  longa-metragem em animação colorido do Brasil"; Itsuo Nakashima shows "a diagramação (layout) de um dos
  cenários feito a lápis por Ypê e … a arte final do mesmo cenário, feita com colagens de revistas e jornais
  em algumas partes e em outras pintadas com tinta guache, a exemplo do azul do céu e do marrom do chão";
  "o estudo de cores com o mapeamento delas por números"; "sete desenhistas"; Ypê "colocou um anúncio no
  jornal da colônia japonesa em busca de pessoas que tinham interesse em desenhar e não de pessoas que eram
  desenhistas". https://repositorio.ufmg.br/bitstream/1843/47241/1/Disserta%c3%a7%c3%a3o_Eduardo_UFMG%20-%20Digital%20PDFA.pdf
- Wikipedia (pt, "Piconzé"): begun in 1966, "concluída em 1972 e lançada em 24 de janeiro de 1973"; Ypê
  arrived in Brazil in 1956; Ayao Okamoto "fez a arte-final durante 3 anos"; music by Damiano Cozzella and
  Décio Pignatari. https://pt.wikipedia.org/wiki/Piconz%C3%A9

**As built.** The background is a board laid once (`board.rs`): sky, clouds, river and pool brushed in
gouache (`Kind::Gouache`: opaque, matte, in strokes with ridges); the rock wall behind the falls torn and cut
from newspaper photographs (`Kind::News`: one coarse black screen at 45° on greyer paper; one strip shows its
column of type turned on its side) and magazine photographs (`Kind::Magazine`: cyan, magenta, yellow and
black screens at their usual angles on white coated paper); the forest, the forested banks, the rock islands
between the cascades, moss and ferns cut from magazine
photographs of leaves and rock, each cutting with its own magazine's colour cast. A torn piece shows the paper's white core along its edge;
a cut piece has the short straight runs of scissors. The photographs themselves are made by the shader:
leaves, wet rock, water, moss, type. The low sun is a gouache disc in an airbrushed glow, the throat under
the falls a pale gouache mass, and each ledge's wet top a gold stroke. Over the board, the cels (`cels.rs`), each colour from a numbered pot
(`POTS`): the swifts traced in ink and painted flat in two browns; the water painted without a line, in a
six-drawing cycle of strands and highlights over each sheet, the brink a gold-backed band breaking white;
the spray airbrushed (`Kind::Air`) in billows, each with a gold rim on its sun side, the foam dry-brushed;
a swift going through tears a hole to the dark rock that closes in four drawings, with drops on arcs and a
puff of spray. A swift clinging on the dark rock is traced in a pale line instead of black, as
ink-and-paint traced a dark figure meant to read on a dark ground. The
figures move on twos (12 drawings a second at 24 exposures). Each cel level tints what lies under it a little,
as a cel's own film does. A magazine overlay of leaves lies over the cels at the bottom. Shot on 35 mm colour
(`print.wgsl`): grain new every exposure, the gate's weave, the lamp's flicker, dust a frame at a time.

**Invented.** No frame of *Piconzé* was seen; what its backgrounds and cels looked like is from the
description above (pencil layout, collage of magazines and newspapers, gouache sky and ground, numbered
colours). The swift drawings, the water's cycle, the halftone screens' size (coarser than a real magazine's,
so that the print shows at a phone's size) and the film's look are this toy's. The amateurs' hand (Ypê's
seven drawers, recruited for their wish to draw) is suggested only by an uneven ink line.

## The sound

- The Paraguayan harp. Wikipedia (en, "Paraguayan harp"): "the national instrument of Paraguay"; "Tuning for
  each octave is a seven-note natural [diatonic scale]"; "played with the fingernails, which are kept long";
  "The right thumb is used for … glissando on the upper strings"; its classic pieces include "Pajaro
  Campana" and "Cascada". https://en.wikipedia.org/wiki/Paraguayan_harp
- The swifts' call: "a ti-ti-ti sound followed by a buzz, tirr-tshaarr" (Wikipedia, above).

**As built** (`sound.rs`): mono through a 35 mm optical track's narrow band and hiss (`voice::optical::Track`),
as a Brazilian feature of 1972 was released. The falls' roar is pink noise filtered low, with a hiss of white
over it, louder with more water. Each swift through the water splashes (band-passed noise) and plucks one of
sixteen harp strings, D major from D4, laid across the falls from left (low) to right (high), as Karplus–Strong
plucked strings with a bright, nail-like attack; a swift bursting out of its ledge plays the thumb's run up
five high strings; one beaten down, a low string and a thump. A touch on the falls plucks its string at once.
The calls: three short ticks near 4–5 kHz, then a buzz of band-passed noise chopped at 70 Hz.

**Invented.** *Piconzé*'s own score (Cozzella and Pignatari) was not heard and is not imitated. The harp is the
region's instrument (the falls are on the frontier of Brazil, Argentina and Paraguay), chosen for the place,
not taken from the film; its strings, tuning and decay are a synthesis, not a recording or a transcription of
any piece.
