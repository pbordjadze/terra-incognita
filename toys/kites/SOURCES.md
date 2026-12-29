# Kites: sources

Uttarayan (Makar Sankranti) over the old city of Ahmedabad, Gujarat, India (23.026 N, 72.588 E): two fighting
kites, one flown from each player's roof. Every page below was fetched on December 28, 2026; quotations are
verbatim. What is drawn or invented rather than attested is said under each heading. Nothing here is loaded
at run time: the toy draws everything from code.

## The real thing

**Fighter kites and manja.** Wikipedia, "Fighter kite" (https://en.wikipedia.org/wiki/Fighter_kite):

- "a thin cotton or hemp line is coated with a mixture of finely crushed glass and rice glue"; manja is
  "typically glass-coated cotton strands, used to cut down the line of others."
- Cutting: in release cutting "both parties reel out their lines until one is cut"; in pull cutting the
  flier pulls the line in quickly.
- Control: when line tension drops, "the kite will begin to become unstable and begin to rock from side to
  side"; tension, reapplied at the right moment, steers it.
- The winner's cry: "kai po chhe".
- Kite runners: when a cut kite isn't caught, "the kite belongs to no-one".

**Uttarayan in Ahmedabad.** Wikipedia, "International Kite Festival in Gujarat – Uttarayan"
(https://en.wikipedia.org/wiki/International_Kite_Festival_in_Gujarat_%E2%80%93_Uttarayan): "14 - 15 January
every year"; "the international kite event takes place in Ahmedabad (kite capital of Gujarat)"; "The lines
are covered with mixtures of glue and ground glass"; at night "illuminated kites filled with lights and
candles known as tukals or tukkals are launched".

Outlook Traveller, "Kite fights" (https://www.outlooktraveller.com/explore/just-back/kite-fights), from a
terrace in an Ahmedabad pol: "Both the terraces at Arts Reverie are jam-packed"; "the deadly manja",
"thread covered with powdered glass"; "Bloodcurdling cries accompany each fall"; "No genteel kai poche
here"; "the Bollywood songs blaring from stereos all over the pol"; "It is only after lunch that the action
begins to heat up."

The press has also reported the manja's toll on people and birds (NPR, "Let's Go Fly A Million Kites (And
Watch Them Cut Each Other)", September 19, 2015; found by search, the page refused the fetch): the toy shows
none of it.

**What the toy models, and what it invents.**

- `sky.rs`. A kite flies where its nose points, darting toward where its flier wants it and turning as it
  goes; left slack it rocks, turns and drifts downwind (the instability above). Speeds, turn rates and the
  drift are tuned by eye, not measured.
- *The held line parts* is the brief's rule, as fliers tell it; no fetched source states which of two lines
  rubbing together parts. The mechanism is the toy's own model: wear lands on each line at the place on it
  that is in the catch, counted from its kite, so line let out or pulled in slides fresh glass through the
  catch and spreads its wear thin, while a held line is rubbed at one spot until it parts (1 a spot; 1/160
  of wear a second for each point a second of rubbing). Lines that don't move don't rub.
- *The thumb and its kite.* A thumb flies its kite straight ahead of it, a sixth of the screen's depth
  further toward the other roof (`lib.rs` `LEAD`), so the kite is always just beyond the thumb.
- *The catch.* In the sky two lines cross in depth; drawn flat, two lines from roofs facing each other
  rarely cross. So a kite swept across the other's line catches it (a pech) and both stay hooked at that
  place until one parts or a kite comes back through the hook. Invented, to make the flat picture play
  as the real sky does.
- *The wind.* Each player's wind blows from their own left to their right. A real wind blows one way; the
  picture is folded at the middle (each half is seen from its own roof, as a miniature shows each view
  from its best side), and a single wind would favour one roof. With no wind (the switch), a fighter kite
  can't climb and sinks toward its roof; its line hangs slack.
- The other kites over the city, the black kites (*Milvus migrans*, the city's common raptor) circling,
  the helper with the spool (charkhi), the dyed manja, the patang's colours, the score as papered kites on
  the parapet: drawn, not from a source. First-to-three is the duel's.
- *A slack line.* A line no one is working (the player's thumb off their half) saws nothing, and the glass
  wears it at one place, as an untended line is cut on a real roof. Once a person has played a half in a
  match, the toy never flies it for them: lifting a thumb is losing the line. Invented for the game, from
  the real rule that the line still under the saw parts.
- *The evening wind* (`sky.rs`, `game.rs`). Past 15 s of a round the wind rises, throws the two kites out
  over the middle so their lines must meet there, pulls the lines nearly straight and lets the glass bite
  harder; at 27 s it takes the weaker line: the more worn, or between two worn alike the one hung slack
  longer, or then the first to hang slack. So a round always ends with a winner. Invented, to end a
  stand-off; real afternoons do bring gusts that settle fights.
- *Two kites keep apart* (84 points): two papers can't fly through each other.
- `pilot.rs`: a half no one holds flies itself: it sweeps across the other line, saws, and now and then
  holds still. Invented; a little slower than a hand (its kite is aimed 34 points ahead, about 240 points a
  second). Outside a match it is the toy alive; in a match, a half no one has touched is a weaker pilot
  (slower, holding still more often and longer, its aim looser), so one person alone beats it with effort.

`cd toys && cargo run --release -p kites --example duel -- 120` fights the two pilots headless and prints
each round's length; `cargo test -p kites` checks that a held line parts under a sawing one from five
places, for either seat, and that plain cotton (the glass switched off) doesn't part; `tests/bots.rs`
plays whole matches headless with the kit playtest's thumbs (idle, mash, flail) and a sensible one, over
many seeds: the sensible thumb beats every other and the toy's side, idle never beats flail, the two seats
are even, rounds end with a winner before the cap.

## The look

**The Films Division's cartoon unit, Bombay.** Timothy G. Jones, "Animating Indian production culture: an
interview with animation filmmaker and educator Ram Mohan", *South Asianist* 2:3 (2013), pp. 137–152
(https://www.southasianist.ed.ac.uk/southasianist/article/download/107/1013):

- "the donation from the US Technical Aid Program of an ACME Rostrum Camera, which was soon put to use on
  Bhownagary's miniature painting film Radha and Krishna (1956)."
- "they also sent Indian-born Disney animator Clair Weeks to conduct a training program for prospective
  animators in the unit." "The very first film that we worked on that was a part of the training program
  was called Banyan Deer (1957)… the characters were designed very much with the Bambi characters in mind."
- "We took a princess from the murals of Ajanta, but then somehow the treatment was difficult for people
  who are trained in Disney tradition to suddenly switch to flat painting of Indian miniatures".

**Bhimsain and *Ek Anek Aur Ekta*.** Wikipedia, "Ek Anek Aur Ekta"
(https://en.wikipedia.org/wiki/Ek_Anek_Aur_Ekta): a traditionally animated short of 1974, Films Division,
produced with NCERT, directed by Vijaya Mulay and Bhimsain, "design, animation and creation by Bhimsain";
music by Vasant Desai. Wikipedia, "Bhimsain Khurana" (https://en.wikipedia.org/wiki/Bhimsain_Khurana): he
"secured a job at the Films Division of India as background painter" in 1961, "It is here that he learned the
art and craft of animation filmmaking"; *Ek Anek Aur Ekta* "has had over 500 screening on Doordarshan".

**How it is done here, the long way.** A cel film's two halves are made the two ways the unit made them:

- *The background* (`board.rs`) is painted once, in poster colour, no ink line, and it holds still under
  everything, as a background did on the stand. Its sky is one graded wash, blended wet from a winter haze
  gold at each roof's horizon into a clear, dusty blue overhead, with no edge anywhere (painted as thin
  strips, each blended across its depth into the next), then dabbed with a sponge, a fine mottle a shade
  either way of the sky, the same in every direction. The clouds are seen from below, lit lobes over a
  grey-blue shadow, and drift over both roofs and across the middle, where the two halves' sky is one. The
  old city's roofline (flat-roofed pol houses, a mosque's dome between minarets, a temple's spire) is
  painted flat, two tones a house, toward the flatness of the miniatures the unit was asked for; its far
  row is lost in the haze, a shade off the sky behind it.
- *The characters* (`cel.rs`, `pen.rs`, `fill.rs`) are inked and painted on cels: an ink line traced round
  each shape, then opaque flat paint inside it, each drawing traced anew, so the line of what moves wanders
  a little from one drawing to the next (a third of a point), as hand-traced cels do. The cels are laid in
  four levels over the background: the far kites and birds (and, for a match won, the neighbours on the
  winner's roofs and their kites); the fliers and the score; the two fighting kites (each with a cream
  margin round its paper, so two close together stay two), the ring under each held thumb and its dotted
  thread to the kite; and the snap where a line parts. Each
  level's paint goes down before its ink.
- *Each player's one colour.* A flier's kurta, their kite's paper and the score's kites on their parapet
  are one dye (rani pink, saffron), the kite's chand and tail cream, the manja a darker shade of the same.
  The neighbours' kites are in every colour but those two.
- *The beats* (`beat.rs`). Where a line parts, a cartoon's snap: a jagged star in the cutter's dye with a
  cream heart, inked, that bursts and breaks into its own shards (sharp, where the clouds are soft), the
  cut kite's paper torn off in bits; the black kites near it scatter and drift back. The cut kite fails
  where it can be seen: torn half away, its spine snapped, it flips over and over and falls, smaller, back
  over its own roof. The round's winner flings an arm high and hops; their new score kite lands on the
  parapet with a bounce; the loser's head drops and they haul the limp line in, hand over hand, at the
  chest. A match won: the winner hops on, the helper holds the spool up overhead, and the neighbours pop
  up on the winner's roofs, each in the winner's dye, and put up kites on their own lines in a fan. A half no one holds shows a dashed ring breathing where a thumb would rest, threaded
  to its kite. All invented, drawn as the unit drew a gag. The board is painted a little darker than
  mixed, as three sheets of acetate over it dim it.
- *The camera* (`camera.wgsl`): twelve drawings a second, each photographed for two frames of 24; the
  stand's two lamps, a little brighter in the middle of the field; a colour positive's soft toe and
  shoulder, warm, its blacks a touch lifted; the print's grain; a speck of dust now and then; the print
  weaving in the projector's gate by under a point (none, and drawings at six a second, with Reduce Motion).

Invented: the characters' design (no frame of the film was studied for it; only its credits and the
unit's training are sourced above), the palette, the clouds. No still or clip of *Ek Anek Aur Ekta* is
bundled or copied.

## The sound

One mono track, as a Films Division short of 1974 carried it on its print's optical track (`sound.rs`,
toy-kit `voice::optical::Track`: its highs gone soft above 6.5 kHz, the grain's hiss), the score's Indian
instruments recorded close. Made live from the fight; nothing is recorded or borrowed.

- *A dholak's keherwa.* Wikipedia, "Keherwa" (https://en.wikipedia.org/wiki/Keherwa): "eight beats in two
  equal divisions (vibhag)", its theka "dha ge na ti | na ka dhi na". The drum (a bass head's boom whose
  pitch the palm presses down, a treble head's ring and its slap) plays it under the fight, louder and
  quicker while the lines are hooked; it counts each round in, a stroke a beat; it plays the winner off.
  The drum's tuning and strokes are drawn, not measured.
- *The spools.* Each flier's charkhi rattles as line runs off it or back, a click a spoke, as fast as the
  line moves: the first player's higher than the second's. Invented.
- *The glass.* Where the lines are hooked, a gritty rasp as fast as they rub, and a thin note in the worn
  line that rises as it nears parting. Invented.
- *The cut.* A snap and a twang, and the winner's roof shouts "kai po che", a few voices not quite together
  (formant synthesis of k-a-i, p-o, ch-e); other roofs far off shout it now and then, as the Outlook
  Traveller's pol did. The cry is attested above; its voicing is drawn.
- *The wind* over the roofs, while it blows.

Vasant Desai's score for *Ek Anek Aur Ekta* is credited, not imitated: none of its music is used. Wikipedia,
"Vasant Desai" (https://en.wikipedia.org/wiki/Vasant_Desai): "an Indian film music composer", 1912–1975.

## The museum card

`words.rs` `museum()`: the look (the film, read about it on Wikipedia: no legitimate stream of the film was
found), the sound (Vasant Desai), the real thing (fighter kites) and the place (Uttarayan in Ahmedabad),
each linking to a page fetched above.
