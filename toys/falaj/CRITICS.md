# Falaj: critic rounds

The builder could not start a fresh critic (no subagent tool in its session), so round 1 is the builder's
own, from the stills and the film only (`/mnt/project-files/puzzle-toys/falaj/`: pitch.png, start.mp4, the
four stills), held to the critic prompt. The thread runs fresh critics after it.

## Round 1 (builder's own, Dec 28, 2026)

Seen: a played first go (three gardens, a finger opening and shutting gates, won at sunset), an idle go lost,
a dry-year go and a night go.

- First impression: reads as an illuminated page at once (buff paper, the verso's hand showing through, flat
  colour in ink outlines); the water running down the spine and into a garden is the motion in the first
  second. The goal (palms browning in the garden nobody waters) shows within about fifteen seconds.
- Fixed before the evidence was made: the vertical channel's waves pointed upstream (they now bow
  downstream); the palms' crowns were too small for their trunks and the plots too bare (bigger arched crowns,
  lucerne in rows, stippled ground); dead fronds folded upward like a broom (they now hang); the win's gold
  was soft blobs (now four-rayed sparks); the ditch inside a plot crossed the crowns (it now runs along the
  palms' feet); the page had invented gold-and-red rulings the folio doesn't have (removed).
- Weakest now: a garden's danger shows late (the soil paling and cracking is subtle at phone size before the
  fronds yellow); the share stones are small; the falaj's stars at night look like the other stars; with
  three or five gardens the page has a bare quarter.
- Sound (from the spectrum only): the water's bubbles sit low and continuous, the knocks and the clock's
  cymbal are distinct events; about -19 LUFS on a played go, a little under the -16 aim.
- Couldn't judge: the sound by ear; the feel of a tap on a phone.
- Open for the next critic: is it fun past the second go (the planning), is the shares' meaning (stones as
  time) clear without words.

## Fresh round 1 (a fresh critic, Dec 28, 2026; ship: no)

Verdict: warm, flat manuscript page, calm and legible; night the best frame. Weakest: it reads as a clean modern
vector picture of a falaj, not a page by al-Jazari: the 1315 folio has gold, ruled frames, text panels set into
the picture, figures in its idiom; here only faint ghost script and flat fills. Fixes ranked: (1) make the
folio's marks visible: gold, ruled borders, a text block the picture sits in, figures in its idiom; (2) a loss
can't be read: the palms brown but nothing points at the gate that stayed shut or the stones that ran out; (3)
make the stones obviously the owner's time; (4) bigger, clearer gates than small grey ticks; (5) explain or drop
the pebble strip at the bottom. Sound: peaks reach 0.0 dB. Game: a newcomer wouldn't know why they lost, what
the stones count, or when a round ends. Words: rules ~70 words; "highest" confusing; "athar"/"ather"; the stones'
meaning last and cryptic; "till sunset, or dawn" unclear; demo "water it" vs rules "open its gate".

What changed (the polish round):
1. The leaf (`leaf.rs`): the picture now sits in a text block ruled off by a jadwal (a gold band between ink
   lines, a fine blue line outside), with three lines of the scribe's naskh above and one below, split by the
   channel running out through it; sections parted by gold roundels, the opening words in red. Figures in the
   book's idiom (`owner.rs`): each garden's owner stands at his gate, flat, a one-coloured robe with a gold tiraz
   band, white turban, arms on pins set to poses.
2. A loss shows its cause as it comes: a thirsting garden's owner points at his shut gate, lit in gold, with his
   unspent stones glinting; or, his stones spent, holds out open hands while gold rings mark the stones. When the
   garden is lost the marks hold steady, the owner bows his head, the dust blows, the falling pipe and drum play,
   and 5.5 s later the next go begins. A shut gate now visibly holds the water back in its branch.
