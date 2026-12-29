# Dragon Boats: sources

Every page below was fetched on December 28 and 29, 2026 before it was quoted. What the toy invents is said
under each heading.

## The place and the race

**The Miluo's race.** Zou Shuo, "Women paddlers make waves", *China Daily*, June 11, 2024, from Miluo, Hunan
(https://www.chinadaily.com.cn/a/202406/11/WS666789a0a31082fc043cbbd1.html): the village crews "participated
in the annual dragon boat race held on the Miluo River to commemorate Dragon Boat Festival"; "Each team
consisted of 22 members — 20 paddlers, one drummer and one helmsman"; "the 500-meter race"; and of Qu Yuan,
"he committed suicide by drowning himself in the Miluo River". `PLACE` is the Miluo below the town
(113.08 E, 28.80 N).

Invented: the toy's race is 200 m, not 500 m, so that a room gets a race in about a minute; two boats, not
twenty; the boats' red and green and the names "red boat" and "green boat".

**The boat and the stroke.** Gomory, Stokes and Ball, "2D kinematic and kinetic characteristics of the dragon
boat paddling stroke", ISBS 2012 (https://ojs.ub.uni-konstanz.de/cpa/article/view/5296/4868): "teams of 20
paddlers sitting in pairs on 10 fixed wooden benches in a long narrow boat (12.4m long, 1.14m wide), with a
drummer at the front urging the paddlers on and a helm at the rear steering the boat via a long sweep oar";
from Ho et al., "moderate intensity (65 strokes per minute, peak force 263-267N, mean force 132-140N ...)",
elite crews at "80-90 strokes per minute", "trunk flexion at entry 41 ±8° ... at exit 21 ±4°", "paddle angle at
entry 40 ±7°"; and "Paddle displacement at the water interface is in the direction of boat movement and this may
indicate a breaking force during part of the paddling stroke." So the hull is 12.4 m with ten benches
(`figures.rs`), the drum runs 72 to 88 a minute (`race.rs`), and a paddler leans from about 41° to 21° and swings
the paddle from about 40° ahead (`scene::pose`).

Invented, and said so in the rules only as the toy's own: how much a stroke off the drum costs. The paper above
shows a blade can brake; how a crew's timing scatter turns into lost speed is not measured there. The toy's
numbers are ours: a stroke within 0.08 s of the drum is whole, worse to half at 0.3 s, and past 0.3 s it checks
the boat (`race::quality`); each bench follows the one in front by 0.55 of its error; a stroke shortens as the
rate climbs (`race::length`); the two drums start half a beat apart. Tuned with `examples/race.rs` so that a crew
scattered by a tenth of a second loses about ten metres in 200.

## The look: Peking leather shadow figures

**What Laufer bought.** Lisa Kronthal, "Conservation of Chinese Shadow Figures: Investigations into their
Manufacture, Storage, and Treatment", *JAIC* 40:1 (2001)
(https://cool.culturalheritage.org/jaic/articles/jaic40-01-001.html): Laufer "purchased the complete holdings of a
19th-century puppet master", "including musical instruments, stage curtains, playscripts, and more than 1,000
shadow figures"; "The Eastern school, which is the focus of the AMNH collection".

**How they were made.** Same article: making "begins with soaking a hide in water and then stretching it on a
frame"; "The wet skin, traditionally donkey, is rubbed and scraped, first with a stone, then with bamboo";
it "is cut out using specialized chisels and knives"; "Most of the puppets depict human figures and are
composed of 11 parts"; "The puppet maker cuts joints between the legs, arms, and torso into shapes resembling
wheels with spokes"; heads "fit into a collar of parchment, allowing the character to change costume or
persona"; "the skin was painted on both sides with vegetable dyes"; "An application of oil, usually tung oil,
was applied in order to saturate the colors"; "The puppeteer attached iron alloy wires with bamboo handles to the
figures for manipulation"; and "When the puppet moves back, its shadow becomes larger and less distinct."

**The screen.** Berthold Laufer, *Oriental Theatricals*, Field Museum guide, 1923
(https://archive.org/details/orientaltheatric00chic): "When held against the light they are transparent. A
screen of white gauze (Case 8), lighted by means of oil lamps from behind, is stretched between two poles; and
the figures, held by wires stuck into bamboo or reed handles, are skilfully manipulated behind the screen";
"all the stage requisites, as sea, clouds, rivers, gardens, mountains, palaces, temples, courts, sedan chairs,
boats, gods, demons, and monsters are well represented in the shadow performance"; "The performance is always
accompanied by a small orchestra".

How the toy follows it (`hide.rs`, `hide.wgsl`, `lamp.wgsl`): every piece is a cut hide laid on a white layer
that the lamp's light passes through, so pieces multiply as translucent dyed hide does, never paint over each
other; the dye is the hide's colour, the carving (scales, waves, coins, combs, cloth, lattice) is cut through to
the light, and a dark rim is the hide's cut edge; a piece held further from the gauze is drawn larger and
softer, as Kronthal says; paddlers are jointed parts (torso, head in its collar, upper arm, forearm, paddle) on
round joints; two oil lamps behind the gauze flicker. The scenery is the stage requisites Laufer lists: water,
clouds, hills, a temple, boats.

Invented: every figure's design (no Laufer figure is copied); the carving patterns, drawn as procedures rather
than cut by a knife; the crowds, parasols and willows; the capital letters the phone shows, cut as strips of hide.

## The sound: Laufer's cylinders

**The recordings.** Indiana University Libraries, *First Recordings* (https://libraries.indiana.edu/firstrecordings):
Laufer "recorded a variety of musical and dramatic performances on fragile wax cylinders" in 1901 and 1902 on
the Jacob H. Schiff expedition, now some 400 cylinders at the Archives of Traditional Music. Its newsletter's
"From the Vault" (fetched as a PDF) describes "399 wax cylinders of Chinese drama, songs and shadow plays",
"recorded in Peking and Shanghai between 1901 and 1902".

**The medium.** "Brown wax cylinders", cylinder.de (https://www.cylinder.de/guide_brown-wax-cylinders.html):
"Brown wax cylinders were commercially discontinued by Edison in 1902"; "In most cases, the desired speed will
be found between 120-160 rpm"; "During playback one can hear a distinctive, scratchy and hissing noise."

How the toy follows it (`sound.rs`): everything plays live through one mono chain, a horn's three resonances,
a narrow band, hiss, crackle and a slow wow at the turning of a cylinder at about 144 rpm. The band is a small
percussion band of the kind that went with a shadow play: barrel drums (a membrane's first modes), a gong at the
start, cymbals and a suona at the finish.

Invented: the chain's numbers (resonances, band edges, wow depth) are our reading of the medium, not a
measurement of Laufer's cylinders; the suona's phrase is our own, on a pentatonic scale, not a transcription.
