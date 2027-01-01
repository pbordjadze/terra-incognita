# Flying Fish: critics' log

Each round a fresh critic judges the toy from its film and stills only (not the code), with the verdicts
before it. Under each verdict, what the maker changed.

## Maker's own look, before the first critic

From the film and stills only:

- **First:** a cream card sky with a flat orange sun and paper clouds, a flat turquoise far sea with dashes,
  a cobalt cutaway of the water, a small blue fish gliding with its fins fanned; a black frigatebird above.
  Reads as a 1960 graphic cartoon, not a mobile game.
- **Weakest:** the water under the surface is a large empty blue, and the dolphinfish is mostly off the left
  edge, so half the chase is unseen until it strikes.
- **Change (round 0, the maker's one fix):** the camera moves the fish right while the dolphinfish is close
  behind, so the hunter is in the picture before it strikes; a far shoal in the deep; then in closer (9.5 m
  across instead of 11) with the sea line lower (two thirds down), so the animals are larger and the empty
  water smaller. Also: the fish's shadow on the water, to read where it will come down.
- **Still open, as a critic would see it:** the pull back at a round's end is small on a phone (the floats
  are dots); the score is only the floats, and a reader may not see that a raised pennant counts; the taxi's
  wake is faint; the sound can't be judged from stills.
- **Ship:** for a fresh critic to say.

## Round 1 (a fresh critic, from the film and stills)

- **Verdict:** ship no. Lovely at first (the cut-out frigatebird, the sun's ring off its fill, the gaudy
  dolphinfish, the paper), then: the fish small in a thin middle band, the top 40% empty sky, the bottom a
  dark slab. **Weakest: the game is hard to read.** The crests are low swells with nothing to time against;
  a good skip leaves a few dots and a small ring; the floats scroll off before anyone knows they're the
  score; the chequered flag means nothing. Ranked: (1) crests readable ahead, a good skip a big splash, a
  squash and a beat; (2) the catch lands (a splash and a held frame), the flag replaced by something from
  the world; (3) the frigatebird a real threat; (4) reframe, use the deep band; (5) Speightstown specific.
  Words: one verb for the release; "further from a crest" ambiguous; "Claves on the clave" clumsy; the
  museum's boat line a brochure's. A stray dark dot at the pitch's left edge.
- **Fixed, weakest first:**
  - *A hit lands.* A tail dropped in on a crest now stops the world for 0.13 s (the cels and the sim held),
    squashes the fish flat and lets it spring off stretched, knocks the rostrum (the stack jolts), bursts a
    printed sunburst behind it (two cut stars, pale and orange) and twelve spokes of spray and a spreading
    ring in front, at once (the drawing is redrawn on the hit, not at the next twelfth), with the timbal's
    rimshot, the bell and a tres chord and a firm tap. An ordinary touch is a small squash and a ring.
  - *A miss is different.* Coming down without the tail: a column of water stands up and falls back, its
    bubbles come up after, and a conga's open tone falls away (a bloop).
  - *Crests readable.* The top of each big swell, exactly where the tail counts as on a crest, is painted a
    pale shoulder, and the foam curl on each crest is larger; the fish's shadow shows where it will land.
  - *The catch lands.* A held beat of 0.45 s in a jagged burst of ink with a red star inside it, the fish in
    the dolphinfish's jaws (or the bird's) until the beat is over, the rostrum knocked.
  - *The score reads as a score.* A line of pennants across the top of the card (where the sky was empty):
    each float passed hangs one in red, the newest swinging and cut larger for a moment; the best round's
    count waits in plain outline, and past it they are gold. The chequered flag is gone: a Speightstown day
    boat rides at the best round's distance, its fisherman's gold flag the mark to beat, waved once you pass.
    The fish playing by itself no longer sets the best.
  - *The frigatebird a real threat.* Its stoop now leads the fish for its drag and steers most of the way
    down, so a fish that flies on high is taken (seven of eight in the test); holding tips the fins and the
    fish drops to the water, where it can't be taken (at most two of eight, when it was very high). The
    pilot ducks from the fold, so the attract shows a stoop missed.
  - *Reframed.* In closer (8.5 m across, not 9.5), the sea line at 60% down, not 67%; the pennants fill the
    top. *Speightstown:* St Peter's church with its square battlemented tower and red nave roof, the jetty on
    its piles, three day boats moored off it.
  - *Words.* "let go to fly" in both the demo and the rules; the crest told plainly ("faster if its tail lands
    on a wave's pale crest"); the duck and the score each get a line; the sound's label rewritten; the
    museum's place line made dry, not a brochure's. "The rules are above." stays the last line (the app's
    convention).
- **Left, and why:** the deep band stays as it is (the shoal lives there; the frame's new height leaves a
  quarter of it, not a third). The pull-back still makes the floats small: the pennants now carry the score,
  so it no longer has to. The stray dark dot is the print's dirt (`camera.wgsl`: dust on the print is black,
  now and then), as intended. The cel process is unchanged: held drawings on twos, the paint off its ink and
  the card's gouache are already there, and a still can't show the twos.

## Round 2 (a fresh critic, from the film and stills)

