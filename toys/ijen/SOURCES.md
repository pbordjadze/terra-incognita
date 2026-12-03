# Ijen: sources

Ijen (a working title) is the crater floor of Kawah Ijen, East Java, Indonesia, at night: the blue fire over
the vents and running down the rock on the molten sulfur, the sulfur setting yellow, the gas drifting over
the crater, the acid lake below. It is painted straight onto film, as Stan Brakhage painted his films from
the 1980s on. Every page below was fetched on December 3, 2026. Nothing is bundled or fetched at run time:
the crater, the fire and the paint are made by code.

## The real thing

- **The blue fire.** Smithsonian Magazine, "Why Does This Indonesian Volcano Burn Bright Blue?"
  (https://www.smithsonianmag.com/science-nature/why-does-indonesian-volcano-burn-bright-blue-180949576/):
  "combustion of sulfuric gases in contact with air at temperatures above 360°C"; the gases emerge
  "sometimes in excess of 600°C"; "Exposed to the oxygen present in air and sparked by lava, the sulfur
  burns readily, and its flames are bright blue"; "at times it flows down the rock face as it burns";
  "because only the flames are blue, rather than the lava itself, the effect is only visible at night".
  The miners' sulfur is "formed after the blue flames have gone out".
- **The flames' height.** National Geographic, "Stunning Electric-Blue Flames Erupt From Volcanoes"
  (https://www.nationalgeographic.com/science/article/140130-kawah-ijen-blue-flame-volcanoes-sulfur-indonesia-pictures):
  the gases "emerge from cracks in the volcano at high pressure and temperature—up to 1,112°F (600°C)";
  "they ignite, sending flames up to 16 feet (5 meters) high"; the sulfur "continues to burn as it flows
  down the slopes"; "a mining company installed ceramic pipes on an active vent near the edge of the lake";
  "the miners break it up and haul it off the mountain on their backs".
- **The lake, the pipes, the colour of molten sulfur.** Wikipedia, "Ijen" (https://en.wikipedia.org/wiki/Ijen):
  "a one-kilometre-wide (0.62 mi) turquoise-coloured acidic crater lake", "the largest highly acidic crater
  lake in the world", pH "<0.3" (2001); "Escaping volcanic gases are channeled through a network of
  ceramic pipes, resulting in condensation of molten sulfur. The sulfur, which is deep red when molten,
  pours slowly from the ends of these pipes"; miners carry "75 to 90 kilograms" up 300 m to the rim.
  geology.com, "Kawah Ijen" (https://geology.com/volcanoes/kawah-ijen/): the gases "burn with an electric
  blue flame"; molten flows burn blue too; the lake's pH "as low as 0.5"; 8.058° S, 114.242° E.
- **Sulfur's own rules.** Wikipedia, "Sulfur" (https://en.wikipedia.org/wiki/Sulfur): it "melts at
  115.21 °C"; "Molten sulfur assumes a dark red color above 200 °C"; heated from 160 °C to 195 °C its rings
  open into chains, "a factor of more than 10000 increase in viscosity"; it "ignites in air at about
  260 °C"; it "burns with a blue flame"; solid sulfur is "a characteristic lemon yellow".
- **Sulfur cracks with heat.** University of Minnesota, Common Minerals, "Sulfur"
  (https://commonminerals.esci.umn.edu/minerals-o-s/sulfur): "It is such a poor conductor of heat that
  simply holding a sulfur sample in your hand can cause its surface to expand" and break away.

### How the toy follows them (`src/crater.rs`)

- Seven vents, unevenly spaced, give gas and molten sulfur at 340 °C (invented: the sources give the gas "up to 600 °C" and say
  the sulfur condenses from it). The gas's sulfur burns blue over each vent: tongues that rise, speed up,
  lean with the wind and die within a second. Each vent breathes on its own slow rhythm, and now and then
  one flares by itself (invented, as surges of gas; the flames reach "up to 16 feet (5 meters)"). Switch 1 off: nothing burns, and the scene is the red flows
  and the gas alone.
- The molten sulfur runs down a grid of the rock to the lowest neighbours, as freely as its heat allows:
  sluggish when hottest, nearly still between 160 and 195 °C (the viscosity jump), runny below 160 °C,
  stopped below 115 °C. Above 260 °C it burns as it runs (short blue tongues on the flow), which slows its
  cooling while its fuel lasts (invented, as is every rate). Below 118 °C it sets lemon yellow and raises
  the rock, so later flows go round it. Switch 2 off: nothing sets, and the flows run on, amber, to the lake.
- Dye by heat: blood red above 200 °C (Wikipedia's "dark red", "blood-red"), red-brown through the thick
  range, amber below 160 °C (drawn: the sources give no colour there), lemon when set.
- Flows reaching the lake run on a moment in the shallows, red, hissing and steaming, then are quenched,
  and their yellow clouds the turquoise for a few seconds (drawn).
- The gas, burnt and unburnt, rises and is carried by the wind, more of it higher up. Switch 3 off: no
  wind, and the gas and flames stand straight up.
- A tap on set sulfur breaks it (pieces thrown up) as the miners do; elsewhere it opens a vent on the rock,
  which bursts and then settles. Old set sulfur is slowly carried away (the miners; drawn).
- Time runs faster than life: a flow that would take minutes to set sets in seconds.
- The crater's shape (the rim, the slope, the lake's shore) is drawn, not surveyed.

## The look: Stan Brakhage's painted films

- **The Dante Quartet** (1987). Centre Pompidou's record (https://centrepompidou.fr/en/ressources/oeuvre/cnyyjyz):
  "Film 16 mm couleur, silencieux", "6 min 30 s", "A l'origine le film a été peint sur des pellicules
  70 mm et 35 mm IMAX et Cinémascope." Wikipedia, "The Dante Quartet"
  (https://en.wikipedia.org/wiki/The_Dante_Quartet): it "took six years to produce"; he "often worked with
  previously photographed material that was then scraped away or otherwise manipulated"; "The paint was
  applied very thickly onto the film, up to half an inch thick." Electronic Arts Intermix
  (https://em-arts.org/en/independent-films/the-dante-quartet): "Originally painted on IMAX and Cinemascope
  70mm and 35mm, these paint-laden rolls have been carefully re-photographed and translated to 35mm and
  16mm compilations by Dan Yanofsky of Western Cine"; "16mm, colour, silent, 8 min."
- **His materials and method,** in his own words. Sight and Sound, "All that is light: Stan Brakhage on
  film" (https://www.bfi.org.uk/sight-and-sound/interviews/all-that-light-stan-brakhage-film): "translucent
  acrylics" and India inks, with dyes mixed in or not; whole films made with "Magic Markers"; paint applied
  with his fingers, a different colour on each; the film first prepared with chemicals so the paint dries
  into patterns, chemicals again while it dries; "Finally I go over it a frame at a time to stitch these
  patterns into a unified whole", like playing the piano, 24 painted frames to a second; on 65 mm IMAX "as
  if an easel painter had been given a wall"; words scratched into the emulsion become "carriers of light";
  coloured powders under vibrators and magnets, film baked.
- **Holding each image.** Fred Camper, "Brakhage's films" (https://fredcamper.com/Brakhage/FC.html): "The
  majority of Brakhage's films in his last decade were hand-painted", with optical printing "often used to
  extend individual images for two or three or occasionally four frames"; the films are "immersive,
  characterized by non-hierarchical compositions every part of which seem to be equally active".

### How the toy follows it (`src/strip.rs`, `src/strip.wgsl`, `src/projector.wgsl`)

What is kept is the strip's optical density: the paint's absorbance of red, green and blue. Layers of dye
add their densities and the projector's lamp comes through as `exp(-density)`, as light does through
translucent acrylic and dye on a clear base. A new image is painted for every drawing and held for two
frames, then three, at 24 frames a second (Camper's two or three). For each drawing:

1. The strip is "prepared with chemicals": India ink laid over the whole frame dries in blooms, each with
   a darker tide-line where it dried, a brush smeared through them at an angle new each drawing (`blooms`
   and `smear` in `strip.wgsl`); every drawing lays them afresh, so the paint boils from image to image. A
   dye has run into some blooms (violet, madder, dark green). About one drawing in eighteen flashes:
   flooded with madder, wiped nearly clear or drowned in violet (not with Reduce Motion). The night sky is thinner
   ink, the rock dense, the lake turquoise dye under the ink; set sulfur is lemon dye with ochre ink
   settling into it as it ages; the gas is a grey-violet wash; the fire's light thins the ink toward blue.
2. Wiped with a finger: wherever sulfur runs, a stroke wipes the ink off toward where it flows and lays
   in the dye of its heat; each vent's flame, two to four tongues painted up from a narrow, bright root,
   each its own length every drawing and streaming with the wind toward its tip; a finger's new vent
   bursts open in a flash and a ring; the tongues that detach and rise are three thin, translucent strokes, root to tip,
   narrowing and wavering, pale blue at the root to violet at the tip, its tip now and then split in
   two; the fire and the red flows laid on the lake as bright dashes broken by the ripples, and the
   ripples' glints. Sulfur smoke drifts in slow wisps over the rim.
3. Ink smeared down the rock with a fingertip, three ridges to a smear.
4. Alcohol flicked from a toothbrush: each drop lifts the ink to a pale circle and leaves a dark rim.
5. Left to dry (`dry.wgsl`): each wet edge creeps along the strip's unevenness, the dye pools into a
   darker rim where it changes fast (as a drop dries to a ring), and thin dye granulates into specks.
6. Scratched through the dried paint: the stars, each there or not and larger or smaller from drawing to
   drawing; and up to three scratches the length of the strip, staying where they are for some seconds
   and flickering in and out, as a worn print's do.

Each image is a new mix: the blue is mixed afresh for every drawing (a little more cobalt, cyan or
ultramarine), so the fire's colour shivers from image to image as hand-painted frames do. The strip is
painted at half the screen's resolution and the next image is painted on a second strip while the first
is projected (two frames of work for one image), then swapped in.

Then the projector (`projector.wgsl`): the weave of the frame in the gate, the lamp's flicker, the print's
grain, dust and pitted emulsion a frame at a time, halation round the brightest paint, the corners darker.

Invented: what Brakhage painted was not a place; here the strokes follow a simulated crater. The paints'
densities are chosen, not measured. Whether he used toothbrush-flicked alcohol is not in the fetched
sources (a quotation of his book *Painting Film* reported in search results, not fetched, mentions
alcohol on a twisted Kleenex and flicked from a toothbrush); it is kept as plausible, and said so.

## The sound

Brakhage's painted films are silent (the Pompidou: "silencieux"; EAI: "silent"); in the BFI interview he
says he sees no need for a film to be accompanied by sound. So the sound is what a painted print gives in
the projector, and the crater as such a print might carry it (`src/sound.rs`):

- the projector's claw pulling down a frame 24 times a second, and its shutter (attested by any film
  projector; the level is drawn);
- the paint over the strip's edge, where a sound print's optical track would be, read by the sound head:
  every frame's paint one step of loudness, held for a twenty-fourth of a second (invented: a conceit, not
  something Brakhage did);
- through that track, Ijen: the fire's roar (pink noise, deeper and louder the more burns), the jets'
  hiss, a vent flaring (a low swell and a pop), burning sulfur popping, a vent opening as a gas pop, a whoomp and a thump falling
  from 95 to 40 Hz, set sulfur crackling as it cools (sulfur cracks
  with slight changes of heat: Minnesota's page above) and a fine hiss as it sets, a break's knock and
  its pieces scraping and falling, a flow hissing into the lake, the wind and its gusts (a rush when the
  finger turns it). None of these is a recording; the sources found describe no
  measurement of Ijen's sound, so all of it is drawn;
- all through an optical track's band (to 7 kHz) and its grain (`toy_kit::voice::optical::Track`).

## Credit

Stan Brakhage's films are his estate's; nothing of them is copied. The Sight and Sound interview, the
Pompidou record, Camper's notes and the science pages are quoted for their facts.
