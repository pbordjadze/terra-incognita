# Beigoma: the critics' rounds

## Round 1 (December 29, 2026): ship no

The critic, from the start film and four stills only:

- The fights don't read as fights: the tops should really collide and one be flung over the bed's rim
  (that is the game); clashes should be vivid in the cut-paper style, with sound.
- The tops are too small on the phone (390×844) and the iPad.
- Whose turn it is must read at a glance from both sides: the mover's side, their hand and cord wound
  and lifted.
- A stray vertical line in the stills.
- The taken top should move to the winner's side and stay there as their keep.
- And the batch's common list: an ending that reads, the self-play lively, the strength and taking a
  seat explaining themselves, something happening in the first second, the rules said plainly.

What was fixed (commits after `e6d420ad`):

- **Fights.** The cast corners bite as two tops meet (`physics.rs` › `bites`, `corner`): square on they
  strike hard, on a flat they glance, and the blow is thrown off the line between them, so a fight ends
  with a top flung over the rope (it flies, tumbling and lifted toward the lamp, clear of the staves, and
  comes down on the stones in a puff of dust) or grinds on to the first to fall. Two thirds of random
  rounds now end over the rim (`--example rounds`). A hard blow lays a jagged cut-paper burst under the
  sparks for a drawing or two; the sound adds the iron's clank under the ring, the sheet's snap at the
  rope and the top's clatter on the stones; the phone thuds as it lands.
- **Bigger tops.** A smaller tub (16 cm) on a bigger share of the table: the tops are about 70 points
  across on the phone (from 43) and 120 on the iPad; the hands are capped so they don't swallow the edge.
- **Whose turn.** Each player kneels on a straw mat at their edge, lit pale while they are still to
  throw and in shadow once their top is in; their hand is lifted (bigger, its shadow further off) with the
  cord wound round the top, higher the more cord is on. At a match's end only the winner's side is lit.
- **The line** was the film's scratch (`camera.rs`): gone.
- **The keep.** The loser's top is carried to the winner's heap by their hand in the toy's own play too,
  and stays there; the toy plays itself matches to three, its marks by each player's clogs.
- **The ending.** A match won sets every top the winner took out in an arc on the canvas before them,
  their side lit and hand up, the loser's dark, the marks beside (`plans/ending.json` restores a match one
  round from its end, made by `--example ending`).
- **Self-play** throws within a second of a round's start (the hand winds faster), a round's result
  stands 2 s; the film opens on the first clash, a top flung out in its first 0.3 s.
- **Words.** The rules in four plain lines (73 words), ending "Each rule can be switched off. The rules
  are above."

Left: the strength is still read from the toy's hand (bigger, a lower top each tap) and the rules line, not
a figure of its own; taking a seat is said in the rules, with no drawn invitation.

## Round 2 (December 30, 2026): ship no, close

The critic, from the start film and the stills:

- The ending didn't say who won: the haul was set out back in the bed, and a black-and-cream triangle by
  the tops read as a play button (and a faded one in the iPad still's corner).
- The start film's 12 s had the tops only nudging and drifting apart: no knockout over the rim in its first
  seconds.
- The spark appeared a top's width away, in the gap, before the tops touched.
- The 王/大 tokens by each hand didn't read as tops won: they should be a heap of real tops, the right way
  up for their owner.
- The tops didn't look spinning at 16 a second.
- Words: "Each rule can be switched off" read oddly; and still open from round 1, the strength and taking a
  seat had no drawn invitation.

What was fixed (commit `065c33ab` and after):

- **The ending** (`keep.rs`). Once the last round's top is carried in, the canvas is bare: the winner holds
  their own top up over their hand, and every top they took is lifted out of their heap and set down face
  up in a row at their side of the tub, the right way round for them; their mat lit, the loser's dark, its
  hand drawn back empty. The triangle was a top lying on its side drawn as a cone's profile (`lying`, which
  also made the faded one: a top knocked onto the stones): every top lying still is now a tipped coin, its
  face tilted and squashed, its iron side showing as a band (`figures::tipped`).
- **The start film.** The table's opening seed is chosen by `--example opening` (it plays the toy by itself
  from many seeds and lists every knockout, when and which way): the tops land, meet at 1.1 s, and the black
  one goes over the near rim, tumbling, and down on the stones by the near mat by 1.5 s; again at about 5.5
  and 10.6 s.
- **The blow where they touch.** The physics' clash now carries where both tops stood; for the one exposure
  after a hard blow the two are drawn there, touching, the burst between them. After it the sparks fly off
  from that point and are gone in two exposures.
- **The heaps.** Tops won lie heaped by the hand, overlapping and tipped every which way, each a real top's
  face and side, the character upright for the keeper.
- **Spinning at 16 fps.** The cast character smeared round the way it turns (three copies, each fainter and
  a step back), two swept strokes chasing round the rim, the face wobbling a step further round each
  exposure, and a fast-sliding top leaves a paler copy of itself behind.
- **Taking a seat and the strength** (`invite.rs`). A child's hand print breathes on every mat the toy is
  playing; the toy's strength is one, two or three small tops by its hand.
- **Words** (85): "To play, touch the hand print on your mat, circle a finger to wind the cord, then flick.
  The small tops by the toy's hand show how hard it throws; tap its hand for more." and "The rules are above.
  Turn a switch off to play without it."
- The ending plan was regenerated for the new seed (speed 1300, aim -300 in `plans.py`): the near player's
  throw knocks the toy's top out at 5.5 s and the match is theirs, 3–1.

Gates on its own target: tests (35), chaos seeds 1, 2, 3 and `--deep` 11 ok (frames 0.03 ms 1 in 100),
listen ok, flashes ok on every plan, wasm32 lib builds, regressions none.

## Round 3 (December 30, 2026): ship

The critic said ship, with polish: a match's end should be clearly bigger than a round's; the toy's
strength cue (tops about 10 px by its hand) was too small to read; the last rules line read oddly; and the
film's hiss cut out at about 3.6–4.5 s and 7.8–8.6 s.

What was polished after it:

- **The match's end** (`keep.rs`, `band.rs`, `figures.rs`, `table.rs`). Once the last top is carried in, a
  handful of cut paper is thrown over the tub (kami-fubuki), each scrap turning over as it flutters down
  and lying where it lands; the winner's whole haul is lifted out of their heap and raised on the bare
  canvas, in a ring round its middle, bigger and held a little off the sheet, breathing, every one the
  right way up for them and countable from either side; the loser's hand is drawn back empty into their
  lap. The band plays a fanfare, not the round's four notes: a call of three and a long note over a snare
  roll, a run to the top held on its chord, cymbal and bass drum on it. Left alone the toy holds a won
  match 8 s (was 4.5), a round's result 2.2 s.
- **The strength** (`invite.rs`): one, two or three tops stood in a file on the toy's mat, between its
  hand print and its hand, the right way up for that seat, 11–15 points across their radius (were 9 points
  and half under the hand).
- **Words** (83): "The tops on the toy's mat show how hard it throws; tap its hand for more." and "The rules are
  above. Each switch turns one of them off."
- **The hiss** is the tops' scrape on the cotton (`sound.rs`, `hum`), which sounds only while a top spins:
  its gaps are the call between rounds, with the canvas empty. Meant, so left.

Evidence: `start.mp4`, `ending.mp4` (the match's end, with its fanfare), `still-ending.png`,
`still-strength.png`.
