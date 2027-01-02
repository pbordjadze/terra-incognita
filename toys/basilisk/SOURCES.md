# Basilisk: sources

Working title. A young common basilisk (*Basiliscus basiliscus*) runs across a creek mouth at Corcovado,
on the Osa Peninsula of Costa Rica, on the water; a tap on the left is its left foot, on the right its right.
All fetched on December 28, 2026. Nothing is recorded or bundled: the creek, the puppet and the sound are
made from code.

## The real thing

- Glasheen and McMahon, "A hydrodynamic model of locomotion in the Basilisk Lizard", *Nature* 380,
  340–342 (1996), https://www.nature.com/articles/380340a0 (the page refused us, 503; its findings as a
  later paper and a search summary give them): basilisks of about 90 g "gain little support from slapping",
  most of it comes from "stroking the foot downward as an underwater air cavity expands", and "basilisks,
  especially large adults, extract their feet from an air cavity created during the stride, before the
  cavity collapses".
- Hsieh and Lauder, "Running on water: three-dimensional force generation by basilisk lizards", *PNAS*
  101 (2004), https://pmc.ncbi.nlm.nih.gov/articles/PMC534722: "each stride was divided into three phases
  based on foot kinematics: the slap, stroke, and recovery phases"; the slap makes "an air pocket
  surrounding the foot"; the foot comes out "before the air pocket collapsed"; "Transverse reaction forces
  were large (37–79% of body weight)"; five juveniles of "11.4–20.0 g"; hatchlings about 2 g, adults over
  200 g; larger lizards "could not generate such proportionately large impulses".
