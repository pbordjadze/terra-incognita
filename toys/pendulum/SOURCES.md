# Foucault's Pendulum: sources

The Panthéon, Paris (48.846 N, 2.346 E), where Léon Foucault showed the Earth turning in 1851. Every page
below was fetched on December 28, 2026; quotations are verbatim or close paraphrases of the fetched text, as
marked. What is drawn or invented rather than measured is said under each heading.

## The real thing

**The pendulum in the Panthéon.** The Panthéon's own page (Centre des monuments nationaux,
https://www.paris-pantheon.fr/en/discover/foucault-s-pendulum): Foucault first ran the experiment in the
cellar of his house; the 1851 invitations read "You are invited to come and see the Earth turn"; Louis
Napoleon Bonaparte let Foucault and the engineer Gustave Froment use the dome; "a steel wire 67 meters long"
holds "a brass-and-lead sphere weighing 28 kilograms"; a stylus under the sphere traced in a wood-and-sand
device beneath it; the coup d'état of December 1851 stopped the experiment; Flammarion repeated it about
fifty years later; the pendulum was reinstalled for good in 1995. INA's clip of that return
(https://mediaclip.ina.fr/en/pac9510051069-foucault-s-pendulum-returns-to-the-pantheon.html, October 5,
1995): "the pendulum of Foucault returns to the Pantheon in Paris, 144 years after the first public
experience".

**How fast the floor turns.** Wikipedia, "Foucault pendulum" (https://en.wikipedia.org/wiki/Foucault_pendulum):
the plane turns at 360° sin φ a sidereal day (φ the latitude); "a 28-kilogram (62 lb) brass-coated lead bob
with a 67-metre-long (220 ft) wire"; the period about 16.5 s; the original swung about 6 m from the middle.
At Paris (48.85° N) that is 11.3° an hour, a full turn in about 31.8 hours (also Wikipedia's list of Foucault
pendulums). The traditional start: a thread holding the bob is burnt through, so it swings with no sideways
push.

**The sand ridge.** A historical account quoted in search results (not fetched whole, so not quoted here):
a circular rail about 12 feet across with a little ridge of sand, which a pin under the ball scraped at each
swing. The Panthéon's page confirms the stylus and the sand.

**The pegs.** Griffith Observatory, Los Angeles
(https://griffithobservatory.lacity.gov/exhibits/w-m-keck-foundation-central-rotunda/foucault-pendulum/):
"The 240-pound bronze ball, suspended by a cable 40 feet long" swings in a constant direction while the Earth
turns beneath it; "As the day passes, the pendulum knocks over pegs set up in the pendulum pit and indicates
the progress of rotation"; a ring magnet at the bearing "gives a little tug on each swing of the pendulum to
keep the pendulum in motion". The 1851 Panthéon had no pegs: the toy puts Griffith's ring under Foucault's
wire.

**What the toy keeps and what it bends.** `swing.rs`: the plane keeps its direction while the floor turns
under it (anticlockwise seen from above, as the northern hemisphere's floor turns, so the swing seems to turn
clockwise); the wire is 67 m, the bob swings 6 m from the middle and rises on its arc as a 67 m pendulum's
does. Bent, for a game: the swing is about six times faster than the real one (a 2.6 s period, not 16.4 s), and
the Earth's turn about 640 times faster (2° a second, so an hour passes in about six seconds and the Earth
alone clears the ring in about a minute and a half). The floor carries a tick for every hour of the turn at
Paris (11.3° apart, so the last gap, past the 31st hour, is short: a turn takes 31.8 hours). Invented: the
ring's size (20 pegs 6.3 m out, just beyond the bob's middle at the end of its swing, each a degree or two off
even, as if set by hand), so a peg falls only if the plane is within about 5° of it as the bob arrives; the
bob's and pegs' sizes, how a knocked peg falls and the sand it throws, the rounds and their marks. The swing
never dies away: as at Griffith, something keeps it going. A switch holds the plane to the floor instead, as
if the wire were clamped to a building that turned with it: then the bob swings over the same two places and
no peg falls, which is what Foucault's free suspension was for. A player's round that no one has turned the floor in
for 8 s is let go, and the Earth plays on alone: what it clears by itself leaves no mark. A round with 20
misses is over (its tally is full): the pegs still standing fall with it and its plate is kept.

