# The Albuquerque Box: sources

A working title. Balloon Fiesta Park, Albuquerque, New Mexico, on an October dawn, seen from the side,
looking east to the Sandia Mountains: north is to the left, south to the right. Nothing is loaded: the
valley, the balloons, the pole and the sound are made by code.

## The real thing

**The box.** Physics Today, "Ballooning in Albuquerque: What's so special?"
(https://physicstoday.aip.org/quick-study/ballooning-in-albuquerque-whats-so-special), read Dec 28, 2026,
in the fetch's paraphrase: on clear, calm nights air near the ground cools and sinks toward the Rio
Grande, a northerly drainage wind, "usually no faster than about 16 km/h"; the cold layer is capped by a
temperature inversion from as shallow as 3 m to as deep as 150 m; above it the large-scale wind blows south
to north; pilots take off, use the low wind to move south, climb, and use the upper wind to come back north;
after sunrise thermals break up the inversion, and by late morning the box is gone. It is commonest in
autumn. Near the ground the air may be calm; a few metres up the drainage wind takes the balloon. Fox
Weather (https://www.foxweather.com/learn/albuquerque-box-weather-phenomenon-responsible-for-helping-citys-balloon-fest)
gives the National Weather Service's name, "drainage wind", generally a north wind under 10 mph at the
park: "the ideal box has a north wind at the surface and a south wind above it".

A balloon has no steering: a pilot heats the air in the envelope with the burner to climb and spills it
through the vent (or lets it cool) to sink, and goes wherever the wind at that height goes. Hot air takes
time to lift it: lift does not start the moment the burner fires (the EAA's "Low and Slow",
https://inspire.eaa.org/2024/07/17/low-and-slow/, in a search's summary: the lag has to be part of the
pilot's planning; a pilot's account gives about eight seconds for the heat to reach the crown). The FAA's
Balloon Flying Handbook (chapter 7, refused to the fetch; in a search's summary) gives a standard burn of
four seconds, one every 25 to 40 seconds to hold level flight.

**The key grab.** The Balloon Fiesta's 2022 programme
(https://balloonfiesta.relayto.com/e/2022-balloon-fiesta-program-xuhn46cady6jo/Jw2XKQYK234), its
timeline under 1978: "The Balloon Fiesta holds Albuquerque's first Key Grab - now the Ring Toss - event
(nobody won the car)", "where balloonists fly by a pole and snatch the keys from the top to win a
vehicle". Wikipedia's article on the Fiesta (https://en.wikipedia.org/wiki/Albuquerque_International_Balloon_Fiesta):
"it's not uncommon to see the same balloon make 5 or 6 passes at the targets" using the box; the mass
ascension, where "all participating balloons launch in two waves, filling the sky with hundreds of balloons
at once", the first wave "typically begins at around 7 am"; "a nine-day event occurring in the first full
week of October"; it began in 1972. The Fiesta's own site (https://www.balloonfiesta.com/) gives the 2027
dates, October 2 to 10.

**What is drawn, not measured.** The box is drawn smaller and faster so a morning fits in under a minute:
the inversion at 36 m, the low wind 3.5 m/s and the upper 3.8 m/s (both under the 16 km/h the sources give),
the balloon answering a burn in about three seconds rather than the real tens (the lag kept, shortened).
The pole's height (24 m), the arm the key hangs from, the key itself (drawn 8 m long, so it can be seen
from across the field), the reach of a hand over the basket's rim and the haze that sits under the
inversion with a darker lid where it flattens are drawn. The air's streaks, each with a head the way it goes,
are a drawing of the wind, not something seen in the sky; the flags on the field stream south in the
drainage wind at the ground, as the Fox Weather page's "north wind at the surface" has it. Each round's
flight starts on a tether just off the field north of the pole, filled while the last one drifts off (the
rules today ask pilots to launch a mile or more away: here the launch is brought close so a round is short);
let go and left alone, its air cools and it sets down in the grass short of the pole. The dotted line ahead
of the basket is the pilot's reading of where the burner or the vent will take it, as pilots read the
balloon's coming climb before it shows: drawn, not something seen. A pilot who takes the key gives three
blasts of the burner and the crowd cheers (drawn). The sun coming up over the Sandias is the round's clock,
its path dotted and barred where it clears the crest: after it, the box's two winds are mixed away (the
real box lasts hours). A key taken leaves a small sun in the taker's colour as high as the sun was then.

## The look: John and Faith Hubley's Moonbird (1959)

Drawn in the manner of *Moonbird*, John and Faith Hubley's short, made in New York (Storyboard Inc.) and
the first independent short to win the Academy Award for animation (Wikipedia,
https://en.wikipedia.org/wiki/Moonbird: animation by Robert Cannon and Ed Smith; "the Hubleys secretly
recorded the boys sharing an imaginary adventure"). Skwigly's "100 Greatest Animated Shorts"
(https://www.skwigly.co.uk/100-greatest-animated-shorts-moonbird-john-faith-hubley/): "The Hubleys used
experimental methods such as double exposures to overlay images", "filming artwork half-exposed to make it
semi transparent", "coloring the image with wax crayon and black ink", "which resulted in the ink resisting
the wax to give a wild, loose feel". ITVS on *Independent Spirits: The Faith and John Hubley Story*
(https://itvs.org/films/independent-spirits/): their films' "blend of watercolor, wax crayons, multiple
exposures, and lighting from beneath the camera". The Criterion Channel's collection
(https://www.criterionchannel.com/six-films-by-faith-and-john-hubley) on their hand-drawn and hand-painted
films, drawing on jazz and abstract expressionism.

As built (`paper.rs`, `paper.wgsl`): every frame is painted on two sheets for each of two exposures. The
wax sheet holds each crayon stroke and how hard it was pressed; the wash sheet each shape's watercolour.
The paper pass lays them down as the process does: the wash multiplies the paper, pooling darker at its
edges and granulating; before dawn a black-blue ink lies over the top of the sky, and the wax resists it,
so the white crayon stars stay bright; the crayon catches only the tooth of the paper, broken where it was
pressed lightly. The far sky (the mountains, the other balloons, half-exposed toward the air's colour) and
the near cel (the field, the pole, the tracks, your balloon) are two exposures, one laid over the other.
The burners' light is added last, as the lit-from-beneath cels glowed. Every line wobbles and the tooth
moves twelve times a second, each frame a new drawing (on twos at 24). Invented: the palette, the
balloons, the shapes; no frame of the original is copied or bundled.

## The sound

The Hubleys' films were scored by improvising jazz musicians and voices taped live: *The Hole* (1962),
"improvised dialogue from Dizzy Gillespie and George Mathews" (Wikipedia,
https://en.wikipedia.org/wiki/The_Hole_(1962_film)), Academy Award 1963; *Date with Dizzy* with Gillespie's
bebop (the Criterion Channel's collection above); *Moonbird*'s track the children's own taped play.

As built (`sound.rs`): a small group on tape of the late 1950s, made live from the flight: a bass walks the
F mixolydian scale on a swung 116 to the minute, up while the balloon climbs, down while it sinks, round
about while it holds level; brushes on two and four; a vibraphone (two FM operators, its motor's
tremolo) strikes a note as the basket passes the pole, the higher the nearer the key, a run up when the
key is taken, a fifth and an octave as the basket crosses the inversion into the other wind, two notes
as a morning begins; the crowd's cheer for a key taken is noise in two voice bands with a syllable's flutter. Over it the toy's own instrument, the burner: noise through a
band-pass and a low rumble, flickering, which comes at once with a touch or a tilt and dies in a fifth of
a second; the others' burners far off and low; the vent a soft hiss. The tape: a little hiss, the top rolled
off at 7.5 kHz, a soft saturation. Attested: the jazz and the instruments of the Hubleys' scores; drawn:
every note and the burner's model.

## Words

The narrator's lines are in `src/words.rs`; every fact they state is above.
