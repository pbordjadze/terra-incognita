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

Invented: the toy's race is 100 m, not 500 m, so that a room gets a race in about half a minute; two boats,
not twenty; the boats' red and green and the names "red boat" and "green boat".

**The flag at the finish.** "Dragon Boat - Rowing since Remote Antiquity", China Educational Tours
(https://chinaeducationaltours.com/guide/dragon-boat-festival-what-is-dragon-boat.htm): "There needs to be a flag
for each boat to pull at the finish line"; "To grab the flag signals that the boat has finished the race". So a
standard hangs over each lane at the finish (`course::finish`) and the boat's drummer pulls it down as the bow
passes under it, then waves it. Invented: that the drummer is the one who grabs it (the page doesn't say who
does on the Miluo), the post's shape, the banner let down for the winners and the firecrackers on the bank.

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
the boat (`race::quality`); a second stroke on one beat checks it too; each bench follows the one in front by
0.55 of its error; a stroke shortens as the rate climbs (`race::length`); the two drums start half a beat apart;
a drummer whose boat is three metres behind pushes the pace from 72 to 78, and both push to 90 for the last
25 m.

Invented too, and the game's own rule: a crew's spirit (`race::warmth`). The village's own home crew pulls
steadily; a crew with the room's phones in it pulls for them, harder the more of their strokes land on the
drum, slack when they sit still; a phone's bench left idle pulls nothing and the bench behind it has no one to
follow; alone, the red crew pulls for the reader's drum the same way. No study says a crew does this; it is
there so that in a room trying always beats doing nothing. `examples/race.rs` races each way of paddling a
boat against the home crew over 100 m: one phone idle loses by about 19 m, pulling wildly (strokes at random)
by 2, raggedly (a fifth of a second off) wins by 7, well by 11; alone, not drumming loses by about 2 (the reader's
boat with no one drumming it pulls a shade below the home crew), a steady drum wins by 13.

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

**Faces, solid and hollow.** Kronthal again: "The faces of noble gentlemen and women are usually completely
cut away, leaving graceful outlines of eyes, nose, lips, and forehead (see fig. 5), while those of the comic
actors, warriors, mythological, and hell figures are most often left solid or painted". A making guide
hosted at Stanford's CCRMA (https://ccrma.stanford.edu/~bt5/shadow/text-puppet_making.html; it describes
Taiwan's figures, which come from the same tradition) names the two ways: "Yang Ke (i.e. face part is
hollowed out, leaving only facial lines)" with "straight side-face feature, so the remaining facial lines are
colored with black", and "Yin Ke technique (i.e. the face is solid, only the lines are carved), so the facial
part must be painted with colors"; its carvers use "all kinds of carving knives ... for carving the facial line
pattern", "a wooden hammer" and "a wooden board ... placing under the skin for easy hammering"; "In early
times, there were only 3 basic colors, red, green and black". So the village's paddlers, drummers and
steerers have solid faces with their brow, eye and mouth painted dark on (`figures::painted`), and the room's
own paddlers, the heroes of the piece, have hollow faces: the face cut away and only fine strips of hide left
for the profile, the brow and the long eye (`figures::hollow`), the lamp straight through.

**Joints.** Kronthal: "The puppet maker cuts joints between the legs, arms, and torso into shapes resembling
wheels with spokes. These radial cuts prevent a large dark spot from appearing on the screen where parts
inevitably overlap, creating two layers for the light to penetrate." So every arm's part is cut at its joint
end as a wheel of four spokes (`figures::limb`).

