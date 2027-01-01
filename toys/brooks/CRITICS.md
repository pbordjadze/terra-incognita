# Brooks Falls: critics' log

This builder's session had no way to start a fresh critic (no subagent tool was available to it), so no
round below is a fresh critic's: each is the maker's own look at the full-size shots, contact sheets and
films, written in the critic's shape and marked as the maker's. A fresh critic is still owed before merging.

## Round 1 · 2026-12-03 · build fed6533 · the maker (not a fresh critic)

- **First:** a clay painting, lit from the left, every press ridged: lilac overcast sky, a violet ridge,
  spruce, a white falls across the middle; a big brown bear on the lip with a red fish already in its jaws;
  a second bear's head in the churn below; red fish arcing up the white water.
- **Weakest:** the pool bear going under: its head sank below its own shoulders and showed through the
  foam as a striped log with eyes, then as a face under a white wig. Second: the lower third of the screen,
  the pool, is empty dark water.
- **Change:** a bear going under should simply be gone under, with broken water where its head was; the
  pool should hold the fish waiting to jump, as it does in July.
- **Couldn't judge:** the FM score and the roar by ear; the boil at twelve drawings a second on a phone;
  whether a finger finds the bear to drag.
- **Also:** the sockeye's olive head on its scarlet body reads at a glance as a chili pepper (true to the
  fish; left). The sky's ridges read as knitting in places.
- **Ship:** no, until the pool bear is fixed.

**Maker:** the pool bear's head is no longer drawn once it is half under; a ring of broken water stands
where it went down, and it comes up with a fish about half the time. Nine dim sockeye shapes now hold in
the pool, nosing up toward the falls and drifting. Earlier in the same build, from the maker's own first
stills: the lip bear went from a front view (it read as a head under a barrel) to side on, facing the
leaps; its snout lost a pale "bun" that read as a hot dog; the canvas's ridges were halved and made to vary
press to press (they read as corduroy); the view moved in (44 cells a metre) so the falls fill the middle
of the screen.

## Round 2 · 2026-12-03 · build after fed6533 · the maker (not a fresh critic)

- **First:** the same painting; the bear on the lip with a sockeye in its jaws, fish arcing; below, dim
  red-brown sockeye shapes holding in the pool and nosing up toward the falls; the pool bear's head, then
  only its dark back with white water heaped where its head went under, then up again with a fish.
- **Weakest:** the lip bear spends most of the time holding or eating, so the snatch itself (a lunge, the
  jaws on a fish in the air) is a short moment in a twelve-second film. The olive-and-scarlet sockeye
  still read as chili peppers at phone size.
- **Change:** none taken this round beyond polish; the two above are left for a fresh critic and the
  owner's look.
- **Couldn't judge:** the sound by ear; the clay's boil on a phone; whether "Bears hold the best places"
  off (both bears walk off the falls within seconds) reads as a rule or as the bears leaving.
- **Ship:** yes, pending a fresh critic.

**Maker:** two rounds running of only polish: calling it here, with the reason that no fresh critic could
be started from this session; one is owed before the merge.

## Round 3 · 2026-12-03 · build after 83e719a · a fresh critic (stills and film only), the maker answering

- **First:** the place reads at once.
- **Weakest:** the leaping sockeye read as red chili peppers (upright red sticks, a green stalk); the lip
  bear holds the same fish in the same pose from 0 to 5 s and again from 7 to 11 s; the Gratz process
  isn't visible (an even embossed relief over flat cut-outs reads as a texture filter); two dark vertical
  ovals on the falls read as nothing; the pool bear is a head on a disc and shows as a white ring when it
  dives.
- **Sound:** fine (mean −16, peak −6).
- **Ship:** no, until those are fixed.

