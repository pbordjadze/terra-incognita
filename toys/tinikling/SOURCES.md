# Tinikling: sources

The tinikling, the bamboo dance of Palo, Leyte, in the Visayas, Philippines (11.158 N, 125.010 E). Every page
below was fetched on December 28, 2026; quotations are verbatim. What is drawn or invented rather than
attested is said under each heading.

## The real thing

**The dance.** Wikipedia, "Tinikling" (https://en.wikipedia.org/wiki/Tinikling):

- "The dance originated in Palo, Leyte, Island in the Visayas."
- "Two or four parallel pairs of bamboo poles, each around 6 to 12 ft (1.8 to 3.7 m) long." "They produce
  clapping sounds as they are struck against the ground."
- "Traditionally, the poles are tapped twice on the ground on the first two beats, then brought together on
  the third beat." (The page says "triple metre"; the brief's "3/4" is the same thing.)
- "The tempo of the bamboo poles becomes faster as the dance progresses."
- "The name tinikling is a reference to birds locally known as tikling."
- "It is traditionally danced to rondalla music, a sort of serenade played by an ensemble of stringed
  instruments." "The locomotor movements used in this dance are hopping, jumping, and turning."

`dance.rs` is that rule: two beats struck on the ground apart, the third slid together and clapped; the
dancer in between on the first two, out before the third. Invented for the game: the opening tempo (92 a
minute), five beats a minute faster every bar up to 236, the timing windows (55 ms perfect, 115 ms good,
the nearest beat taking a step within half a beat), a caught ankle ending the round, a step on the same
beat twice being a stumble, and the dancer crossing to the far side on each third beat (one of the dance's
basic figures, simplified). One pair of poles, 3.7 m long, on two wooden blocks (the blocks are common
in performances; we have no fetched source for them).

**The place.** Wikipedia, "Palo, Leyte" (https://en.wikipedia.org/wiki/Palo,_Leyte): "located in the
north-eastern part of the province of Leyte, 8 miles from the capital city of Tacloban"; "the metropolitan
cathedral of the archdiocese, located right across Palo's municipal hall". The plaza, its church front,
the house on stilts, the palms and the crowd are drawn, not a likeness of Palo.

## The look

**Larry Alcala's first animation.** Wikipedia, "Philippine animation"
(https://en.wikipedia.org/wiki/Philippine_animation): in 1953 he "did a short black-and-white animation on
8mm film of a girl doing jumping rope and a boy playing with a yo-yo"; the search summary of the same page
calls it "a pencil-and-paper animation shot in 8 mm film". Wikipedia, "Larry Alcala"
(https://en.wikipedia.org/wiki/Larry_Alcala): born "in Daraga, Albay", 1926; started cartooning in 1946;
"Slice of Life" was "a reflection of the many unique aspects of everyday life in the Philippines"; he hid
his own image in the weekend cartoons for readers to find. PhilSTAR Life, "Slice of Life"
(https://philstarlife.com/geeky/643732-slice-of-life-feast-art-larry-alcala-still-matters): the panels held
"a jeepney's sardine-packed chaos, a fiesta's humid revelry"; "Somewhere, tucked behind a street vendor's
basket or peeking from a window, was his unmistakable grinning face." "Finding him was the punchline."

**8 mm.** Wikipedia, "8 mm film" (https://en.wikipedia.org/wiki/8_mm_film): released by Kodak in 1932 "to
create a home movie format that was less expensive than 16 mm"; "Double 8 spools actually contain a 16 mm
film with twice as many perforations"; "Normally, Double 8 is filmed at 16 or 18 frames per second"; "The
frame size of regular 8 mm is 4.8 mm × 3.5 mm"; "no provision was made for the addition of a sound
track".

As built: every frame a new pencil drawing on white paper (`pencil.rs`), sixteen a second (Regular 8's
speed), each sheet laid a little off the last, photographed through a small soft lens onto coarse-grained
black-and-white reversal film that weaves in the gate, with dirt, a scratch, the gate's rounded corners and
the projector's fall-off (`camera.wgsl`). The figures are drawn as a newspaper cartoonist drew a fiesta
crowd: round heads with a cap of black hair, big noses, dot eyes, packed in (`figure.rs`, `crowd.rs`).

Invented: we have seen none of Alcala's film, nor any frame of it; nothing says what camera he used, at
what speed, on what stock, or whether he shot one frame a drawing. The drawing here is in the manner of his
newspaper cartoons as described, not copied from any. The face with glasses hidden in the far crowd, which
waves when a round beats the best, is our nod to his hidden self-portrait, not his caricature.

## The sound

The 8 mm film was silent ("no provision was made for the addition of a sound track"), so the sound is the
room it was shown in: the projector's motor and the claw's tick at sixteen frames a second, and the music
the dance is danced to.

Wikipedia, "Rondalla" (https://en.wikipedia.org/wiki/Rondalla): "refers to any group of stringed
instruments that are played using the plectrum or pick"; "Other stringed instruments composing the standard
Filipino rondalla are the bandurria, the laúd, the octavina"; the bass "the bajo de uñas or double bass";
it accompanies "dances such as the subli, tinikling, cariñosa."

As built (`sound.rs`, `music.rs`): a bandurria (paired steel strings plucked near the bridge, bright and
quick to die) and a guitar, as sums of decaying partials; the guitar plays the waltz on the poles' strikes,
the bass on the first beat and a chord on the others; every step plays the bandurria's note for its beat
(a perfect step with a three-stroke tremolo, a rough one a quarter tone flat), so a missed step is a hole
in the tune; the poles' knock on their blocks and their clap as noise through tuned resonances; a bare
foot; the crowd's hands on a clean bar, more of them the longer the streak; the bandurria's tumbling run
when an ankle is caught. Invented: the tune (a waltz of our own in D, eight bars; not the traditional
tinikling melody), every tuning and resonance, and the projector's sound.
