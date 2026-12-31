# Beavers: sources

Every page below was fetched on December 28, 2026 before it was quoted. What the toy invents is said under each
heading.

## The real thing

**What sets them building.** Żurowski, "Building activity of beavers", *Acta Theriologica* 37 (1992) 403–411
(https://rcin.org.pl//Content/11814/PDF/BI002_2613_Cz-40-2_Acta-T37-nr38-403-411_o.pdf), on reintroduced
European beavers in two Polish lakelands: "beavers built dams preferably in places where the sound of water
flowing over an obstruction can be heard, and audible stimuli are considered an important factor in triggering
the impulse to build a dam. Wilsson (1971)"; and, of another author's work, building activity "is determined by
season (highest in autumn)". Mental Floss, "The Sound of Running Water Puts Beavers in the Mood to Build" (2015,
https://www.mentalfloss.com/animals/sound-running-water-puts-beavers-mood-build), on Lars Wilsson's
experiments: the beavers in still water made "no attempts to build. It was only when Wilsson played them the
sounds of running water through a speaker that their instincts kicked in. Suddenly the beavers were compelled to
start building over the speaker". So the toy's beavers go to the loudest leak they can hear (`beaver.rs`), and a
leak under the tailwater makes no sound (`sim.rs`: loudness is the flow times its fall in air), so they never
find it. That is the game: you hear and see what they can't.

**Why a pond, and why before the ice.** US National Park Service, Gates of the Arctic, *Nature's Engineer*
(https://www.nps.gov/gaar/learn/nature/beaver-natures-engineer.htm): "A beaver's survival depends on having water deep
enough so it doesn't freeze to the bottom in winter"; dams "are made of branches stuck down into the stream bed
and then built up with a thick mortar of mud, gravel and interwoven branches"; "There are usually two underwater
tunnels into the lodge". The goal is the lodge's door under water when the ice closes; a go is lost when the ice
closes over a dry door, or when a spate tears a breach.

**The place.** Wikipedia, *Biebrza National Park* (https://en.wikipedia.org/wiki/Biebrza_National_Park): at
53.4666°N 22.6613°E, the park protects fens with "mammals such as elk and beaver"; its headquarters are "in the
village of Osowiec-Twierdza, within the grounds of the historic Osowiec Fortress". Żurowski & Kasperczyk, "Characteristics
of a European beaver population in the Suwałki Lakeland", *Acta Theriologica* 31 (1986) 311–325
(https://rcin.org.pl/ibs//Content/11177/PDF/BI002_2613_Cz-40-2_Acta-T31-nr24-312-325_o.pdf): "In 1949, after an introduction of several
beaver pairs from Woronezh to old canals of the fortress Osowiec, a beaver population on the river Biebrza was
established (Dehnel, 1958)", and elsewhere in the same paper "introduced in old canals of the fortress Osowiec in
1948". Hence 1948–49 on the place's card.

**What is simplified.** The dam is a grid of nine rows of 16 cm across a valley of nine to fifteen 40 cm
columns; each cell is open, bare sticks, or mudded. Water through a cell follows Torricelli (flow as the root of
the head above it, sliced in four), scaled by how open it is; the pond's area grows with its depth, so each
centimetre takes longer. A cell with water pouring over it at speed erodes, a stick at a time, and a column torn
down while the pond stands well above it is a breach. The freeze is a clock, not weather: ice creeps from both
banks over a go's 80–94 seconds, and the falling alder leaves count the autumn down. A beaver's trip (fetch, carry,
dive and work) takes seconds, not the hours it would. The valley, the alders and the stone are drawn, not
surveyed. The lodge, its door and the pond's far reach are drawn more than twice as tall as they are
(`Go::lifted`), so that the waterline climbing the door can be seen at a phone's size; the beavers are cut
out half again larger than life. The lodge grows with the pond so that it always stands out of the water.

## The look

**The trick table.** Tate, *Franciszka and Stefan Themerson* display
(https://www.tate.org.uk/visit/tate-modern/display/franciszka-and-stefan-themerson): "They made use of
camera-less photography using a construction which Stefan described as the 'trick table'. This construction had a
flat horizontal area that consisted of a sheet of glass covered with tracing paper. Stefan would be lying
underneath with his camera pointing upwards, while Franciszka moved the objects and lights above. Stefan called
their films 'photograms in motion'." Monoskop, *Franciszka and Stefan Themerson*
(https://monoskop.org/Franciszka_Themerson): for *Apteka* (1930) they "constructed a special animation stand that
consisted of a glass plate covered with translucent paper and a camera beneath it with its lens pointing upwards.
Small objects were placed on the glass. By lighting them from above, changing their position, and shooting frame
by frame, they achieved interesting, nearly abstract moving patterns"; their films include "'Europa' (1931–1932)"
and "'Zwarcie' [Short Circuit] (1935)", "most of them are lost now". Wikipedia, *Europa (1931 film)*
(https://en.wikipedia.org/wiki/Europa_(1931_film)): "a 12-minute anti-fascist film made in 1931 in Warsaw", "It
uses collages and photograms", rediscovered in the Bundesarchiv in 2019.

How the toy does it the long way (`table.rs`, `camera.wgsl`): every thing is drawn as how much of the lamp's light
it stops on the paper, never as a colour. Its lift above the paper sets how soft its shadow is and how far the
lamp throws it, so a beaver diving goes soft and pale as it sinks away from the glass and the twigs lying on the
paper are sharp. Water gathers light, as a glass dish of it would, into caustics. The camera underneath sees the
paper's fibres, the lamp's pool, an exposure that wavers frame to frame and fades between goes; the print adds
1930's grain, dust, a scratch and the vignette. Things are moved by hand between exposures, so the picture changes
twelve times a second, each time a little off where it was.

**What is invented.** The Themersons' tables were abstract or collage; a beaver pond on one is ours. No frame of
*Europa* or *Short Circuit* is copied.

## The sound

Muras, "Kadry muzyką opatrzone. O krótkiej współpracy Witolda Lutosławskiego z filmowcami", *Kwartalnik Młodych
Muzykologów UJ* 28 (2016) 5–31
(https://ejournals.eu/czasopismo/kmmuj/artykul/kadry-muzyka-opatrzone-o-krotkiej-wspolpracy-witolda-lutoslawskiego-z-filmowcami),
in Polish: for *Zwarcie* (1935) the Themersons worked with Lutosławski directly; the film was "abstrakcyjną
„symfonię ruchu i światła”" (an abstract "symphony of movement and light"); "Lutosławski komponował kilkuminutowe
fragmenty przeznaczone na orkiestrę, następnie robił z nich wyciąg fortepianowy" (he composed fragments for
orchestra, then made piano reductions of them), and the Themersons designed the movement to them; a catalogue is
quoted, "każda nuta zyskała swój ekwiwalent w ilości klatek" (each note gained its equivalent in frames). The film
"nie przetrwał okresu wojennego" (did not survive the war). So the music itself is unknown, and the toy does not
pretend to it: it plays a piano, as that score reached the Themersons, on a mono optical track of the time
(narrow band, hiss, crackle, a soft limit), and the notes come from the stream: one step up a Lydian scale on D
(our choice, unattested) for each 6 cm the pond rises, and a chord when the door goes under.

The leaks are bubbles. Wikipedia, *Minnaert resonance* (https://en.wikipedia.org/wiki/Minnaert_resonance): "For
a single bubble in water at standard pressure" the frequency times the radius is about 3.26 m/s. Each leak
releases bubbles at a rate set by how loud it is, their radius by its flow, so a wide gap gurgles low and a
thin seep ticks high; a leak under the tailwater makes none. Water over the crest is a rush of filtered pink noise,
the stream coming in a far babble. A stick knocks, mud squelches, a diving beaver splashes, a tail slaps the water
(the alarm), ice rings like thin glass, and a torn stick tumbles. When the ice shuts over the pond it booms an