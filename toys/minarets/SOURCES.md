# The Shaking Minarets: sources

Monar Jonban (Menar Jonban, "the shaking minarets"), the tomb of Amu Abdollah Soqla west of Isfahan, Iran
(32.656 N, 51.596 E). Every page below was fetched on November 30, 2026; quotations are verbatim. What is
drawn or invented rather than measured is said under each heading.

## The real thing

**The towers' dynamics.** N. Hosseinzadeh (International Institute of Earthquake Engineering and Seismology,
Tehran) and M. Hosseinzadeh, "On the Vibration Mechanism of Historical Menar-Jonban Monument in Iran", 15th
World Conference on Earthquake Engineering, Lisbon, 2012, paper 2856
(https://www.iitk.ac.in/nicee/wcee/article/WCEE2012_2856.pdf, the NICEE archive of WCEE proceedings at IIT
Kanpur). Forced and free vibration tests with eight accelerometers on the towers and roof:

- "Two circular masonry brick towers (with 7.5m in height) are located on top of the roof by a distance of 9.2 m
  from each other." "The outside diameter of these towers is 1.4m at the bottom and 0.9m at the top and the brick
  wall thickness is 0.2m." "Two horizontal wooden belts located at top and bottom levels of towers."
- "The natural frequency of the first vibration mode of the Menar-Jonban system is about 2Hz. ... A person at the
  top of one tower can vibrate it up to 10cm (± 5cm) in amplitude only by producing harmonic forces at the
  resonance frequency."
- "the damping ratio of the system in natural frequency is about 5%. Therefore, a complete vibration transmission
  between two towers is impossible."
- "the maximum top displacement of the right tower (free standing tower) is about 35% of the left one and vise
  versa." "the dominant free vibration frequency of the left tower is about 4% greater than the right tower."
- "about %80 of the top lateral displacements of both towers are resulted from the bending deformations at the
  roof while the remaining %20 is resulted from the lateral deformations of the towers."
- "the natural free vibration frequency of the towers is about 10% greater than the natural forced vibration
  frequency. This may be resulted from the nonlinear behavior of the masonry materials, and also large
  deformations of the excited tower (P-Δ effects)."
- On the model: "two similar pendulums ... tied together by a horizontal wire ... by shaking one of them, the
  second one will start to vibrate automatically ... Such a phenomenon will not occur in the case of different
  pendulums".
- The force: "by assuming the amplitude of the induced harmonic force (by a person) equal to 50kg, the equalent
  static force at the top of the tower will be 500kg (or 5KN)"; the U-frame model deflects "4.93 cm" under it.