**Maker:** the sockeye are drawn as fish now (`sockeye.rs`): a spine bent along the arc they fly (the
path's own curve, shown harder) with the tail beating, a forked tail, the anal and dorsal fins, the
humped dark back outside the bend and a pale belly inside it, a big olive head with its gill line,
snout, pale hooked jaw and a ringed eye, every press turned along the spine. The lip bear lunges for each
fish it tries (its head thrown toward the fish), lifts a caught one, chews it three times (the jaw working,
the fish getting smaller) and throws its head up to swallow, then waits three to eight seconds before
the next. The hand now moves the clay before it presses again: a bear's fur is dragged after its head
and body wherever they moved, a leaping fish drags the water's clay up behind it, and a landing fish or
a bear going under or coming up pushes the clay out from where it hit in strokes all round, then the
painter lays it back over a few frames. The two ovals are boulders breaking the lip, lit on top, the
sheet parting round them. The pool bear has a back's hump, two shoulders and forepaws braced at the
waterline under a head set low; ducking, it tips forward until only its wet back rolls over, with
spray and the clay pushed out; the ring is gone. Also: the frame's painting moved to a thread of its own
natively (the update hands it a copy of the falls and sends the finished picture to the GPU a quarter at
a time), so the chaos check's 1-in-100 frame is 0.14 ms at a load of 18 on four cores (budget 8).

**Dec 28, before the next round:** the round 3 fixes above are all in the build (checked against fresh
renders of every plan); merged main; the rules page points up to its switches. Evidence for the next
fresh critic is a fresh render of the same plans.

## Round 4 · 2026-12-28 · build 8ee3665 · a fresh critic (stills and film only), the maker answering

- **First:** the place reads in a second; pretty, busy, a hand-made-tapestry palette.
- **Weakest:** the sockeye hang head-down in the air (green head at the bottom), so they look like they
  are falling, or like chili peppers; at a phone's glance the leap doesn't read as upward.
- **Fixes, ranked:** (1) the climbing half of the arc head-up, and lasting longer than the fall back;
  (2) the pool bear's dive: half under it is a brown dome with white dots (a cookie), then only a thin dark
  line for a second: a visible splash or boil where it went; (3) the Gratz process still reads as an even
  embossed relief; trees and ridge hardly change frame to frame; you never see clay smeared or colours
  bleeding: show the repainting; (4) with every leap clearing, fish pile up on and behind the lip bear's
  legs: it looks like a glitch; (5) the pool's fish are flat inert leaf shapes.
- **Words:** the place card's bear safety talk is brochure-like and off subject; the DX7 card says "at the
  Deutsches Museum" but links to Google Arts & Culture. "The rules are above." stays.
- **Ship:** no, close.

**Maker (the last round):** (1) a leap climbs on half gravity and falls back on 1.7 times it
(`falls::RISE_G`, `FALL_G`: the climb about twice as long as the fall, the eye holding on the fish going
up), and the fish is posed head up all the way up, leaning the way it drifts; past the top it keels over
sideways as it drops, never head first (`figures::salmon`). (2) The pool bear goes under fast (its head
gone by half under, the shoulders soon after, no back left showing), and where it went the water boils:
a heap of foam presses turning over each other on a shadowed foot spread over the pool, the dark of the
pool opening between them, spray spurting up while it is down and bursting as it comes up; spray is drawn
out along its flight and is gone once it falls back into the pool. (3) The still parts are worked over
every frame (`rework.rs`): short strokes drag the sky along with the wind, pull the ridge's violet into
the sky and the sky into it, push the forest's dark up into the ridge; one place at a time is worked
harder, a finger circling there for one to two seconds; a gust crosses the far bank every five seconds and
each spruce it reaches is pressed again bent over; the painter lays it all back a little each frame, so
it stays the place but no two frames are alike. (4) A fish over the lip swims on into the slack water
behind the lip bear (pressed before the bears), fanning out, shrinking and going down out of sight in 1.2
s. (5) The pool's fish are sockeye pressed as fish under water (the leaping fish's own shapes, the
river's colour over them), nosing up toward the falls, tails working, surging and slipping back, now and
then darting aside. Words: the place card is now the bears' July at the falls (the park's FAQ: a big male
"will sometimes catch and eat more than 30 fish per day"); the DX7's link reads "See it on Google Arts &
Culture". Checked in full-size frames of every plan. Four rounds: the loop is closed here.
