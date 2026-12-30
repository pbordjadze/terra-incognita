# Argan: critic log

Each round a fresh critic, given only the brief, the evidence (films and stills) and the earlier verdicts,
judges from pictures and sound alone (painting-company process/critic.md). The builder can't spawn critics;
the batch thread runs them and sends the verdicts back.

## Builder's own pass before round 1 (not a critic round)

Seen in the builder's renders and fixed before any critic: leaf clumps first cut as spiky stars, then as
stair-stepped scallops (now soft lobes); goats rearing straight up with heads vertical read as hares (rear
lower, head capped below level-plus-45°); fruit on long stalks read as lollipops (short stalks, smaller
fruit); thorns crossing twigs read as barbed wire (one swept-forward thorn per twig); a sea band with the
far town sunk in it read as reflections (horizon lowered, the town stands on it); the whole herd fed at
the same rate came down together and emptied the tree (each goat full at its own count); goats piled up
the middle of the tree (idle goats move to the quietest perch; fruit spreads faster).

## Round 1: doesn't ship yet

The hook works: a dusk sky and a black tree full of goats in the first second. But the goats don't read:
overlapping silhouettes merge into one black mass, the top goat in the tap still reads as a hen, hooves
float, the leap's splay shows on goats that aren't leaping. Also: the grey crown reads as a second tree
out of register; the fruit are glowing coins with outlines; a hard horizontal edge where the sea crosses
the background; the lower third is empty black; the shake's long broadband burst may be harsh.

Fixed for round 2:
- Goats: seven, not nine; each a cleaner profile (beard hanging to a point from the chin, scimitar horns,
  a short tail carried up and flicking); no rearing; legs nearly straight when standing; hooves on the
  top of the branch under them (`Tree::surface`); the leap's tuck only mid-leap, legs reaching out at
  take-off and landing. Goats keep apart: no goat goes to a perch another is at or bound for, so no two
  shadows merge.
- The crown: its own plate (`Plane::Leaf`), cut about each leafy node and riding on the branches as they
  sway, dark green-black; the grey second argan is gone. Goats stand only on open perches, where no
  leafy node stands over them: on the top of the crown and the outer branches, black against the sky or
  the dark green.
- Fruit: small olives of gel, lit by the painted sky behind; fallen ones dark on the earth.
- The sea is painted wet into the sky's last stroke: no line.
- The lower quarter is bare red earth in front of the tree, painted on the glass: goats come down, walk
  out onto it, lie and chew, spit stones that land around them, and the stones come up. The opening has
  one goat lying and spitting and two seedlings already up; a third comes up within the first film. A lying
  goat's legs fold under it (front knees forward, hooves tucked back). On the ground goats pick a spot away
  from where the others are and are walking to. With the "bare ground" rule off the earth greens in patches
  and grass comes up across it.
- Sound: the shake is single leaves pattering, thinning as the tree comes to rest, three low notes, and
  each fallen fruit a soft thud on the earth.

## Round 2: doesn't ship yet

A strong first glance: black goats on a cut-out tree against a dusk gradient, the top goat under the sun,
leaps between perches in the first seconds; the orange ground and the herd carry the bottom half; it reads
as layered shadow theatre. But floating hooves undercut the one thing the toy shows: perched goats don't
stand on anything, their hooves hang in the foliage or the air, clear of any branch. Then: the shake hardly
shows (the tree barely sways, a few specks fall); a hard outlined band between the horizon and the ground
(the sea's edge) still shows; the ripe fruit's glow blooms into the sun, one blob; the lying goat never
moves in 24 s; the seedlings read as wheat or palm fans. Also: perched goats still have leap-splayed legs;
two goats overlap in the grass still; the crown reads as a separate stencil behind the branches. Sound: the
shake is about 4 s of dense noise up to 17 kHz, the loudest sound (peak -4 dB). Words: the museum says the
near figures are black and the far ones grey, but the crown is green.

Fixed for round 3:
- Hooves on the wood: a goat in the tree finds the top of the wood under each hip (`Tree::wood`) and
  stands its front and hind hooves there, its body levelled between them; a hoof with no wood under it is
  gathered onto the fork the goat stands at. A perch is only where wood takes both front and hind hooves,
  near level (`Tree::seat`); the crown's top, all twigs reaching up, gets a few level, gently arched boughs,
  as an argan's flat, grazed top has, so the top goats stand on black wood against the sky. A goat turns on
  arrival to stand the way its wood runs, turns to fruit only where it can, and no longer stands about or
  browses at a fork. The splayed legs were the leap's pose shown after it ended (the drawing read the toy's
  clock, the leaps the herd's): the figures now keep the herd's clock.
- The branches bend under the goats: each node sinks under the weight on it or beyond it, the thinner the
  more, on a spring, so a landing bounces.
- The shake: a drag holds the crown and it swings with the finger either side (about 100 px at the tips),
  springing back and ringing when let go; leaves are shaken loose and flutter down to lie on the earth.
- No sea: below the horizon the glass is a hazy plain painted wet into the sky's last stroke. The thin
  bright line under it was the shader reading the rise's soft rim as leaves; the crown no longer uses that
  channel.
- The crown is grey: its plate rides on the middle runner, one even grey for all its clumps, as the museum
  says (the nearest black, the farther ones grey).
- The fruit's gel is lit by the glass where it hangs, not by the sun's paint: fruit before the sun stay
  separate olives.
- The lying goat chews in bouts, looks up now and then, tosses its head at each spit; every goat flicks an
  ear now and then. Seedlings are young argans: a crooked stem and a small flat crown.
- On the ground, goats stand, lie and graze on six marks well apart (two rows of three); grazing goats
  mostly stay on their mark; a goat that finds no mark clear stays up the tree; they walk faster.
- Sound: the shake's patter is fewer, softer ticks through a low-pass (little above a few kHz), half as
  loud; the loudest second of the shake film now peaks near -8 dB, the rest of the toy as before.

## Round 3: ships

Ship: yes; it could be shown without a caveat. Polish worth doing: the goat at the foot of the trunk stands
below the black ground line with its back against it, as if hung from the line; the trunk's foot is a flat
rectangular slab with a square notch on its left, rather than flaring into the ground; the shake's
broadband noise burst (about 0.6 to 4.2 s, up to about 17 kHz) is still the harshest stretch; goats on the
ground graze through seedlings. Also noted: at one frame a second over 24 s the lying goat still looks still.

Fixed after round 3 (the last round: polish only, so the loop is closed):
- The ground's marks are lower on the earth (front row about a metre in front of the ground's edge, the back
  row near the bank), and nothing on the ground (fallen fruit, spat stones, a goat's spot) lies nearer the
  edge than that: a standing goat's back is well clear of the line, its hooves on the earth before the trunk.
- The trunk's foot is drawn from the trunk's own edges, curving out into two roots that thin to points along
  the ground's edge; its sole hides inside the line, and the trunk's first stroke starts inside the foot,
  so neither a slab nor a notch shows.
- The shake's leaves: a lower band and two low-passes in a row; the shake's second and a half now has no
  more energy above 4 kHz than the rest of the film (about 0.1 % of it).
- A spat stone comes up only away from the marks where goats stand, so no goat grazes through a seedling;
  the two already up stand between the rows.
- Not changed: the lying goat's chewing (bouts with looks up and head tosses) reads in a film, not at one
  frame a second.
