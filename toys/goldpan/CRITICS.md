# Gold Pan: critics' log

## Maker's own look, before the first critic (Dec 28, 2026)

Judged from the renders (`plans/start.json`, `shake.json`, `touch.json`, `pass.json`, `switches.json`)
against the brief and the Mutoscope's description; no fresh critic could be spawned from the builder.

- First renders read as a vector illustration in sepia, the sand as beads ("a field of dots"): the scene now
  tells the print each surface's grit and sparkle, so sand, rock and wool get a photograph's fine texture,
  and the sand and black sand are drawn as soft films.
- The creek's stones read as bubbles: now flat cobbles softened by the water.
- The card's flip squeezed the whole picture at a card's first instant (a bug): fixed; its darkening was
  over the photosensitivity limit at 14 cards a second, now gentle (1 flash a second at most).
- The poke read as a cartoon bomb: now a slumped drawstring bag with a frill and a hanging thong.
- Left open: the hands are still simple shapes; the rock band is broad and plain; the water's edge is a
  straight line across the pan.

## Round 1: a fresh critic and a fresh code reviewer (Dec 28, 2026)

Critic, from the film and stills only: the cleared pan (black sand and gold) is the best picture and true,
and shake, tip, gold is satisfying; but the gold reads as glowing points of light, not heavy metal, the
payoff is small (the scale and pokes tiny, the bottom 40% a dead bank), the loss when tipped too soon isn't
seen, it doesn't read as a Mutoscope (no flip, no card edge, the gravel and the hands drawn, the hands grey
mittens), and the water's edge is a hard white line like a glitch. The washes' sound reaches 17 kHz like
static. "Or rub, then drag": rub where? Ship: no.
Reviewer: the held position went stale at a round's start (a phone picked up at 35° was a full tip); the
tip read only gravity's x and y; a sound rate of 0 would fill the voices with NaN; the point size unclamped.

## Round 2: a fresh critic and the playtest (Dec 28, 2026)

Critic, from the film and stills only: the goal and the effort read now (the loss into the creek shows, the
pokes differ). Still: the payoff is small (the scale in a corner for about 3 s, the gold a few specks, the
poke small, the bottom 45% a dead beige bank); the gold still reads as glowing beads; the middle of the
round is the same crescent sloshing; the Mutoscope reads as a filter (no card edge or flip judder seen); the
washes reach 17 kHz like static; mitten hands. Fixes, ranked: the weighing as the climax, big, the gold
poured visibly onto the scale's pan; gold as heavy flakes and a nugget with hard glints; each wash visibly
taking a layer; the Mutoscope visible (card edges, judder, the card's own photograph); the pokes clearly
each player's, side by side.
Playtest (touch-only bots, round-1 build): an untouched pan ended with more gold (111) than a swiped (51) or
flailed (65) one: an untouched pan must keep its gravel and score little, a played one beat it clearly.

As built for round 3: an unwashed pan's gold stays in the dirt (`Pan::clean`); untouched pans now weigh 0,
a careful one all its gold, a rash one almost none (`round.rs` test). A tap knocks the pan (a shake, a jolt,
the card repainted at once). The camera closes in on the gold in the crease, follows it down to a larger
scale it is poured onto flake by flake, and draws back. Gold drawn as dull bent platelets with a small hard
glint, no glow, the print's halation tighter. The washed pebbles stay on the creek's bed past the lip, a
tailings heap that grows wash by wash. The old hand's washes each differ in length, lean and side. Cards
show their cut sides, land on the stop with a jolt in a longer flip, and carry their own dust and scratches.
Pokes larger, side by side in the shot, tallies burnt deep on a pale patch; the player's own empty poke
waits in its place while they pan. Washes low-passed twice under 2 kHz. Fingers parted at the rim.
Dip and tip: a tip pours the pan's water out and a level pan fills again, so a wash takes a layer (five or
six to the black sand, where one took it all and the middle of a round was the same crescent sloshing); a
pan down to the black sand, or held still six seconds with much of its dirt gone, is weighed. The held
position no longer chases a tip made just as a round starts (found filming the passed round).
