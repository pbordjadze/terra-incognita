# Dragon Boats: critics' log

Each round a fresh critic judges the toy from its frames and films only (not the code), with the verdicts
before it. Under each verdict, what the maker changed.

## Round 1

- **Good:** lovely at once and moving in the first second: jointed see-through dyed figures, a patterned
  river, scalloped clouds, a red pavilion; the crews pull in visible waves.
- **Weakest:** nobody can tell who is winning, or which paddler is theirs. The boats stay almost level for
  40 s, only the scenery moves, and no finish arrives. No paddler is marked as a phone's own.
- **Fixes:** make the gap between the boats the show and build to a finish (a flag taken, a banner, the
  crowd erupting); light the room's own paddlers in each phone's colour; move the phone's feedback into the
  drum and the paddler, its type too small; the style against the leather figures (blank bald faces where
  the figures have carved profiles, an opaque black crowd, hills as soft blurs); cut the lattice band at the
  foot, and on the phone alone the bows and sterns are cropped off.
- **Sound:** only a steady drum, about −18 dB, in the room's film: no crowd, splash or gong, and the beat
  doesn't change with the race.
- **Ship:** no.

**Maker:** a 100 m race of about thirty seconds, the view following the leader, a course strip along the
foot where the lattice band was, each lane's standard pulled down at the finish, the winners' banner with
their phones' flags, firecrackers and the crowd thrown up; a crew's spirit following who pulls, so an idle
phone loses and any try beats it (alone, an undrummed boat loses narrowly). Each phone's paddler wears its
dye and a back flag with its sign and a hollow carved face; the village's faces are solid with painted
features; joints cut as spoked wheels; the hills a cut set piece, both crowds dyed hide cut through, the far
bank lifted above the far boat's heads; the paddle held ahead of the face. The phone shows one big word, a
ring closing to the beat and its paddler; alone upright, a whole boat fits the width. The sound adds the
gong's start, each crew's splashes, the hull's surge and the bank's shout when a crew lands as one, the
crowd's roar rising toward the line, the drummers' pace climbing to the finish, cymbals, suona and
firecrackers.

## Round 2

- **Good:** two long patterned boats and twenty rowers pulling, a crowd under parasols and hills behind;
  plainly a race from the first frame: a boat out of step falls back and the gap opens. Clear from a sofa:
  two colours, two boats, who is ahead. The phone is one huge drum with one word on it. Sound balanced, a
  steady beat, a bright burst at the win, peak −3.7 dB.
- **Weakest:** the layers fight: trees seen through the hills, one boat's flags and poles crossing the other's
  lane, the winners' canopy landing on the treeline with a pole down through both boats. (The critic read
  the hide as cut paper and asked for opaque pieces; the figures are dyed translucent hide, true to the
  leather, so they stay translucent, and the complaint underneath, pieces showing muddily through each
  other, is what was fixed.)
- **Fixes:** a clear depth order, each boat's flags in its own lane; stage the win clear of the boats; on the
  phone, the words collide with the drum's rim and its timing dots; alone on a phone the race is a thin strip
  and the green boat cut off at the left; the crowd band and course strip along the foot too heavy.
- **Ship:** no, close.

**Maker:** separate pieces still multiply where they cross (two hides), so the staging keeps them apart, as
the spoked joints do within a figure: each lane is its own strip of the screen, its crew, back flags, held-up
standard and finish post no higher than the lane allows, and a post is let down into the water once its
standard is taken. The far bank is one set piece (hills, temple, willows, crowd) and the near bank another,
each part laid over the one hide, not through it; clouds behind the hills, taken off when the banner comes
down; the banner hangs on the far bank above the far lane, no pole. The phone's words stand outside the
drum's ring and spray, its paddler smaller below them. Alone upright, the view follows the reader's red boat,
cut a little larger. The near crowd is a low line of heads on a strip of ground, the crowds' tiles standing in
one long ground piece (no steps or seams), and the course strip is a thin line with the two wakes.

## Round 3

- **Good:** a festival frieze moving at once, read as a race in the first second; the patterned hide reads
  as real cut-out animation, not a filter; the drifting pavilion and the winners' banner a surprise. From a
  sofa the boats, the leader and the course strip read well.
- **Weakest:** the phones speak in words, not feel (READY, PULL, IN TIME, EARLY, LATE, an undecodable CHECK,
  YOU WON); in the room's film the third phone shows WAITING, then switches to the solo race mid-race, as
  if that player dropped out.
- **Fixes:** let the drum carry the judgement, one word at most, CHECK gone; a third phone on a seat or
  plainly on the bank, never in a solo game; alone on a phone the dragon heads cropped; the win landing on
  the phones as more than words; your own rower easier to spot from a sofa.
- **Sound:** healthy (mean −18 dB, peaks −4 dB), a swell near the finish; drum and paddle hard to tell apart.
- **Ship:** no, close.

**Maker's last fixes** (the loop closed at three rounds): the solo switch was the toy following the line's
role: a phone that leaves a room, whose lost line gives up, or that a full room refuses is `Role::Alone`,
and the toy drew the solo race for it. Now what a device shows follows what it showed before
(`shows.rs`): a phone that was round a big screen goes to the bank, its flag still, its drum quiet, ON THE
BANK, and only a tap of its own starts the solo race; `shows.rs`'s tests run a line through a leave, a full
room and a drop, and `plans/bank.json` films it. (The WAITING was the other phone, its line dropped on
purpose for the plan, and it comes back to a bench.) The phone's words are gone but one: READY on the line,
PULL while the strokes aren't yet in time or the phone is still, nothing while you pull well, WON or SECOND
at the end; the drum judges instead: in time its head flashes your dye, a ring of your dye on its rim and
spray thrown off; early or late the head dulls, a small shake and your sign where you struck; a check
bruises and splits the head and shakes the drum hard, with the haptics as before. When your boat wins, the
drum rolls in your dye, spray bursting from it again and again, your paddler shakes his paddle overhead,
the crew's shout comes from your phone and four beats of a roll go through your hand, the last heaviest.
Alone upright the view is cut a little smaller and set so the dragon's head and the sweep oar both fit, and
the camera moves with the boat as well as easing to it, so a boat at speed no longer runs its head past the
glass. On the big screen each room paddler has a sun of their dye behind their head, flaring as each of
their strokes catches, so you find yours by pulling.
