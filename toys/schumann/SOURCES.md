# Schumann: sources

Every page below was fetched on December 3, 2026 before it was quoted. What the toy invents is said under each
heading.

## The real thing

**The flash rate.** Christian et al., "Global frequency and distribution of lightning as observed from space by
the Optical Transient Detector", *J. Geophys. Res.* 108 (2003), abstract at EarthRef
(https://earthref.org/ERR/74862/): "an average of 44 ± 5 lightning flashes (intracloud and cloud-to-ground
combined) occurring around the globe every second"; "lightning occurs mainly over land areas, with an average
land/ocean ratio of ~10:1"; "The Congo basin, which stands out year-round". The toy throws 44 a second, ten
times likelier over land than over sea (`sky.rs`).

**The hotspot.** NOAA Science On a Sphere, *Lightning Flash Rate* (https://sos.noaa.gov/catalog/datasets/lightning-flash-rate/):
"The location that receives the greatest number of flashes per year is near the small village of Kifuka" (OTD
1995–2000 with LIS 1998–2005). Wikipedia, *Kifuka* (https://en.wikipedia.org/wiki/Kifuka): "a village in South
Kivu, Democratic Republic of the Congo", at 2°46′S 27°44′E, about 158 flashes a square kilometre a year, and
since credited second to the Catatumbo (Lake Maracaibo) by Guinness and the finer LIS climatology. So `PLACE` is
(27.73, -2.77); the row's (27.2, -7.4) was some 500 km south of Kifuka.

**The hour.** Bürgesser, Castellano, Nicora & Ávila, "Diurnal cycle of lightning activity over continental
regions", ICAE 2014 (https://www.nssl.noaa.gov/users/mansell/icae2014/preprints/Burgesser_55.pdf), citing the
OTD/LIS climatology: "Over continental scale, a strong diurnal cycle was found with a peak in lightning activity
between 15:00 and 17:00 Local Time". And over South America: "in the area limited by [-25°; -40°] of latitude and
[-70°; -50°] of longitude, the time of maximum lightning activity was shifted to nocturnal hours, extending from
close to midnight to early morning hours. This behavior can be associated to the peak in MCSs in the morning hours
in the region." Over land the toy's storms are born most often near 16:00 local time, in that box near 02:00, and
never fall below about a fifth of their peak at any hour; over the sea the hour makes no difference.

**The cavity.** Simões, Pfaff & Freudenreich (NASA Goddard), "Observation of Schumann Resonances in the Earth's
Ionosphere" (https://ntrs.nasa.gov/api/citations/20120000051/downloads/20120000051.pdf): "The surface of the
Earth and the lower edge of the ionosphere define a cavity in which electromagnetic waves propagate. When the
cavity is excited by broadband electromagnetic sources, e.g., lightning, a resonant state can develop provided
the average equatorial circumference is approximately equal to an integral number of wavelengths"; "The average
measured frequencies of the five lowest eigenmodes are, approximately, 7.8, 14.3, 20.8, 27.3, and 33.8 Hz";
"The Q-factors for Schumann resonances are ~5". Lightning is "most frequent over continents, particularly at low
latitudes". The trace draws those five peaks at Q = 5 over the flashes' broadband floor.

**The day's swing.** Wikipedia, *Schumann resonances* (https://en.wikipedia.org/wiki/Schumann_resonances): the
field "shows three distinct maxima, associated with the three 'hot spots' of planetary lightning activity": "one
at 9 UT" (Southeast Asia), "one at 14 UT" (Africa), "one at 20 UT" (South America); Williams (1992), "The
Schumann resonance: A global tropical thermometer". The toy's world rate is summed from its own storms over the
land in the afternoon, so its swing through the day comes out of the same rule rather than a drawn curve.

**Night, tweeks and whistlers.** Wikipedia, *Radio atmospheric signal* (https://en.wikipedia.org/wiki/Radio_atmospheric_signal):
the D layer is "near 70 km altitude during day time conditions, and near 90 km height during the night";
"Sferics received from about 2,000 kilometres' distance or greater have their frequencies slightly offset in
time"; sferic energy leaking out of the waveguide "becomes dispersed by the near-Earth plasma, forming a whistler
signal". Sukhorukov, *Ann. Geophys.* 14 (1996) (https://angeo.copernicus.org/articles/14/33/1996/): tweeks
"propagated in the night-time Earth-ionosphere waveguide", dispersed "near the first few waveguide cut-off
frequencies", "fc1~1.6–1.9 kHz". Wikipedia, *Whistler (radio)* (https://en.wikipedia.org/wiki/Whistler_(radio)):
"a descending tone which can last for a few seconds", "1 kHz to 30 kHz", the waves "follow the lines of
geomagnetic field" to "the magnetic conjugate". The toy sends a tweek from a share of the night side's flashes
(not the near ones), and a whistler from some big flashes between 18° and 62° of latitude, likelier at night.

**Invented.** The ring's speed: a real pulse goes round in about 0.13 s (one turn at the speed of light), too
fast to see, so a ring here takes 3.6 s a turn and dies away in the same number of turns its Q of 5 gives
(e-folding in Q/π turns). The storms' number (90 at once; the real Earth has far more), their lives (one to
three hours of a day the toy runs in 60 seconds), the climatology's shape (a rain belt at 7°S for December, the
Congo, Kivu, Maracaibo, the Amazon, La Plata, Colombia, the Maritime Continent, northern Australia and the
South Pacific's convergence zone as Gaussian bumps, a reading of the shape of the LIS/OTD maps, not their
numbers; drawn so that every face of the Earth has storms), the share of flashes that are big (1.4%),
tweek and whistler odds, the mode amplitudes' ratios, the trace's scatter. The tweek's hops are drawn far higher
than 90 km so they show; the whistler's field line is a dipole on the spin axis (the real one is tilted); the
sun's declination is held at early December's -22°.

## The look

**Vector displays.** Wikipedia, *Vector monitor* (https://en.wikipedia.org/wiki/Vector_monitor): the beam
"follows an arbitrary path, tracing the connected sloped lines" and "skips over dark areas of the image without
visiting their points"; displays needed "constant refreshing 30-40 times per second to show a stable image", and
too much content causes "refresh flicker". Jed Margolin, *The Secret Life of Vector Generators*
(https://jmargolin.com/vgens/vgens.htm): Atari's vector generators drove the beam by counters and integrators;
"Vector 2 will have its energy distributed over twice the distance as Vector 1, and will appear dimmer";
"Tempest came out in October 1981 and added color". MAME issue 399 (https://github.com/mamedev/mame/issues/399):
"vector monitors did not have a refresh rate, per se"; the beam "could be allowed to linger on a given point,
increasing the intensity of the point by exciting the phosphors"; "points naturally appear brighter than lines
on the vector display". ZKM, *Asteroids* (https://zkm.de/en/asteroids): "A cathode ray »draws« like a pen the
glowing elements directly on the fluorescing surface of the display." Wikipedia, *Vectrex*
(https://en.wikipedia.org/wiki/Vectrex): an "all-analog" vector generator, two integrators, X and Y; its
games' "color overlay sheets to compensate for the limitations of the screen".

So the picture is a display list (`scene.rs`), drawn by a beam (`beam.rs`) that writes at a fixed speed and
settles at each segment, onto a phosphor that keeps light and fades. A longer list takes the beam longer: every
line is refreshed less often, so it dims, and past a frame's length lines are missed one frame and caught the
next, so it flickers, as the real ones did. A held point (a flash's foot, a whistler's head) burns brighter.

**The colours.** I Saw the TV Glow (Jane Schoenbrun, A24, 2024; https://en.wikipedia.org/wiki/I_Saw_the_TV_Glow).
Tempest's colour tube is the attested reason a vector picture can have colour; the pink, blue and violet are
the film's, as the rejected TV Glow shell round drew them, not anything Atari shipped.

**Invented.** The beam's writing speed (2.4 million points a second) and settling time (1 µs), the phosphor's
persistence (1/e in 70 ms; early monochrome tubes were green P31, which this is not), the halo the face throws,
the glass's colour.

## The sound

**Natural radio.** Stephen P. McGreevy, *Welcome to the Realm of Natural Radio*, University of Iowa archive
(https://space.physics.uiowa.edu/plasma-wave/mcgreevy/natradio.htm): "audio-frequency radio signals of Earth
in the approximately 200 Hz to beyond 10,000 Hz (10 kHz) spectrum", which "must be converted directly to sound
frequencies so we can listen to them"; "sferics (lightning-stroke static)". His recordings
(https://space.physics.uiowa.edu/plasma-wave/mcgreevy), 1991–2000, include "Whistlers & Tweeks (01 April
1994)". So the toy's sound is a receiver of that band: a click for every flash in the world (nearer louder and
brighter), a tweek ringing onto 1.6–1.9 kHz for the night's far flashes, a whistler falling from 7.5 kHz by
the dispersion law f = (D / t)² (D 42–70), each from the sim's own events.

**The cavity, pitched up.** The same clicks rung through five resonators at the Schumann modes, sixteen times
higher (4 octaves: 125 to 541 Hz) at their real Q of 5. Invented: the pitching up (the real hum is below
hearing), the mix.

**The tube.** Wikipedia, *Vectrex*: early units made a "very audible 'buzzing'" from the speaker that reacted to
on-screen graphics, from grounding problems fixed later. The toy keeps a quiet buzz at its display's refresh
rate, lower and rougher as the list grows. Invented: its level and tone.