- Hsieh, "Ontogenetic 3-D kinematics of water running in green basilisk lizards", SICB abstract,
  https://sicb.org/abstracts/ontogenetic-3-d-kinematics-of-water-running-in-green-basilisk-lizards-basiliscus-plumifrons:
  contact time (slap and stroke) "between 0.040s and 0.064s", duty factor "0.458±0.013", so a stride of
  roughly a tenth of a second (our arithmetic, not the abstract's).
- Physics World, https://physicsworld.com/a/could-athletes-mimic-basilisk-lizards-and-turn-water-running-into-an-olympic-sport/:
  "in the milliseconds before the water rushes in, an air-filled cavity forms above the foot"; a
  basilisk's slap supports about 18% of its weight.
- Wikipedia, Common basilisk, https://en.wikipedia.org/wiki/Common_basilisk: "Younger basilisks can run
  10 to 20 m (33 to 66 ft) on water, while adults cross only a few meters before sinking"; "large hind feet
  with scaly fringes on the sides of the third, fourth, and fifth toes"; on the Pacific side of Costa Rica,
  near rivers and streams; once under, it swims.
- Corcovado: Wikipedia, https://en.wikipedia.org/wiki/Corcovado_National_Park: the Estación Sirena on the
  coastal track; "As of February 1, 2014 all Corcovado visitors must be accompanied by certified guides."

What is the animal's in the toy: the three phases, the pocket opening behind the stroke and closing over a
foot left in, the slap giving a little lift and the stroke most of it, the hind legs alone, the fringed toes,
young ones running far and grown ones sinking in a few metres, swimming once under.

What is ours (`run.rs`): support as one number its weight drains and each step adds to; the stroke's lift
growing over the first half of the window and the slap's a quarter of it; a step before 0.42 of the window a
slap alone; the "sweet" middle of the window; the pocket closing sooner the further out it is (from 0.5 s to
0.22 s of screen time: the game's tightening); the creek 10 m wide; the step 9 cm; the film four times
slower than life (a stride of a tenth of a second is too fast for a thumb); the grown lizard's lift under a
third of a young one's. The same foot twice is a stumble.

## The look: Fernando Laverde, Bogotá, 1979

- *Cuadernos de Cine Colombiano* No. 15, February 1985, Cinemateca Distrital, Bogotá, on Laverde
  (https://idartesencasa.gov.co/sites/default/files/libros_pdf/No.%2015%20-%20Febrero%20-%201985%20-%20Fernado%20Laverde.pdf):
  his work is "la única que se realiza en la técnica de animación, -de muñecos concretamente-"; on the
  ecological shorts: "me figuré la película como una tira cómica, que es el lenguaje más simple a nivel
  visual que se puede tener y me figuré que eran colores sobre papel blanco. Eso fue lo que yo hice", with
  "pocos elementos de escenografía, pero todos muy simbólicos"; credits of *Pepitas Rojas* and *Un planeta
  llamado Tierra* (1979, color, 35 mm, 7 and 10 min): production, direction, script, photography, animation
  and editing Fernando Laverde, camera Fernando E. Laverde, sets Ana María Laverde; on *La pobre viejecita*
  (1978), "Diseño y Construcción de Personajes: Fernando Laverde".
- Cartoon Brew's obituary, https://www.cartoonbrew.com/rip/fernando-laverde-colombian-filmmaker-dies-88-216737.html:
  he worked in a studio at home on a single-lens camera, his wife designed costumes for the models, his son
  built sets, was director of photography and operated the camera crane.

As built: every exposure the puppet is posed anew from the run (`puppet.rs`: body, head, a tail in
segments, thigh, shin and the long foot, small fore legs), each part laid as a piece of flat colour, and the
hand that moves it leaves each a hair off between exposures; the set is a few chosen things in coloured card
(`set.rs`: a sun, hanging leaves, a band of far trees, the banks, the water and its bed) in front of a white
paper sweep; the lamps throw the card's soft shadow on the sweep, and each frame's exposure differs a little
and sits a little differently in the gate, on a warm colour print with its grain (`camera.wgsl`). It is shot
on twos (12 exposures a second, each held for two frames of film; ours: the shorts' rate is not given), every piece cut a
hair differently between exposures as replacement pieces are (ours),
and a step is shot the frame it lands, a sweet one held for three frames (five on every fifth in a row):
the animator's hold on a hit, ours. The crane's ease back when a go ends is ours,
after the credit for a camera crane. The comic strip's language, from his own words for the shorts, is
ours in every detail (`hits.rs`, `strip.rs`): a sweet step's splash cut as a crown of white card, with no ink edge, and a gold
drop tossed out of it, the drops of sweat and the wide eye when a step goes wrong, and the
crossing in one panel hung above the creek, bank to bank, with the run's trail and the red flag at the
furthest. The feet painted orange (left) and lime (right) are ours, so the two taps are told apart; the
real fringes are pale. The gold rim on the pocket at its widest, the cue for the next foot, is ours. So are the stakes in the creek a
metre apart with their tally cut on a card, the floating leaves and the far bank's trees coming in over the last five metres; the fish under the run and the crocodile that keeps pace on the bed and rises at the lizard when it goes under (the park's rivers have them: Wikipedia's Corcovado National Park page, fetched Dec 30, 2026: "The park's rivers and lagoons are home to the American crocodile and spectacled caiman, along with bull sharks" and, of the Río Sirena, "American crocodiles are also present within the river"; the fish are no particular species). Not his: the lizard, the creek, every design;
no frame of his is copied.

## The sound

- The marimba is Costa Rica's national instrument by Decree 25114-C, published in La Gaceta No. 167,
  September 3, 1996 (https://costaricainfolink.com/en/?p=6550); "officially designated as the national
  instrument in 1996" (Percussive Arts Society, https://pas.org/publication-articles/pura-vida-the-sound-of-costa-rica-through-its-national-instrument-the-marimba/).
- Wikipedia, Marimba, https://en.wikipedia.org/wiki/Marimba: in Central America and Mexico a hole is cut
  in each resonator and covered with a thin membrane of pig's intestine that adds a buzz, the "charleo";
  traditional ones hang gourds under the bars.
- Laverde's *La pobre viejecita* has music by Francisco Orozco (the Cuadernos' credits); the shorts' music
  is not given there.

As built (`sound.rs`, `music.rs`): the two feet are two players, the left the bass (root and fifth of
I–IV–V–I, moving every eight steps), the right the melody, a step up the scale for each sweet step in a row,
two mallets a third apart on a long streak; the bars' three partials (1, 3.93, 9.6 times), their ring and
the charleo's buzz on the loud part of each swing are ours; the slap of each foot on the water, a mallet's
dry knock for a step too soon or a stumble, a falling glug and two bars a semitone apart
for a foot caught, a falling glug for a sinking, a drop's rising plip for a sweet step and the top bars
on every fifth in a row, the melody
running down as it goes under, a roll up the bars across. The creek's water is filtered noise under it, and
everything goes through one channel of a 35 mm optical track (its highs and grain hiss: `voice::optical`), with two more poles before it at 4.2 kHz so the creek's bed
stays under a hiss (ours).
The tune and the harmony are ours.

## Words

Every line on screen (demo, rules, switches, museum labels) is the toy's own, in the narrator's voice.
