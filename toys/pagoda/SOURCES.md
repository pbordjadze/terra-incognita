# The Pagoda: sources

The five-storey pagoda of Hōryū-ji, Ikaruga, Nara, Japan (34.614 N, 135.734 E). Every page below was fetched
on December 28–29, 2026; quotations are verbatim. What is drawn or invented rather than measured is said under
each heading.

## The real thing

**The pagoda.** Hōryū-ji's own page, "Five-storied Pagoda" (https://www.horyuji.or.jp/en/garan/gojyunoto/), as
read: it is "the oldest pagoda of this type in Japan", erected in the Asuka period, "approximately 32.5 meters
tall from the base", with "five tiers which use flexible wooden joints" to absorb an earthquake's energy, and
"its central pillar is made from a Japanese cypress tree felled in 594"; the Buddha's relics are entombed some
three metres below the base. Its page on the precinct (https://www.horyuji.or.jp/en/garan/): "The grounds of
Horyuji (Horyu Temple) house the world's oldest surviving wooden structures." Wikipedia, "Hōryū-ji"
(https://en.wikipedia.org/wiki/H%C5%8Dry%C5%AB-ji): "32.45 meters in height (122 feet)", "one of the oldest
extant wooden buildings in the world"; "A tree ring survey conducted in 2001 revealed that the wood for the
shinbashira of the five-story pagoda was cut down in 594"; the fifth storey is unusually small. The page calls
the Kondō, not the pagoda, "widely recognized as the world's oldest wooden building": the brief's "the world's
oldest wooden building" belongs to the Kondō beside it, and the toy's words say neither.

**Why pagodas stand.** Wikipedia, "Shinbashira" (https://en.wikipedia.org/wiki/Shinbashira): the central
pillar "has long been thought to be the key to the Japanese pagoda's notable earthquake resistance" (citing
The Economist, Dec 18, 1997, "Why pagodas don't fall down", which could not be fetched); "newer research
shows that the very wide eaves also contribute to the inertial stability of the pagoda"; Tokyo Skytree's
central column "is not directly connected to the tower itself and is designed to cancel out the swaying"; and
"records show that only two of the pagodas have collapsed during the past 1,400 years owing to an earthquake".
Gizmodo, "How Japan's Oldest Wooden Building Survives Giant Earthquakes"
(https://gizmodo.com/how-japans-oldest-wooden-building-survives-giant-earthq-5846501): in a quake "the floors
will sway in a slithering fashion, with each floor moving in the opposite direction" to the ones above and
below; the pillar "doesn't actually support any of the building's weight"; "The individual floors themselves
aren't solidly connected to their neighbors either"; the builders "extended the eaves far away from the
walls"; the two that came down were "the pair at Todai-ji temple". The brief said no five-storey pagoda is
known to have fallen to an earthquake: the sources say two pagodas (Tōdai-ji's) have, in 1,400 years, so the
museum label says that, and the rules ask why "no quake" has brought this one down.

**Japan's quakes on the scale.** Magnitudes from Wikipedia, "List of earthquakes in Japan"
(https://en.wikipedia.org/wiki/List_of_earthquakes_in_Japan): 1361 Shōhei 8.4 Ms; 1707 Hōei 8.6 ML; 1854
Iga-Ueno 7.25 MK; 1891 Mino–Owari 8.0 ML; 1944 Tōnankai 8.1 Mw; 1995 Kobe M 6.9 (USGS, cited there); 2011
Tōhoku 9.1 (ANSS, cited there). 1596 Keichō–Fushimi from its own page
(https://en.wikipedia.org/wiki/1596_Keich%C5%8D%E2%80%93Fushimi_earthquake): "7.5 ± 0.25 MJMA"; "Temples
including the Tō-ji, Tenryū-ji, Nison-in, Daikaku-ji, Hōkō-ji were destroyed." The scales differ (Kawasumi,
surface-wave, local, moment); the toy puts them on one line, as a reader would. All came after the pagoda
was built; how hard each shook Nara is not in these pages, and the toy does not say.

**What is drawn.**
- `building.rs`: each storey one mass on loose joints (a spring, viscous give and wood-on-wood friction) on the
  storey below; the pillar one more mass, a cantilever from its stone; a storey that swings `GAP` from the
  pillar knocks on it and is thrown back. The sources give the alternating sway, the free pillar and the
  flexible joints; they do not give the levers that make each storey's own swing the alternating one: we add a
  seesaw coupling between neighbouring storeys (`LEVER`, our reading) so the drawn pagoda sways as the
  sources say it does. Sways are drawn about twenty times a real pagoda's.
- `quake.rs`: the ground's motion is band-passed noise about 1 Hz as strong as the hand shakes. A quake's
  magnitude here grows with the energy the hand puts in (g² seconds): M 6.5 for a firm six seconds, two steps
  for each hundredfold (a real quake's energy grows about thirty-two times a step, so the real scale would need
  a thousandfold for two; ours is squashed so that M 9 is within an arm's reach). That bigger quakes last
  longer is real (they rupture longer faults); the numbers are ours.
- The pagoda comes down only when the joints are strained past what they hold (`BREAK`) for long enough: with
  the pillar and loose joints, a hand only shaking harder than about 2.3 g for seconds does it; without the
  pillar, or with rigid joints, a firm shake does. That a shake harder than any real quake would bring it
  down is the game's, not a source's. Japan's own quakes, left alone, shake the drawing gently and long (`HISTORIC`, well
  under what the joints hold): magnitude is the size of a quake, how hard it shakes one place is another
  thing (Japan measures that apart, as seismic intensity), so 1707's 8.6 stands and a violent 8.1 does not.
  The joints' strain is drawn twice: the bracket sets go red from the eaves' ends in as it nears what they
  hold (`WARN`), and the smoked drum's pen swings as wide as the strain, its red lines the limit.
- The eave bells: bronze wind bells (fūtaku) are hung "from eaves of temple towers or halls (esp. four
  corners)" (a dictionary entry found by search, https://kanji.jepang.org/en/kosakata/%E9%A2%A8%E9%90%B8, not
  fetched); whether Hōryū-ji's pagoda has them now is not in the pages above: drawn. The four sickles on the
  top roof are on the temple's page ("scythes attached to the uppermost roof"); their form is drawn.

## The look

**Katsudō Shashin** (maker unknown, Japan, about 1907). Wikipedia, "Katsudō Shashin"
(https://en.wikipedia.org/wiki/Katsud%C5%8D_Shashin), as read: a celluloid strip of 35 mm film (since shrunk to
33.5 mm); the frames were not photographed but "impressed onto film using a stencil", with a kappa-ban, "a
device for stenciling magic lantern slides"; red and black; fifty frames, three seconds at sixteen frames a
second; "The ends of the strip were fastened together for continuous viewing"; probably made for wealthy
owners of home projectors; dated 1905 to 1912 (Frederick Litten suggests about 1907); found in a Kyoto
family's collection by Natsuki Matsumoto (Osaka University of Arts), with three projectors, eleven films and
thirteen magic-lantern slides. It shows a boy writing 活動写真 and doffing his hat.

**Kappazuri** (合羽摺, the stencil printing it is named for). Japanese Wikipedia, "合羽摺"
(https://ja.wikipedia.org/wiki/合羽摺), as read in translation: each colour has its own stencil (型紙) of
waterproofed paper, laid on and the pigment brushed through; it arose in Kamigata (Osaka and Kyoto); its
faults: less fine detail than woodblock, uneven colour (色むら), an overprinted colour buries the one beneath,
pigment pools at the cut edges, and stencils lift, so pigment bleeds past the outline.

**As built.** Every frame (sixteen a second, `FRAMES`) two stencils are cut afresh in code (`cut.rs`,
`scene.rs`): shapes as a knife cuts them, round-ended slots and filled outlines, each frame's edges a little
different (the hand's slip), numerals with their stencil bridges. The red is brushed first and the black over
it, burying it; holes are cut clean through. `camera.wgsl` prints them on the clear film: the ink mottled along
the brush's strokes, pooled darker at the cut edges, a faint bleed outside, the red laid a little off the black
and differently each frame (a hand-laid stencil), the yellowed base, dust and a passing scratch, the frame
weaving in the gate and the home projector's lamp brighter in the middle, flickering slightly. Reduce Motion
holds the stencil, weave, dust and flicker still. Invented: the pagoda drawn as a cut-away with its middle bay
open so the pillar shows; the scale of magnitudes and the smoked drum (a seismograph's record scratched through
soot, as Meiji Japan's seismographs drew; no source for the drum's look is quoted here); the players' crests
(mon: a disc, a ring, a lozenge, three stars).

## The sound

Katsudō Shashin was silent, a loop for a home projector, so the sound is the projector's and the temple's
(`sound.rs`): the claw pulling the strip on at sixteen frames a second, its crank never quite steady (drawn:
no source for its projectors' sound); the ground's roar; the eave bells rung as each storey swings (four
inharmonic partials each, drawn); a storey knocking on the pillar as a hollow wooden tock. Wikipedia, "Mokugyo"
(https://en.wikipedia.org/wiki/Mokugyo): "a type of woodblock", "In Japan, wooden fish are called mokugyo",
"a muffled, but clear sound when struck". The great bell: Wikipedia, "Bonshō"
(https://en.wikipedia.org/wiki/Bonsh%C5%8D): "struck from the outside, using either a handheld mallet or a beam
suspended on ropes"; "a low rumble with a sorrowful air, rich in harmonics; it lasts for up to ten seconds";
"usually made from bronze". Its partials here, with pairs a hair apart to beat, are drawn. The small bowl bell
(rin) for each of Japan's quakes passed is drawn. Nothing is recorded; all is made from the simulation.
