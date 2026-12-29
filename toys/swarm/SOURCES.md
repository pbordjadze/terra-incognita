# Swarm: sources

A honeybee swarm on Appledore Island, Maine, choosing its new home, as a party game for up to four round one
phone or tablet. Every page below was fetched on December 28, 2026; quotations are from those pages.

## The real thing: how a swarm chooses (`src/hive.rs`)

- T. D. Seeley, P. K. Visscher and K. M. Passino, "Group Decision Making in Honey Bee Swarms", *American
  Scientist* 94(3), 2006, pp. 220–229 (Visscher's lab's copy: https://bees.ucr.edu/media/156/download).
  - The place: "experiments performed on Appledore Island, site of the Shoals Marine Laboratory of Cornell
    University. This island, off the coast of Maine, is nearly treeless and so is lacking in natural nesting
    cavities for honey bees."
  - The quorum: "swarms consistently started preparing for flight once 15 or more bees were seen together at
    one of the nest boxes", and "seeing at least 15 bees at a nest site at any one time means that
    approximately 150 bees overall are visiting the site." The game's `QUORUM` is 15 at a box at once.
  - The dances: "the first time a scout returns to the swarm from a first-rate site, she is apt to perform a
    waggle dance containing 100 or more dance circuits"; "She will, however, decrease the strength of her
    dance advertisement by about 15 dance circuits each time she returns to the swarm"; the worked example
    "90+75+60+45+30+15+0 = 315 circuits". Here one drawn circuit stands for 15: a first dance of 6, then 5, 4,
    3, 2, 1 (`FIRST_DANCE`, the switch "Each dance shorter than the last").
  - Retiring: "when a bee finishes dancing for a site, about 80 percent of the time she will cease dancing
    entirely" (`QUIT`).
  - Piping: "The scouts at this site will return to the swarm cluster and begin to produce a special,
    high-pitched acoustical signal that stimulates the nonscouts in the swarm cluster to begin warming their
    flight muscles ... to the 33 to 35 degrees Celsius needed for flight"; "The piping signal lasts about 0.8
    seconds and has a fundamental frequency of about 200 hertz"; "the warm-up usually takes an hour or more".
  - Split decisions: "Occasionally we have seen a swarm take off with the scouts dancing strongly for
    multiple home sites, and each time the airborne swarm has been unable to fly away"; "When a split decision
    happens, the swarm seems to need to resettle and continue deliberations until one site predominates."
  - The model's quorum: "a low quorum yields relatively rapid but often inaccurate decisions and that a high
    quorum produces slower but more accurate decisions."
- T. D. Seeley and P. K. Visscher, "Choosing a home: how the scouts in a honey bee swarm perceive the completion
  of their group decision making", *Behav. Ecol. Sociobiol.* 54 (2003) 511–520
  (https://bees.ucr.edu/media/166/download): "a consensus among the dancers was neither necessary nor
  sufficient for the start of worker piping"; "a buildup of 10–15 or more bees at one of the nest boxes was
  consistently associated with the start of worker piping". With the switch "Quorum at the box" off, the swarm
  waits instead for every dance to be for one box (the consensus the paper rules out), and rounds drag.
- Cornell Chronicle, "Study: Swarm bees use 'stop' signals to make decisions, as do brain neurons", Dec 8, 2011,
  on Seeley et al., *Science*, Dec 9, 2011 (https://news.cornell.edu/node/271186): a stop signal is "a short buzz
  delivered with a head butt to the dancer"; scouts committed to one box "directed their stop signals mainly toward scouts promoting the other box"; it "helps bees to break deadlocks between two equally good sites". The game's stop
  signals come from rival scouts at a rate proportional to their number on the cluster, as the paper's
  inhibition is proportional to group size; a butt cuts two drawn circuits from a dance, and one that ends it
  leaves the dancer uncommitted (the cross-inhibition of the paper's model, as the Chronicle summarises it).
- The Smithsonian, "The Secret Life of Bees" (https://www.smithsonianmag.com/science-nature/the-secret-life-of-bees-99559587/):
  Seeley took his research to Appledore "because no native honeybees live here"; Visscher and Schlegel marked each box's scouts with
  paint dots, pink at one and blue at the other. The scouts here carry their box's colour the same way.
- Gulls: Bird Observer, "The Secret Lives of the Gulls of Appledore", October 2018
  (https://www.birdobserver.org/Issues/2018/October-2018/the-secret-lives-of-the-gulls-of-appledore): "Herring
  Gulls build their grassy cup nests on the island's exposed rocky skirt". The gulls on the ledges and their
  calls are drawn from that.

### What is invented

- Time is compressed: hours of choosing into about a minute, an hour's warm-up into five seconds (`WARM`), a
  250 m flight into two seconds.
- Four equal boxes, one at each edge of the table. Seeley's experiments used two equal boxes (the stop-signal
  study), five equal boxes close together (the quorum's delay), or four mediocre and one excellent.
- The swarm has 200 scouts (a real swarm of some 10,000 has a few hundred). The numbers that make the rounds
  last as long as they do (how often a free scout finds a box, how often a circuit recruits, the stop signals'
  rate) were tuned with `examples/measure.rs`, not measured.
- A finger is one eager scout: its circuit recruits a little more often than a bee's.
- The swarm flies straight to the box; how a swarm is steered there is described as "poorly understood", so
  no mechanism is drawn.

## The look: John and Faith Hubley, *Moonbird* (New York, 1959) (`brush.rs`, `ground.rs`, `figures.rs`, `*.wgsl`)

- Animation Obsessive, "'Truth and the Budget Have the Last Word'"
  (https://animationobsessive.substack.com/p/truth-and-the-budget-have-the-last), quoting John Hubley: "came up with this wax resist"; "Turn another piece of
  paper over and you take a wax candle, like a real paraffin, heavy paraffin and rub it very hard"; "And then you wash
  watercolor ink over it and what happens is you get a natural resist from the wax";
  "double-exposing it over backgrounds that were also painted in the same technique"; and of Moonbird, "paint
  on paper, double-exposed over backgrounds".
- Skwigly, "100 Greatest Animated Shorts: Moonbird"
  (https://www.skwigly.co.uk/100-greatest-animated-shorts-moonbird-john-faith-hubley/): the Hubleys coloured the images with wax crayon and black ink, and the wax resisted the ink; "double
  exposures to overlay images"; and artwork filmed half-exposed, so that it was semi-transparent (paraphrased).
- Wikipedia, "Moonbird" (https://en.wikipedia.org/wiki/Moonbird): 1959, ten minutes, animated by Robert Cannon and
  Ed Smith, the Oscar for Best Short Subjects (Cartoons).

How it is done here, the long way: each sheet is two layers laid by hand (the kit's painter): the wax (white
paraffin, or a wax crayon's colour) and the ink. The print shader puts a sheet of rough paper under them: wax
catches on the tooth's peaks first, so a light rubbing leaves the hollows bare; then the dark ink soaks the bare
paper, pools in the hollows, gathers at a wash's edge, and runs off the wax to pool in a dark ring round each
stroke; a crayon pressed hard fills the tooth solid, and only a light rubbing or a stroke's edge catches on the
peaks. The background is one painting,
made once (again when a comb is filled). The figures are a new sheet for each drawing, twelve a second on twos,
and the camera exposes them over the background at less than full strength, adding their light, so they are
semi-transparent where they are dark. The print has Eastmancolor's warmth and a print's grain, weave and
flicker, all slight. The paper's grain is a couple of points across, so the crayon catches on it in flecks
of that size; the heath is crayon strokes pressed hard, leaning with the wind, with bare paper between them
that the ink takes; a wash dries with tide lines. The figures' sheet is washed black unevenly, so its own
brushwork lies faintly over the whole frame, as the second exposure carries it. Invented: the Hubleys' palette
for a summer day on the island (Moonbird is set at night); the dark crayon under each dancer's figure (the bees
making room for her), the figure-eight drawn in her box's colour with a line on to the box, the landing boards with their fifteen places, the
honeycombs and each seat's colour along its shore: the game's, not the film's.

The waggle dance's figure (`figures.rs`, `eight`): a run straight ahead, waggling, then a loop back to its start
round one side, the next run, the loop round the other; the run's direction on the comb points the way to the
site. On a swarm's surface the dance is the same figure (Seeley, Visscher and Passino 2006, as above). Here the
run aims at the box on the screen, as if the screen were the sky. Drawn, not measured: each loop is most of a
circle beside the run, so the figure reads as an eight with the run across its waist; what she has run of this
circuit is pressed hard and the rest of the figure lighter, so it moves with her; a figure is drawn only where it
has room among the others (the rest dance without one), and a new dance takes the emptiest of a few places on
the cluster.

The match won: the winner's scouts' piping as a chord (the piping's ~200 Hz, its fifth and its third, coming in
one by one), drawn on the piping, not heard on a swarm.

## The sound (`sound.rs`)

- *Moonbird*'s soundtrack is "the children's natural recorded play talk, edited down to tell a loose, rambling story" (Skwigly), the Hubleys' sons
  Mark and Ray, at play (Skwigly). Documentary sound on tape, cut to the film. No music credit was
  found for Moonbird.
- Here the documentary sound is the swarm's own, as if recorded close on quarter-inch tape: the cluster's hum of
  wings, each waggle run a buzz pulsing at about 15 a second, a head-butt's jolt and short beep, worker piping
  (0.8 s, a fundamental near 200 Hz rising, with harmonics, the American Scientist figures), the roar of the
  liftoff, surf on the ledges, a herring gull now and then. Then the tape: wow and flutter, saturation, hiss,
  the top rolled off. Every sound is synthesised live from the simulation; nothing is recorded. Drawn, not
  measured: the waggle buzz's pitch (each box's a little apart so a table hears whose dance it was), the stop
  beep's pitch and length, the hum's and roar's make-up, the gull's call.

## The game (`src/game.rs`, on the kit's `toy_kit::seats` and `toy_kit::rounds`)

Four seats, one at each edge, laid out by the kit (`Seats::facing(4, …)`); a finger belongs to the seat it came
down in, and on the swarm itself to the side of it that faces that seat's box. A round is one swarm choosing; it
ends when the swarm lifts off for a box (`Match::point(Outcome::Seat(box))`), and that box's honeycomb fills as
the swarm goes in. Three honeycombs win the match (`first_to: 3`); the winner's combs stand in the middle for a
few seconds, then a touch, or a few seconds more, starts the next match. A box with no one at it is the bees'
own and can win as a player's can, so one person plays against the swarm. A split liftoff scores nothing.