3. The stones lie on a cloth of their owner's robe colour, right by him and his gate; bigger (6.6 units).
4. Gates: a slab 10 wide under a lintel between two posts, with a gilt ring, lifting 13 when open.
5. The wadi's pebble strip and the tally are gone; unclaimed water runs on down the spine out of the frame.
Also: the go's clock reads on the dial (lines crossed inked over, the last one long and gold) and the sun sinks
behind the ridge at the go's end; a win sends glints round the frame's gold while every owner raises his arms;
the voice's soft knee is capped at -1 dBFS (peaks now -1.2 dBFS, -16.5 LUFS on the opening); rules cut to 47
words ("athar" throughout, the stones' meaning in the middle, sunset/dawn said plainly), demo "Tap one to open
its gate." A fixed bug: a left garden's inner ditch ran outside its wall.

Still weak (for the next critic): the owners are small at phone size; the script is a rhythm, not real naskh, and
a reader of Arabic will see that; the film is rendered at half size (disk was full on the build machine).

## Fresh round 2 (a fresh critic, Dec 29, 2026; ship: no)

Verdict: the folio's marks, the loss's cause and the gates were fixed. Weakest: the stones and the clock read as
two separate puzzles; a newcomer can't tell what a white or a black stone is worth. Fixes ranked: (1) when an
athar passes, show the dial and the stone together, a gold pulse on both, so the dial reads as a ruler; (2) the
danger pose and the joy pose look alike (at night an owner raising both arms by his glowing gate reads as
cheering); (3) fill or crop the bare quarter bottom right with three gardens; (4) cap the peaks (the film
measured 0.0 dB; check the WAV); (5) the faux naskh reads fake to an Arabic reader: make it clearly decorative or
use real, verified Arabic. Words: "At night, hold on till dawn" reads as a gesture; "what if you switch one
off?" after "white stone" reads as switching off a stone; rules 47 words, cut to 40; "wakils" unexplained;
"Here the water rings too" vague. Playtest: one of four first touches (the hold at 242,270) drew no answer.

What changed (polish round 2, the last):
1. The dial is drawn as a row of the same white stones as the owners', one an athar, inked over from the edge in
   as the shadow crosses; as each athar passes, the dial's stone and the stone each open garden spent in that
   half hour flash gold together (with the cymbal).
2. Worry and joy kept apart: a thirsting garden's owner clutches his turban with both hands and shakes his head
   (no arm raised); his gate is lit as before. A won go: both arms up and a hop. A lost garden: head bowed, one
   arm hanging, a hand to his face.
3. With an odd number of gardens the empty place is the village's drying floor: dates on palm-leaf mats in the
   sun and a basket, inside a low wall, with no gate.
4. Sound: the soft knee's ceiling lowered to -1.5 dBFS and a gentle low-pass (7.5 kHz) after it, so an
   encoder's rebuilt wave doesn't overshoot; the loss's and the rustle's noise bursts softer, the gain raised to
   keep the loudness. The start plan's WAV: -16.2 LUFS, true peak -1.7 dBFS (the AAC in start.mp4 measures
   -0.4 dBTP).
5. The made-up naskh is gone: the panels are illuminated as a heading is (lapis band, gold vine scroll, white
   trefoils, red dots), and the top one's cartouche holds one real word, فلج (falaj), drawn stroke by stroke
   and checked against the word set with Arabic shaping in two fonts.
Also: every touch rings the page at once (a lapis and white ring and a glint); a touch on nothing drops a drop of
water ("not there"). The palms' crowns nod with each drawing as the wind passes, so the gardens move from the first
second. Once a go's outcome is settled (every garden watered enough to last, or a garden with no time left
that will dry), the sun goes on four times as fast to the end. Words: rules 40 words, one question, "The rules
are above" at the end ("Falaj Daris shares water by time. Each white stone is an athar, half an hour with its
gate open." / "Keep every garden green till sunset; at night, till dawn." / "The rules are above: what if you
switch a rule off?"); museum: "the falaj's keepers" for the wakils, "Here a cymbal strikes each athar."
The film is full size again. Playtest (feel, on a scratch merge of the playtest branch): all four first touches
answer in 17 ms (the hold at 242,270 too: near 7.3%), 8.8-9.7% of the screen moving each of the first 10 s
(was 4.1%).

Still weak: the ghost finger's timing is the kit's (not seen in the first 10 s by the playtest); the owners are
still small at phone size; the faint backwards verso lines are still a scribble texture.