**Scenery is cut hide too, close to the screen.** Kronthal: "Several performers manipulated the puppets and
scenery at once"; "When the puppets are held very close to the screen, the colors and details in carving are
all sharply in focus"; "When the puppet moves back, its shadow becomes larger and less distinct." Round one the
hills were soft blurs held far back and the crowds were solid black; now the hills are a set piece of dyed hide
with strata cut through, held near the gauze, and both banks' crowds are dyed hide with their clothes cut
through (the far bank's paler and a little softer), as every figure of the troupe's is. The village's paddlers
are held a hair back from the gauze, the room's pressed flat to it, so a player's own figure is the sharpest
in the boat.

**The screen.** Berthold Laufer, *Oriental Theatricals*, Field Museum guide, 1923
(https://archive.org/details/orientaltheatric00chic): "When held against the light they are transparent. A
screen of white gauze (Case 8), lighted by means of oil lamps from behind, is stretched between two poles; and
the figures, held by wires stuck into bamboo or reed handles, are skilfully manipulated behind the screen";
"all the stage requisites, as sea, clouds, rivers, gardens, mountains, palaces, temples, courts, sedan chairs,
boats, gods, demons, and monsters are well represented in the shadow performance"; "The performance is always
accompanied by a small orchestra".

How the toy follows it (`hide.rs`, `hide.wgsl`, `lamp.wgsl`): every piece is a cut hide laid on a white layer
that the lamp's light passes through, so two separate pieces multiply where they cross, as light through two
dyed hides does (Kronthal's "two layers for the light to penetrate", the dark spot the spoked joints are cut to
avoid); the dye is the hide's colour, the carving (scales, waves, coins, combs, cloth, lattice) is cut through to
the light, and a dark rim is the hide's cut edge; a piece held further from the gauze is drawn larger and
softer, as Kronthal says; paddlers are jointed parts (torso, head in its collar, upper arm, forearm, paddle) on
round joints; two oil lamps behind the gauze flicker. The scenery is the stage requisites Laufer lists: water,
clouds, hills, a temple, boats.

Laufer's guide says the figures are "cut out of parchment, usually ox or sheep skin evenly colored and varnished
on both sides" and "Head, arms, and legs being cut out separately"; Kronthal says donkey was traditional. The
toy follows the knife, not the animal.

Invented: every figure's design (no Laufer figure is copied); the carving patterns, drawn as procedures rather
than cut by a knife; the crowds, parasols and willows; the back flags with a sign cut through, which the room's
paddlers wear so each player can find their own (after the pennants a stage general wears on his back), and
their dyes, which go past the three early colours; the course strip along the foot of the screen; the
capital letters the phone shows, cut as strips of hide.

**Overlaps: kept apart by the staging, and a set piece is one hide.** The same passage is why the toy keeps
separate pieces from crossing: a figure laid over another figure or over scenery on the gauze reads as both
at once, darker and tangled, which is what the makers cut the spoked joints to prevent within one figure.
Kronthal and Laufer say the scenery is separate pieces worked alongside the figures ("Several performers
manipulated the puppets and scenery at once"), and the pages fetched say nothing more about how a troupe
places them, so the rest is our reading, said here as such. Each boat keeps to its own strip of the screen:
its crew, its back flags, the standard its drummer holds up and the finish post over its lane stand no
higher than the lane allows (`View::room`), and each post is let down into the water once its standard has
been pulled. The far bank is one long set piece (hills, temple, willows and the crowd), and the near bank
another (its crowd and parasols on a strip of ground): within a set piece each part is dyed and carved in
its own place on the one hide, so a willow lies over its hill rather than through it (`Look::inlay`, drawn
over what lies under it, its carving still cut through to the lamp). The clouds are the backcloth's, behind
the hills, and are taken off when the winners' banner comes down; the banner is let down onto the far bank's
set piece, above the far boat's lane, nothing of it reaching the boats. The figures stay separate pieces and
multiply where they cross, as the paddlers' arms and paddles do over their hull.

The figures' maker keeps a face clear: a paddler holds the paddle out ahead of his chest, so its shaft and his
arms pass before his face through the recovery and never across it, and the far bank's crowd stands above the far
boat's heads, not behind them (pale hide over a crowd's dark hide disappears). Both are our own placing, judged
by eye on the screen, not from a figure.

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
start, cymbals and a suona at the finish. The race's own sounds go through the same horn: the splash of each
village blade, the hull's knock and rush when a whole crew lands as one, the bank's shout with it, the crowd's
roar as the boats near the line and firecrackers at the finish. A phone plays only its own blade.

Invented: the chain's numbers (resonances, band edges, wow depth) are our reading of the medium, not a
measurement of Laufer's cylinders; the suona's phrase is our own, on a pentatonic scale, not a transcription.