`towers.rs` is that model: each tower top one damped oscillator (2.1 Hz free, ζ = 5%, the left 4% stiffer),
joined by the roof's coupling, set so a tower driven at resonance carries about 35% of its sway to the other
(its test checks 20–50%); k ≈ 1e5 N/m from the 5 kN / 5 cm figures, so the 500 N caretaker gives about the
measured ±5 cm. Sways past 5 cm soften the tower a little (the free/forced difference), which detunes it from
its twin. Invented: the caretaker's routine (9 s of shaking, 5 s of rest; he pushes with the tower's motion, as
a person feeling for its resonance does), the rubbing that stops a wild sway past 8 cm, and the bell's
pendulum (12 cm cord, its clapper at 0.16 rad). Also invented, for the toy: a finger is stronger than any
person (a held top follows the hand, about 40 ms behind; a tap is a shove worth 0.35 m/s at the top, so taps in
time take a tower past the caretaker's 5 cm and taps against its swing stop it), and the caretaker stands back
while a finger holds his tower.

**Drawn larger than life.** A 5 cm sway on a 7.5 m tower is a third of a degree: on a phone, a pixel or two. The
sway is drawn fourteen times larger (`scene::SWAY_DRAWN`), so it reads across a room. The paper puts 80% of the
sway in the roof bending under each tower, so a tower nearly rocks whole about its foot; drawn that way, it
looked like cardboard prying off the roof, so each is drawn instead as a column bending from a fixed foot (a
cantilever's curve), which is how a reader expects a tower to sway. The building is drawn as if seen a little
from the side (`scene::VIEW`, its width foreshortened to two thirds), so the towers, 9.2 m apart, stand closer
on a phone and can be drawn larger. The lanterns are drawn about half again larger than they are, so the caretaker in one
can be seen as a man.

**The pigeons.** Invented, as a small surprise: seven pigeons sit on the parapet and go up when a tower sways
harder than the caretaker makes it, wheel round the sky and come back. Isfahan is a city of pigeons (its
old pigeon towers are well known); no source here says any roost on this monument.

**The monument.** Wikipedia, "Monar Jonban" (https://en.wikipedia.org/wiki/Monar_Jonban): "both shake and sway
when one of them is shaken"; the minarets are "accessible via a staircase, which is no longer permitted and only
the caretaker can access it for shaking them"; the public "can witness it at certain times". The façade's form
(the deep pointed iwan, the blind arches either side, the drums with their doors, the lattice of tiles, the
timber beams standing out of the towers, the open lanterns, the pines) is drawn from the paper's own photographs
(its figures 2 and 3).

**The facts in the brief, checked.** The tomb is Ilkhanid ("The iwan and porch were erected in the 14th century,
(shortly after 1316) to cover the grave of Amu Abdollah Soqla, a hermit. The minarets are of a later, perhaps
Safavid period": G. Aminoltejari and A. H. Rezaei, University of British Columbia,
https://blogs.ubc.ca/parsia/files/2009/03/chehel-sotoun-and-monar-jonban.pdf; Wikipedia agrees the minarets
show "Safavid influence"). So the brief's "Ilkhanid, with two minarets" is right for the tomb and likely not
for the minarets. "Exchanging their energy back and forth" is the idealised pendulums; the measured towers,
with 5% damping and 4% apart, pass about a third of the sway, and the swing dies within seconds once the
shaking stops (switch "Brick damps it" off to see the ideal). The bell: a search summary of a Tehran Times
visitor's account (https://www.tehrantimes.com/, which could not be fetched from here) says the caretaker's
shake "causes a little bell on the other minaret to tinkle"; no other source mentions it, so the bell is kept
but is the least attested thing here. Tehran Times and Lonely Planet's listing (search summaries) give five
demonstrations a day.

## The look

Esfandiar Ahmadieh's *Molla Nasreddin* (Tehran, 1957), Iran's first animated film.

- Maryam Ghorbankarimi, "The Key Frames: Milestones in the Institutional History of Animation in Iran", in
  Stefanie Van de Peer (ed.), *Animation in the Middle East* (I.B. Tauris, 2017), pp. 51–68 (the University of St
  Andrews' record:
  https://research-portal.st-andrews.ac.uk/en/publications/the-key-frames-milestones-in-the-institutional-history-of-animati/):
  "Esfandiar Ahmadieh (1929–2012), the pioneer of Iranian animation, reinvented the animation process using a
  16mm Bolex camera to animate his drawings. Ahmadieh was a professional painter and a follower of the Kamal
  Al-Molk school of art: 'The culmination of a trend towards the adaptation of a European naturalistic style in
  Persian art'"; "On white paper Ahmadieh had drawn a few images of the thirteenth century Muslim cleric Molla
  Nasreddin riding his donkey, which he shot consecutively with the semi-professional Cine-Kodak Special 16mm
  camera." The Ministry "set up its own animation department in 1959", after "the return of director/producer
  Parviz Osanlu from two years of animation training in America"; "Nosratollah Karimi, who had studied puppet
  animation in Czechoslovakia, and the caricaturist Jafar Tejaratchi joined the department."
- Sam Izadi, "Unsuccessful Efforts: Historical Assessment of Iranian Animation", *Cinema Iranica*
  (https://cinema.iranicaonline.org/article/unsuccessful-efforts-historical-assessment-of-iranian-animation-2-2/):
  "Animation production in Iran began with the establishment of a department in the Office of Fine Arts (later
  the Ministry of Culture and Arts) in 1956. This department, which began with a team of only five staff",
  making films "primarily based on trial and error"; *Mullā Nasr-al-Dīn* (1957), *Qamar-i Masnūʿī* (1962),
  *Mūsh va Gurbah* and *Urdak-i Jasūr* (1963), "all four by Isfandiyār Ahmadīyah". The same article ties UPA's
  influence ("simple, bold designs and limited animation techniques") to Zarrinkelk and Sadeghi, Kanoon's
  artists, not to the Ministry's unit.
- The Cine-Kodak Special: the Science Museum Group's Special II
  (https://collection.sciencemuseumgroup.org.uk/objects/co18543/cine-kodak-special-ii-16mm-camera): "Cine-Kodak
  Special II camera for 16mm. film, with double lens turret ... made by Eastman Kodak Co., Rochester, New York,
  USA ... model intoduced in 1933." Its single-frame release and frame counter are from a search summary of the
  George Eastman Museum's record (https://collections.eastman.org/objects/52726/cinekodak-special, which refused
  the fetch): "a spring motor operated motion picture camera ... a frame counter ... a single frame button".

**The brief's style, corrected.** The brief asked for the Ministry unit drawn "to UPA's limited animation: flat
colour, few drawings, held cels, designed backgrounds". I could not document that from any fetchable source: no
source says the 1950s unit used cels or followed UPA, and the one UPA link Cinema Iranica makes is to Kanoon's
artists, whom this toy must keep clear of. What is documented is Ahmadieh's own process for the unit's first
film: pencil drawings on white paper by a naturalist painter, shot one exposure at a time on 16 mm. That is what
is built (same unit, same artist, the documented process).

**As built** (`pencil.rs`, `scene.rs`, `people.rs`, `camera.wgsl`):

- Every picture is a whole new drawing, in pencil strokes: lines that wander off true, press unevenly and run past
  their corners, tone by parallel hatching and cross-hatching, and the sun from the right as a naturalist's
  shading has it. Nothing is a cel or a held layer: like paper animation before cels, each sheet is drawn again,
  so the drawing "boils" a little from sheet to sheet.
- Twelve drawings a second, each photographed for two frames of 24 ("on twos").
- Each sheet is laid under the camera by hand with no peg bar, so it sits up to a pixel or two differently and
  turns a hair; each has its own paper tooth, which the graphite catches on.
- The camera stops for every exposure (the single-frame button of a spring-wound camera), so exposures differ a
  few percent; the film sits a little differently in the gate each frame.
- Black-and-white reversal stock: an S-curve, grain new each frame, now and then a speck of dirt or a hair in the
  gate; projected through a warm tungsten lamp with fall-off at the corners.

Invented: the floor and its two lamps (a search summary of a Persian blog says Ahmadieh borrowed his tripod from
builders and laid the drawings on the floor; I could not open that blog, so it is treated as legend), the amount
of each artefact, and of course the subject: *Molla Nasreddin* is not known to survive in a public archive, and I
have not seen a frame of it. The drawing is in the manner its sources describe, not a copy.

## The sound

Radio Tehran's *Golha* programmes (1956–79), Persian classical music for the radio. Wikipedia, "Golha (radio
programmes)" (https://en.wikipedia.org/wiki/Golha_(radio_programmes)): "active from 1956 to 1979"; "There were
1,578 programs, consisting of approximately 847 hours of music and poetry." The Golha Project, a registered charity
with the Iran Heritage Foundation, keeps the archive (https://www.golha.co.uk/).

- The santur: Wikipedia, "Santur" (https://en.wikipedia.org/wiki/Santur): four strings to a course, "tuned in
  unison"; the mezrabs "made out of wood with tips that may or may not be wrapped with cotton or felt"; "approximately
  three diatonic octaves". In `sound.rs` each note is four strings a few cents apart (so every note beats, as the
  towers do), struck an eighth along by a bare mezrab, the upper partials a touch sharp from the strings'
  stiffness, each string ringing a little differently long.
- The mode: Avaz-e Esfahan, "C D Eb F G Aqb B C" (Majnuun, "Dastgah Homayoun & Esfahan", https://majnuunmusicanddance.com/?p=304);
  "one of classical Iranian music's most poetic and romantic modes" (Ableton's Persian radif tuning pages,
  https://tuning.ableton.com/persian-radif/dastgah-e-bayat-e-esfahan). The koron (Aqb) is a quarter tone, 850 cents
  here. Isfahan's own mode for Isfahan's own minarets.
- The towers play it (`music.rs`): each turn of a tower at the end of its swing is a mezrab's stroke, so a shaken
  tower plays a slow riz (tremolo) on one note, moving up the phrase every four strokes; the answering tower strikes
  the same note an octave down, as softly as it sways (sympathetic, as a santur's other strings ring). Big sways creak
  the timber belts (stick-slip pulses through two wooden resonances); the bell is a small cast bell's inharmonic
  partials.
- The chain: a 16 mm optical sound track, 95 Hz to 5.2 kHz, a soft hiss and the odd crackle of dirt in the slit, a few
  tenths of a percent of wow, and soft clipping as a variable-area track gives.

Invented: the pairing of Golha's music with a Ministry film (the sources do not say what, if anything, scored
*Molla Nasreddin*, which ran a few seconds), the phrase, and every number in the synthesis. No recording is used.
