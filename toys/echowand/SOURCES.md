# The Echowand: sources

The Echowand on the Königssee, Schönau am Königssee, Berchtesgaden, Bavaria (the boat's stop 47.5757 N,
12.9906 E; the bare rock on the west shore 47.5757 N, 12.9862 E). Every page below was fetched on December 28–29,
2026; quotations are verbatim. What is drawn or invented rather than measured is said under each heading.

## The real thing

**The echo and the horn.** German Wikipedia, "Königssee" (https://de.wikipedia.org/wiki/K%C3%B6nigssee):
"Auf etwa halber Fahrtstrecke nach St. Bartholomä wird den Gästen mit einem Flügelhorn oder einer Trompete"
the echo shown; the echo at the Echowand is usually single and only rarely double; earlier a black-powder
Böller fired from the boat drew up to seven repetitions, and carrying black powder is now banned. The first
electric boat entered service in July 1909. The lake: 603.3 m above sea level, 7.195 km long, up to 1.225 km
wide, 190 m deep.

The boats' operator, Bayerische Seenschifffahrt (https://www.seenschifffahrt.de/de/koenigssee/): "Das
weltberühmte Echo vom Königssee!" and "Mit seiner Trompete lockt es der Bootsführer aus der steilen
Felswand." Boats run to Salet from late April to mid-October, and to St. Bartholomä in winter too.

**Where the wall is, and how far.** From OpenStreetMap (© OpenStreetMap contributors, ODbL), fetched through
the OSM API's map call for the box 12.970–13.005 E, 47.560–47.590 N: the lake (relation 56916), the ferry route
Seelände–St. Bartholomä–Salet (relation 444158), and every `natural=cliff` and `natural=bare_rock` way. The
point the trip-planning pages put the Echowand at (wanderlog's map, centred on 47.5765 N, 12.9869 E) is the
bare rock on the west shore. `tools/toys/echowand/lake.py` takes the route's point abreast of it as the
boat's stop, cuts the whole shore into 10 m pieces, and sums each piece's return to the boat (rock 0.85,
wooded shore 0.12, a broad cos⁴ scattering lobe, spreading out and back, only pieces seen over open water).
The strongest return, the bare rock, is 293.8 m off: 1.713 s at 343 m/s. Everything else is 37 to 46 dB
fainter (the Brentenwand to the south-west after 5.8–7.1 s; the sound crossing the lake twice): one echo,
rarely two, as the lake's page says.

**The speed of sound and the air.** 343 m/s, dry air at 20 °C. The air's absorption is ISO 9613-1's at 20 °C
and 70% relative humidity, by octave (0.34, 1.13, 2.80, 4.98, 9.02, 22.9, 76.6 dB/km from 125 Hz to 8 kHz);
each return's one-pole corner sits where its path loses 3 dB. (These are the standard's table values as
widely reproduced; the standard itself is not free to fetch.)

Drawn: the wall seen face on (it is, from the stop: the strongest return is its normal); the boat still on
the water while the horn is played; the echo's level against the horn's (see The sound).

## The instrument

**The flugelhorn.** English Wikipedia, "Flugelhorn" (https://en.wikipedia.org/wiki/Flugelhorn): "The modern
flugelhorn is usually pitched in 4½-foot (4½′) B♭, like most trumpets and cornets, with three piston
valves", "with the wider conical bore of a bugle", "The timbre of the flugelhorn is softer than the trumpet
or cornet", "Developed in Germany in the late 18th century from earlier traditional signal instruments."

**How it is played here.** A bugler's way: the open horn's natural partials chosen by the lips alone (B♭3, F4,
B♭4, D5, F5, B♭5, the 2nd to 6th and the 8th; the 7th left out as buglers leave it, flat of the scale). Every
one is a note of the B-flat major chord, so a canon with your own echo can only make the chord: a beginner's
finger cannot sound wrong, and skill is in the rhythm, playing in the wall's gaps and against its answer.
The valves are not used (drawn: a boatman's echo call uses them).

**The model.** The lips as a mass on a spring blown outward, the flow through them by Bernoulli's law, the
bore a travelling wave reflected at the bell: Seiji Adachi and Masa-aki Sato, "Brass sound simulation with a
lip vibration model having two degrees of freedom", ASA 128th meeting, Austin, 1994
(https://auditory.org/asamtgs/asa94aus/4aMUa/4aMUa2.html), who find the outward-striking motion at the lowest
played mode, shifting at the higher ones; and their JASA paper of 1996, "Trumpet sound simulation using a
two-dimensional lip vibration model". This toy's lips move in one dimension only, set just under the partial
(lips that blow outward play above their own resonance); the bore is a single lossy delay with a lowpass
reflection at the bell, its resonances exactly harmonic (a real bore's are near-harmonic because of the bell
and mouthpiece). Tuned within 5 cents at 44.1 and 48 kHz (`horn.rs`'s tests). A tongued start seeds the bore
with the note, as the tongue's release does, so it speaks within 12 ms.

**The call.** The boatman's own four phrases (`play.rs`) are made for the toy in the manner of an echo
call (open notes, a phrase, a rest for the wall): not a transcription of any boatman's tune.

## The look

**Die sieben Raben** (The Seven Ravens), Ferdinand, Hermann and Paul Diehl, Gebrüder Diehl-Filmproduktion,
Gräfelfing near Munich, premiered in Berlin on December 2, 1937; puppets after drawings by Moritz von
Schwind; camera Alfons Lusteck; music Walter Pepper (filmportal.de; English Wikipedia, "The Seven Ravens (1937
film)": "a German stop motion-animated fairy tale film directed by the Diehl brothers").

filmportal.de, Ferdinand Diehl (https://www.filmportal.de/en/node/265421): they "bought an Ernemann camera,
converted it to single-frame operation and built their own animation table"; earlier "most animated puppets
had immobile faces and rigid limbs", while theirs had "an elaborate metal skeleton with ball joints and
movable limbs" and "interchangeable facial expressions (especially for the mouth parts)"; for Hase und Igel
(1938) "the brothers' mother sewed the costumes" and "Hermann Diehl designed the hedgehog puppet using real
hedgehog hair"; the studio was "a storage room of just 32 square metres." Paul Diehl's page
(https://www.filmportal.de/en/node/529533): Hermann made the puppets, Ferdinand directed and animated.

**As built.** A set built once and photographed a frame at a time:
- the flats (`flats.wgsl`), made once per screen shape and never touched again, as a set is: a painted
  backdrop of sky and a far peak; the Echowand as a carved, plastered relief flat lit by a studio lamp from
  the upper left; a forest of small bristle firs packed round it; cotton wool along the waterline for the mist;
  drawn at half size, because the lens is focused on the puppet;
- each exposure (`set.wgsl`), twelve a second, each shown for two frames of 24: the lake a sheet of black
  glass mirroring the flats; the boat's varnished rail; the boatman, a puppet on a ball-jointed skeleton
  (head, hands and nose carved wood with its grain, jacket of felt, moustache and the chamois brush on his hat
  real hair, a turned brass horn), posed anew every exposure, every joint a hair off where it was (the
  animator's hand), his cheek one of the replacement mouths, the puffed one while he blows;
- the camera and the print (`camera.wgsl`): each exposure's lamp a touch brighter or darker than the last,
  the film's weave in the gate, black-and-white negative grain new in every frame, white dust off the
  negative, a scratch now and then, the projector's fall-off.

Invented: the sound shown on the water (each front a silver wire laid on the glass, a new bend every
exposure, going out at the speed of sound and coming back as from the wall's mirror image) and the rock
catching the sound where a front strikes it. The film never showed sound. The boatman, his hat and the boat
are made for the toy, not copied from any Diehl puppet.

## The sound

Every sound is made in code (`horn.rs`, `sound.rs`); nothing is recorded or borrowed.

- **The horn** is the model above, darkened by the wide bell (a two-pole lowpass whose corner rises with the
  breath), with breath noise and a little vibrato coming in on a held note. One horn: the newest finger plays,
  and lifting it slurs back to a finger still held.
- **The echo** is the shore: each of `lake.rs`'s taps at its delay, smeared over 17 ms by the rough rock, through
  its own air (above), from its bearing seen from the boat. Its level is drawn: a real echo from 294 m reaches
  the player some 40 dB under his horn, heard because the lake is so quiet; here it is 6 dB under before the
  air and the rock take their share, so a phone's speaker carries it.
- **The valley** is a four-line feedback delay network (89 to 167 ms, 2.6 s to -60 dB, the top taken off each
  pass), fed lightly by the horn and the echo: the steep sides' long, soft reverberation (drawn).
- **The water** slaps the hollow wooden hull every one to three seconds (noise through a band round 420 Hz).
- **The period voice**: the whole as a 1937 German sound film carried it, on a variable-density optical track:
  about 60 Hz to 6.5 kHz, a gentle shoulder that never clips, and the track's faint pink ground noise.
  Attested: German features of 1937 were sound films on optical tracks; the band and noise are this toy's
  reading of that era's tracks, not a measured Klangfilm response.

Switches: "The wall answers" (off: the rock is gone, nothing comes back, and nothing comes back on the water
either); "Sound takes time" (off: sound as if infinitely fast, the answer lands on the note itself and the
fronts are everywhere at once); "The air softens it" (off: the answer comes back as bright as it left, and its
fronts on the water as sharp).
