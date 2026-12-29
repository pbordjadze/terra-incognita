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