**The phone.** The phone is the floor: its compass heading (`Sensors::heading`) turns the floor by as much
as the phone turns, so the swing stays where it was in the room. A round is the player's once the phone has
turned 6° from where it has lately rested (a compass's wander never gets that far). Without a compass, a
finger dragged round the ring turns the floor (and the picture with it), and a tap on the floor nudges it,
bringing the spot tapped up to half a peg's spacing toward the nearer end of the swing. Each end the bob
reaches is a pass, a hit or a miss, and a round's score is its misses. The game is in timing: the best round
turns a peg's width at each swing, so a standing peg is under the bob as it comes; spinning the phone flat
out sends the bob down between pegs and on fallen ones (`swing.rs`'s tuning table: an aiming player clears
it with no miss in 9 to 26 s; steady turns at speeds from -20° to 40° a second miss about 20 times at the
median, a lucky few matching the ring's spacing only 1 or 2, and some fill the tally, 20 misses, before
the ring is down; the Earth alone would miss about 45 times).

## The look

**Totalisation.** Alexandre Alexeieff and Claire Parker, Paris. Wikipedia, "Alexandre Alexeieff"
(https://en.wikipedia.org/wiki/Alexandre_Alexeieff): "Alexeieff invented a technique called Totalization of
Illusory Solids or simply Totalization." "This process involves filming a moving object at long exposures to
capture the trace of the path of motion." "The resulting image gives the appearance of a solid object." "For
example, the path of a pendulum filmed in this fashion would appear to be a solid semicircle." Its table of
their advertisements lists *Cocinor* (1957) as totalization and *Masques* (1953) as "object animation,
totalization". Encyclopædia Universalis, "Alexeieff Alexandre"
(https://www.universalis.fr/encyclopedie/alexandre-alexeieff/): he "invente en 1947 un procédé de
« totalisation » de l'image, fondé sur le mouvement pendulaire", met the new challenge of colour with it, and
made with it "le générique, resté longtemps fameux, de la société de distribution Cocinor". A 1951 film
*Essais pendulaires* (Pendulum Studies, 2 min) is listed by Close-Up Film Centre
(https://www.closeupfilmcentre.com/library/films/essais-pendulaires-alexandre-alexeieff/1891).

The brief named *Fumées* (1952) as totalisation; Wikipedia's table lists *Fumées* as pinscreen. The toy
follows the process, not that film.

**As built** (`scene.rs`, `hall.rs`, `plates.rs`, `plate.rs`, `print.wgsl`): the hall is dark; only lights
and what they light leave anything. Every frame of the film (24 a second) is one exposure of 1.2 s of swing
time onto a float plate, so light adds up as on an emulsion: the bob's lamp leaves a band along its path,
brightest where it lingers at the ends, and the wire lit along its length leaves a translucent wedge, the
"solid". The hall is drawn the same way, by a lamp carried along its lines while the shutter is open: the
floor's marble rings and square, the compass rose under the swing, the hour ticks round the ring, the N, and
the colonnade's columns, cornice, arcade and gallery rail on the far side, their edges fading as they rise;
the bob's lamp lights the marble it passes over, a pool swept along the floor in each exposure. Standing pegs
stand in a spot's full light; a knocked one leaves its fall as a fan, throws up sand that streaks through the
exposure and settles in a ring, and lies in shadow. Where the bob goes between pegs, the stylus cuts a furrow
in the sand ridge (it stays for the round), flicks sand out between the pegs, and the pegs either side rock
and settle, leaving a short fan. A touch leaves a ring of lamplight opening where it came down. The stylus's
line to each end the bob reached stays on the floor, so the round's rosette piles up and is lifted, when the
ring is down, onto the player's plate: a spoke to each felled peg, a notch through the rim for each miss. The print rolls
the brightest light off toward white (1 - e^-x), spreads a little of it into the emulsion (halation), keeps
the film's own black, and draws fresh grain, a fraction of a pixel of weave in the gate and a percent of the
lamp's breath on every frame. Invented: the lamp brought up on a dimmer through each exposure, so the path
fades in behind the bob (the sources don't say how they lit theirs), the bob's lamp flaring at a strike, the
coloured gels for the players, the sand catching the light, the hall's lines (the Panthéon's own paving and
colonnade are not measured here, only suggested), and the marks as small plates, each player's in their
colour's place with a tally of its misses scratched under it in fives (the rim's notches and the tally are
one stroke, so they agree at a glance). How long their exposures were, and
what their rigs were, the fetched pages don't say.

## The sound

**Musique concrète on discs, Paris, 1948.** Wikipedia, "Cinq études de bruits"
(https://en.wikipedia.org/wiki/Cinq_%C3%A9tudes_de_bruits): composed at Schaeffer's studio at the RTF, the
Studio d'Essai; premiered by broadcast on 5 October 1948, "Concert de bruits"; *Étude aux chemins de fer*
from trains, *Étude aux tourniquets* from "toy tops and percussion instruments", *Étude pathétique* from
"sauce pans, canal boats, singing, speech, harmonica, piano". Wikipedia, "Studio d'Essai"
(https://en.wikipedia.org/wiki/Studio_d%27Essai): five works "for phonograph". Wikipedia, "Musique concrète"
(https://en.wikipedia.org/wiki/Musique_concr%C3%A8te): "In 1948, a typical radio studio consisted of a series
of shellac record players", which "could play sound forwards or in reverse; could change speed at fixed
ratios". The closed groove (a disc's groove cut back into itself, so a sound comes round with every turn) is
told only by a secondary page in search results; we take it as the studio's, unconfirmed.

**As built** (`sound.rs`): what the hall gives, made live from the swing: the bob's rush of air (noise through
a band rising with its speed, panned where it is), each peg's knock as the modes of a small wooden block, struck hard and
close, with its body an octave under it and the air and the groove held down for a moment beneath it (so the
knock stands about 16 dB over the hall), its landing on stone, a miss as the stylus's bright hiss through the
sand, a touch as a fingernail's tick on the marble, and stone grinding while the floor is turned by hand or phone. The knocks are cut into
a closed groove one turn of a 78 rpm disc long, so each comes round every 0.77 s, duller each time, and a
round's knocks pile up into a rhythm. Each peg's knock plays at one of six fixed speeds (1, 9/8, 5/4, 3/2,
27/16, 2), so the ring is a scale. All of it is heard as the disc plays it: a band from about 110 Hz to
4.2 kHz, hiss, a crackle now and then, the swish of each turn, and a long stone reverberation for the dome
(Schroeder's combs and all-passes; the Panthéon's own reverberation time is not sourced). The needle lifts
when the ring is down, so the groove dies away, and drops with a click when the ring stands again. Invented: every sound's making, the ratios chosen, the levels. Not Schaeffer's music: his
means.

## Code and data

All drawn by code; no data files. Licence: the repository's.