- **Verdict:** ship no, but close ("a framing and readability pass, not a rebuild"). Fixed since round 1:
  the skip's sunburst and beat, the catch held (the run back along the floats the best moment), the flags,
  the frigatebird a threat, the words. **Weakest: you can't see what to time against**, the crests only
  slightly paler bands on low swells. Ranked: (1) bold, readable crests ahead of the fish; (2) the action
  and horizon up (it was at about 43%), the dark bottom given a job (the dolphinfish's shadow rising);
  (3) the rules' boat never seen in the film: show it or cut the line; (4) the frigatebird flying through
  the bunting; (5) something specific to Speightstown. Words: the switch said taxi, the rules skim; the
  outline pennants at a new round didn't read as the best to beat.
- **Fixed, weakest first:**
  - *Crests to time against* (`crests.rs`). The wind sea the tail is timed to is now one wave every 15 m
    (it was the 34 m swell, longer than the picture, so a crest was never seen coming), and a little
    steeper; a long 38 m swell heaves under it. Each crest has a whitecap cut from white paper on its peak,
    its lip curling forward with the sea and the spindrift blown off it, and the zone where the tail
    counts as on a crest is a bright shoulder of lit water streaked with foam, deepest under the peak. Over
    one, a white ring goes round the fish's shadow: drop the tail in now. The fish sits further left
    (42–60% across, not 55–80%), so the next crest shows ahead.
  - *Reframed.* The sea line at 49% down (60% before), the horizon at about 36% (43%), the world 10 m
    across (8.5) with the animals drawn larger so they keep their size. The deep band starts higher and
    has a job: while the fish is in the air the dolphinfish follows 4.8 m deeper, its paint dulled toward
    the deep water, and rises for the take as the fish comes down (the shadow rising); a second layer of
    the shoal lies at the picture's foot, the sun's shafts reach further down.
  - *The boat seen.* The film starts from a kept best of 110 m (`"restore"`), so the four pennants in
    outline, the gold flag and the boat at its spot are on screen from the first frame, and the round
    passes the boat (the fisherman waves, the pennants past it gold).
  - *The best to beat reads.* The outline pennants now end at the fisherman's own gold flag hung on the
    line, waving once passed; the rules say "The empty ones up to the gold flag are your best to beat; a
    boat flying that flag waits at the spot."
  - *The frigatebird* rides at 7 m, not 9.5, under the pennants' line.
  - *Speightstown:* a row of chattel houses (small gabled wooden houses, each its own colour) either side
    of St Peter's, by the jetty.
  - *Words:* the switch is "Skim on the tail", the verb of the demo and rules; "white crest", not "pale".
- **Left, and why:** the bottom quarter is still mostly dark water with the shoal and the following
  dolphinfish (the picture is tall and the sea must be deep enough for the follow to read); filling it
  more would crowd the one thing to read, the crest line. The hit's held beat stays at 0.13 s (the
  critic found it landed). There is no words check script on this base (`tools/toys/words_check.py` is
  absent); the lines were held to its limits by hand.

## Round 3 (the last: a fresh critic, from the film and stills, and the playtest bots)

- **Verdict:** ship yes, all polish. Fixed since round 2: readable crests, the horizon up, the boat, the
  frigatebird under the bunting, one verb, the pennants to beat. **The one must (the playtest bots): holding
  pays.** A thumb that only held went about 30 s and a median 450 m, against 120 m for swiping and 15 m for
  taps. Polish: give the deep band a job; the gold pennants past the flag unmentioned in the rules; a loss at
  10–11 s (the bunting reset with no catch seen); something of Speightstown (fishing boats on the beach);
  stray dots at 28–29 s; the museum's ICAIC line a brochure's.
- **Fixed, the must first:**
  - *Skimming tires the fish* (`game.rs`). The fish has a vigour that skimming spends (0.55 a second) and
    flying gives back (0.4 a second; swimming barely, 0.08): a tired tail sculls weakly (at a quarter of its
    push when spent), so it can't get up to the speed that outruns the dolphinfish, and once spent it lies
    in the water a moment longer. Held down, it tires inside two seconds and is taken. The new test
    (`holding_down_does_not_pay`) plays eleven seeds with everything on: a holder's median is 38 m, a thumb
    that lets go and drops the tail on crests 287 m (it was 387 against 221). The fish playing by itself
    flies as before (median 189 m; `the_pilot_flies_a_fair_round`). The rules' first line says so: "It can
    skim only for a moment: held on the water, it tires."
  - *The loss at 10 s.* It was the first touch: a touch while the fish played by itself reset it under the
    surface, so the round vanished with no catch. Now the reader takes the fish over as it is, in the air,
    and the count starts from there (`Game::take_over`); the swell eases to its new size rather than jumping.
    The start plan is retimed to the new game: taken over in the air, a crest, the bird's stoop ducked onto a
    second crest, the gold flag passed, one more flight, then down without a hold and the dolphinfish's catch.
  - *Gold pennants told:* "past it the pennants hang gold" (on purpose: gold is past your best).
  - *Speightstown:* a strip of sand beyond the chattel houses with three open fishing boats drawn up on it,
    a white stripe at the gunwale, the masts laid along them.
  - *The stray dots* are the print's dirt, as meant, but now in about one frame in seven, not two in five.
  - *The museum's line:* "ICAIC's animation department, founded in 1959; its first films took their look
    from Cuban posters and political cartoons."
- **Left, and why:** the deep band stays: since round 2 the dolphinfish follows there in the dull deep paint
  and rises for the take; more in it would crowd the crest line, the one thing to read. The hit already holds
  its beat, bursts its sunburst and sounds at once (the critic found it landed), so it is unchanged.
  Still no words check script on this base; the lines are held to its limits by hand (rules ≤ 200 chars).
