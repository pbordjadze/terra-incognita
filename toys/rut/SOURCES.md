# The Rut: sources

The red deer of Kilmory Glen, in the north of the Isle of Rùm, Inner Hebrides, Scotland (57.05 N, 6.36 W),
in the October rut. Every page below was fetched on December 28, 2026; quotations are verbatim. What is
drawn or invented rather than attested is said under each heading.

## The real thing

**The study and the place.** The University of Edinburgh's Isle of Rum Red Deer Project
(https://biology.ed.ac.uk/rumdeer): "Red deer research has been conducted on the island since 1953", and
"since 1972 an individual-based study of deer has been conducted in the 'North Block' of Rum." The island's
own page (https://www.isleofrum.com/things-to-do/bird-wildlife-watching/): the deer in Kilmory Glen are "part
of an internationally respected long term large mammal research project"; "Since 1972, Kilmory Glen and
Mullach Mor are exempt from the culling that takes place on the rest of the island"; "Animals in the Kilmory
study area are individually identifiable by the field researchers"; "Males, stags, move off at a young age
and live in bachelor herds until the rut".

**How a contest goes.** Wikipedia, "Red deer" (https://en.wikipedia.org/wiki/Red_deer): "Rival stags
challenge opponents by belling and walking in parallel. This allows combatants to assess each other's
antlers, body size and fighting prowess. If neither stag backs down, a clash of antlers can occur, and stags
sometimes sustain serious injuries." "Harem-holding stags rarely feed and lose up to 20% of their body
weight." "Roaring is most common during the early dawn and late evening."

**Why the faster roarer wins.** T. H. Clutton-Brock and S. D. Albon, "The roaring of red deer and the
evolution of honest advertisement", *Behaviour* 69 (1979): 145–170, the Rùm study's account of roaring
contests, is cited by Reby et al. (below): "When red deer stags roar as they gather and defend harems of
females during the breeding season" and, in their discussion, "mature harem holders roar less in response to
playbacks of young stag roars than to playbacks of mature stags roars". The paper's own page refused us
(403), so its finding that the stag roaring at the higher rate is the one believed (a rate a stag in poor
condition can't keep up) is not quoted here from a fetched page: it is the toy's premise, from the paper's
title and the way it is cited, and should be read in the paper itself.

**The roar.** D. Reby, K. McComb, B. Cargnelutti, C. Darwin, W. T. Fitch and T. Clutton-Brock, "Red deer
stags use formants as assessment cues during intrasexual agonistic interactions", *Proc. R. Soc. B* 272
(2005): 941–947 (https://pmc.ncbi.nlm.nih.gov/articles/PMC1564087/), playback to "free-ranging red deer stags
in the study population on the Isle of Rum": stags "retract the larynx even further down the neck, drawing it
towards the sternum during each vocalization"; "Formants in common roars drop dramatically during the first
part of the vocalization"; "Harsh roars tend to occur in situations of intense activity, after a roaring
contest"; their standard playback was "a standard bout of three roars of comparable duration and spacing",
and "the total duration of each bout varied between 6 and 7 s."

**What is invented.** Everything is quicker than on the hill: a real roaring match runs for minutes, here a
round for seconds; the roar lasts about half a second (a real one a second or two). The game's arithmetic is
ours: each whole roar heard by its strength, fading over a few seconds, the difference moving the balance; a
roar needing a whole breath (a tap before it ends cuts it off, and a roar begun before the lungs are full is
weaker); the stamina a roar and a heave cost; the lock as heaves a beat apart, a hammered heave slipping, the
one pushed back losing footing faster the further it goes, and the leader winning when the lock's time runs
out. The stags stand about seven metres apart to roar (on the hill, often much further). The hinds lying at
each player's edge are the score, not a harem's behaviour. The glen floor (lawns, heather, peat pools,
stones) is drawn, not mapped, and turned half round onto itself so both players have the same ground.

## The look

**The film.** Norman McLaren, *A Phantasy*, National Film Board of Canada, 1952
(https://www.nfb.ca/film/phantasy_a/): the NFB's page credits McLaren for direction and animation and Maurice
Blackburn for the music, "for saxophones and synthetic sound", in "a pastel, dream-like landscape". No
legitimate stream is known (the NFB page offers no player), so its museum link is "read about it".

**The process.** *Norman McLaren on the creative process*, compiled and edited by Donald McWilliams, NFB 1991
(https://www3.onf.ca/sg/100122.pdf), McLaren's technical notes, on the pastel films:

- "a single colour-pastel drawing which was slowly metamorphosed by an almost continuous chain of 48 frame
  mixes; the drawing being slightly changed between each mix."
- "The initial drawing (STATE "A") is faded-in from frame zero to 40, and mixed-out from 40 to 80. The film,
  without being exposed, is then wound back to 40. The drawing, by adding or removing pastel, is changed to
  STATE "B", which is then mixed-in from 40 to 80, and mixed-out from 80 to 120."
- "Different areas of the drawing are made to metamorphose at various speeds. While some areas remained
  static between states, others changed slowly, moderately or rapidly. Generally, the area of primary
  interest in the drawing had the swiftest change."
- "the metamorphosis of a drawing (or painting) by the chain-of-mixes technique is especially effective when
  the drawing is in soft-edged and blurred chiaroscuro, or is rendered in pointillism and broken texturing"
- "In A Phantasy, there was considerable additive and subtractive animation, where certain elements in the
  imagery grew, became blurred and diminished (pastel being added-to or rubbed-away from existing images,
  frame by frame)."

**As built.** One drawing: the glen floor is laid once in three layers of pastel hatching (a dark wash with
the stick's side, the colour, the lights) and never changes; the area of interest (the stags, their breath,
the hinds, the count-in's stones, a thin mist) is drawn again in pastel strokes for every state
(`pastel.rs`). The floor's chalk is kept low and sunk toward the card, and each deer is built up as a pastel
is: a dark underlay rubbed in with the stick's side, the coat hatched over it, broken lights where the low sun
catches the back and flank and dots of the lightest, so the area of interest carries the drawing's lights. The camera (`camera.rs`, `camera.wgsl`) keeps two states on two sheets and exposes both at
once, the old one fading out over exactly the time the new one fades in, so every state is mixed into the
next as McLaren's chain was; the pastel catches on the card's fixed tooth and every edge is broken by it,
under two lamps, on a colour stock's grain. **What differs, and why:** McLaren's mixes were 40 to 48 frames
(nearly two seconds); a duel's stags have to answer a thumb at once, so here a state lasts an eighth of a
second (three frames) and its mix the same. The card's colour is our choice (the notes don't say what the
card was): a mid-tone dusk violet-grey, as a pastel is usually drawn on toned paper, so the chalk's lights
glow off it and its darks sink in. Each deer is drawn for its own player, as seen from where that player sits
at their end of the glen: from behind and a little to the side, standing up the right way for them, its
legs, flank, mane, head and antlers showing, with its long shadow on the ground; the other player's stag is
upside down for them, as theirs is for the other. That view, each player's chalk scumbled into the ground round their stag
and hinds and where their thumb goes, the gallop drawn on its four poses so the mixes don't blur it, and the turf flung up in the lock
are ours.

## The sound

**What is attested.** The NFB page: music "for saxophones and synthetic sound". The same NFB book, Maurice
Blackburn's soundtrack notes on *A Phantasy* (1948): "The score for saxophones and animated sound was written
as an ordinary score, the animated sound being considered as an instrument of the ensemble. The only
difference being that in their length and placing the synthetic notes were thought of in units of 1/24 of a
second, or, in other words, framefuls of film." "The other instruments were 3 saxophones (soprano, alto and
tenor). They were each recorded in turn by the same instrumentalist to this click-track". And McLaren's notes
on animated sound (in the same book, on *Synchromy*, 1971, a separate and later film; the cards are its method, borrowed here): "For pitch control we used a set of 72 cards, each
having stripes or striations, and each representing a semi-tone in a chromatic scale of six octaves." "Our
first set of cards ... had soft-edge undulating stripes, corresponding roughly sine-wave sound. A later set of
cards had simple hard-edge black-and-white stripes, corresponding acoustically to square-wave sound." "The
volume was controlled by varying the width of the sound track."

**As built** (`sound.rs`, on `toy_kit::voice`). The roars are the saxophones: stag 0 a tenor, stag 1 an
alto, each a reed tone growled by a fluttering tongue, through two formants that fall through the first part
of the roar as the stag pulls its larynx down (Reby et al.); a tired stag's roar is shorter, softer and
flatter. Everything else is animated sound held for whole frames of 1/24 s: the count-in three soft-striped
cards and a longer one for go, the hooves one low card a frame, the clash of antlers a clatter of hard-striped
cards a frame each, a round won a run of four cards up the winner's arpeggio. In the lock each heave is a short grunt
from the stag's own saxophone and a clatter of hard cards, a slip two low hard cards, a choked roar a broken
cough from the reed; the lock's strain is a low held groan, wind blows over the glen, and now and then a far stag roars on the hill. All of it goes through
one optical track (`voice::optical::Track`: its top cut near 5 kHz and the grain's faint hiss). **Drawn, not
attested:** the growl, the formants' numbers, which saxophone is which stag, the notes the cards play, the
strain, the wind and the far stag are ours; Blackburn's score itself is not reproduced.
