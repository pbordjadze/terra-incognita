# Carrom: sources

Carrom (a working title) is the board game played across South Asia, by the laws of the International
Carrom Federation (ICF), at a real club: the Cherian Nagar Carrom Club in New Washermanpet, North Chennai.
Two players face each other across a phone laid flat (singles), four sit round an iPad, partners across
(doubles); anyone alone plays the toy, and before a touch the toy plays itself. Every page below was fetched
on December 28, 2026; quotations are exact.

## The game: the ICF's laws

The laws as the ICF wrote them, in the German Carrom Federation's copy (headed "INTERNATIONAL CARROM
FEDERATION", citing the ICF's own laws page):
<https://www.carrom.de/_files/ugd/944b7d_bdb04c1b32df49fbafc5b649f6e03214.pdf>. Each law below is in
`src/game.rs` and has its test in `src/game_tests.rs`, named by its number.

- The pieces: "The diameter of a Carromman shall not be more than 3.18cm and not less than 3.02 cm ... The
  weight of a Carromman shall not be less than 5.25 grams and not more than 5.50 grams. Thus there shall be
  nine white, nine black and one red Carrommen". "The Striker shall be smooth and round with a diameter of
  not more than 4.13 cm and weighing not more than 15.00 gms." (`board.rs`: 3.10 cm and 5.4 g; 4.13 cm and
  15 g.)
- The powder: "The powder used shall be of high quality to keep the playing surface smooth and dry." The
  nets: "Each net shall have the capacity of holding at least 10 C/m."
- Law 9: due and penalty carrommen are placed "within the Outer Circle only by the player permitted to do so
  ... The Queen and/or the jumped c/m shall always be placed by the umpire in the Centre Circle". (`table.rs`
  puts them back itself, inside the outer circle on the far side from the striker's player, as an opponent
  puts them where they are hardest to take; the queen in or nearest the centre circle.)
- Law 13: "Due shall mean pocketing the Striker". Law 15: "Covering shall mean pocketing one of his own C/m
  by a player in the same or immediate subsequent stroke, when or after Queen is pocketed."
- Laws 27–28: "In singles, the players shall sit opposite to each other." "In doubles, the partners shall
  sit opposite to each other, occupying all four sides." Law 49b: "In Doubles ... the turn passes on to the
  player sitting to the right hand side".
- Law 41: the break's arrangement, "the Queen shall occupy the Centre Circle and the rest of the C/m are
  placed around the Queen in the first row keeping the Black and White C/m alternately. In the second row,
  three white C/m will form the shape "Y, with the white C/m in the first row. The remaining space is filled
  up by placing black and white C/m alternately." (`Board::new`.)
- Law 43: "The player who is to break shall have the white C/m". Laws 44–45: a break is made "if the Striker
  touches any of the C/m even slightly"; if not, "a maximum of two more chances shall be allowed", then "the
  turn to play shall pass on to the opponent".
- Law 48: "As long as a player pockets his own C/m and/or Queen in accordance with the Laws, his turn shall
  continue."
- Laws 52–56: "The player who completes pocketing all his C/m first wins the board"; "Queen : 3 points up to
  and including 21 points. C/m : 1 point each"; "The number of C/m of the opponent on the C/B shall be the
  points gained"; "The player is entitled to be credited with the value of the Queen, only if he wins the
  board"; "The maximum number of points that can be scored in a board is 12 only"; "A game shall be of 25
  points or eight boards."
- Laws 72–75 (the striker pocketed): alone, "his turn shall be lost and one of his C/m will be taken out as
  penalty"; "If this happens before any of his C/m is pocketed the penalty and Due shall remain outstanding";
  with his own, "the number of C/m so pocketed, with a Due C/m, shall be taken out for placing and the player
  shall continue his turn"; with the opponent's, "the C/m so pocketed shall be deemed to have been pocketed.
  The Due ... and the player shall lose his turn."
- Laws 92–101 (the queen): "A player has the right to pocket the Queen and to cover it provided a c/m of his
  own has already been pocketed"; "If the Queen is pocketed before any C/m of the player is pocketed, the
  Queen shall be taken out for placing and the player shall lose his turn"; not "while there is a Due
  against him"; "If the Queen is pocketed by a stroke and is not covered, the Queen shall be taken out for
  placing"; "If the Queen and the C/m of a player are pocketed together in one stroke, the Queen shall be
  considered covered", except at the break or with all nine on the board, where "if the Queen and one of the
  C/m are pocketed together, the Queen has to be covered"; with the striker, she comes out with a due (98–
  101).
- Laws 102–112 (the last carrommen): pocketing the opponent's last loses the board "by the number of his C/m
  lying on the C/B together with the points for the Queen"; pocketing your last "leaving the Queen on the
  C/B, he shall lose the Board by 3 points"; your last and theirs together with the queen still out gives
  them 3; with the queen, wins by 3; with the striker, one point more (laws 108–112, "if demanded": here it
  always is).

What the toy leaves out, because a touch screen can't do it: fouls of the body and hand (laws 29–38,
pushing, thumbing's special cases, getting up, talking), time limits (46, 50), jumped carrommen (65–66: the
physics keeps every disc on the board), a carromman on its rim or overlapping (67–68), the toss and trial
boards (39–40), changing sides (58–61), a match of three games (57: the toy plays one game). Law 95c (the
queen may be taken again once a recovered due has put all nine back) is not kept. Law 99a reads, in this
copy, that after pocketing the queen with the striker "the player shall continue his turn": `game.rs`
follows the text as written.

The board's markings are drawn to the specifications as a carrom laws document gives them (found by search,
quoted in its search summary; the ICF copy above has no board section): pockets "of 4.45 cm in diameter",
base lines "of 47 cm each in length ... the lower of these two lines ... shall be 10.15 cm away from the
frame and the other one 3.18 cm away", "closed by circles of 3.18 cm in diameter at both ends. Within this
circle a portion of 2.54 cm in diameter shall be coloured in red", and arrows that "shall not exceed 26.70
cm" kept 5 cm from the pocket. The playing surface is 74 cm square (Wikipedia, "Carrom", fetched: "the
square playing surface must be between exactly 73.5 and 74 centimetres"). The outer circle's 17 cm diameter
and the frame's 6 cm are not from a fetched source: they are a common board's, and drawn so.

The physics is written here (`board.rs`): Coulomb friction (a slide slowed at a steady rate) with a little
drag, impulses with restitution between discs, cushions that turn a disc back with part of its speed, and a
disc falling when its centre is over a pocket. No measurement of a carrom board's friction or restitution was
found (searched: none), so those numbers are tuned, not measured: on powder a disc slides about three times
as far as on bare wood. Wikipedia: "Boric acid powder is the most commonly used for this purpose."

## The place: Cherian Nagar Carrom Club, New Washermanpet, North Chennai

The light on Terra's Earth: 80.2905 E, 13.1206 N (New Washermanpet; the club's exact address was not
found, so the light is the neighbourhood's).

- Blessina Isaac, "How North Chennai's CNCC Club is shaping India's carrom champions", *The Federal*, 24 Feb
  2025: <https://thefederal.com/category/news/carrom-champion-khazima-north-chennai-173425>: "The Cherian
  Nagar Carrom Club (CNCC) in Washermenpet stands as a testament to this legacy"; "just six carrom boards";
  "Khazima's journey began playing street carrom at the age of 17"; "We need powder to run the carrom. The
  carrom is changed once every 6 months."
- The ICF itself was founded in Chennai (Wikipedia, "Carrom": "The International Carrom Federation ... was
  formed in the year 1988 in Chennai, India.").

## Where the game comes from

- **Name:** carrom
- **By (place, era):** Patiala, Punjab, late 19th century
- **How:** Played on street boards across South Asia, it got its laws when the ICF formed in Chennai in 1988.
- **Link:** Islington Education Library Service, "Carrom board game, India"
  (https://www.objectlessons.org/childhood-and-games-world/carrom-board-game-india/s82/a327/): "Carrom is
  believed to have originated in India around a hundred years ago."
- **lon/lat:** 76.40, 30.34 (Patiala)

- The Islington Education Library Service's handling collection, "Carrom board game, India" (fetched): "Carrom
  is believed to have originated in India around a hundred years ago." "No one really knows who invented
  it."
- Wikipedia, "Carrom in India" (fetched): "it is believed to have been developed in the Indian subcontinent
  in the late 19th century"; "One of the earliest references to carrom in India is a glass carrom board found
  in a palace in Patiala, Punjab." So the light is Patiala's. Wikipedia, "Carrom": "Serious carrom
  tournaments may have begun in Sri Lanka in 1935; by 1958, both India and Sri Lanka had formed official
  federations".
- No museum's collection with a carrom board was found (the V&A's collections API holds none; the Science
  Museum's search refused the request); the handling collection is the nearest museum page.

## The look: Sivakasi's offset labels

`Toy::style`: "Drawn in the style of the matchbox and firework labels: the offset presses of Sivakasi, Tamil
Nadu, 1947."

- Samir Lukka, "Sivakasi set for U-turn with revised outlook", *PrintWeek India*, 20 July 2010:
  <https://printweek.in/news/-sivakasi-set-revised-outlook-ramu-ramanathan-16643>: "In 1930, the father of
  printing in Sivakasi, Arunagiri Nadar imported a litho press from England"; "In 1947, Kaliappa Nadar
  introduced offset printing to Sivakasi when he set up Sivakasi Industrial Printing Works."; "Initially the
  printing press in Sivakasi produced labels and posters for the matches and fireworks." (Sivakasi's city
  portal, kuttyjapan.com, gives 1937 for the Works; the year here is PrintWeek's.)
- The V&A, "Matchbox Label", The Pioneer Matchworks, Sivakasi, about 1960:
  <https://collections.vam.ac.uk/item/O1248820>: materials "Offset printed paper".
- The Museum of Art & Photography, Bengaluru, "Book of Labels for Coronation Fireworks, Sivakasi", 20th
  century: <https://map-india.org/collections/cumulus/popular-culture/POP.00595/?id=63436>: medium "Offset
  Print", maker "Unknown".
- How offset works (Wikipedia, "Offset printing"): "the inked image is transferred (or "offset") from a plate
  to a rubber blanket and then to the printing surface"; "based on the repulsion of oil and water"; "creating
  plates for each color of the job". Halftone (Wikipedia, "Halftone"): each colour's screen at its own angle
  so the dots form "small circles or rosettes" and not moiré.

What is built (`plate.rs`, `art.rs`, `print.wgsl`): the picture is made as its separations, never as a
colour picture filtered afterwards. Every shape names how much of each of six inks it carries (chrome yellow,
vermilion, blue, black, pink, and a buff mixed for the plywood and the skin) and is drawn onto that ink's
plate; a colour knocks out the colours under it, as a separator cut each colour out of the others, and the
black key lines overprint (a printer's black is laid over, not cut round). The press then prints the plates
one ink after another on off-white label stock, each as a flat spot ink, solid where its plate is and nowhere
else: no halftone screen, as the litho presses' labels were printed in a few flat colours. The inks are
transparent over each other (vermilion over buff is the frame's lacquered red-brown, over yellow an orange),
each ink's film a little uneven. Each plate lies out of register: a fixed slip of this press, a point or so
for each colour and two between some, and a new small slip for every sheet, twelve sheets a second, so the
paper shows where a colour misses its key line and a colour runs past it on the other side. The board's
playing surface is one solid buff: plywood under powder, clean. Invented: the artwork itself (the sunburst
ground, the board's colours, the star at the centre), the six inks' exact colours, and the slips' sizes.

Each player's band of the sheet is a label (`label.rs`): an ornate border (a blue band strung with paper
beads, a black rule, a printed rosette at each corner), a vermilion ribbon across its top with swallowtail ends
folded under, lettered with the board's made-up brand, QUEEN BRAND, in block capitals with a key line and a
drop shadow (`letters.rs`: chamfered sign-writer's capitals and figures drawn as strokes, the seven barred
and the score underlined so a number read upside down from across the table is never another). In a beaded
roundel, the player: the toy's own, an old club player of North Chennai (`figure.rs`), drawn as a label's
artist drew a figure for the key plate, one silhouette of tapered brush strokes in a black key line with the
flat colours inside it and the brush's interior lines over them (a vermilion turban and its tail, a white
kurta with a yellow shawl, a white handlebar moustache, hatching on the shadow side); or a person's open hand
once someone sits there. Beside it the score set as a sign-writer sets a price (`score.rs`): the points in
big inline figures, their colour of coin, the queen when she is theirs, nine slots filling as their nine go
in, a ruler to 25. His strength is the stars on the ribbon under his roundel, as a label grades its goods.

Whose turn reads from both ends as a thing on the table: the mover's label lifts off the sheet over its
shadow, the sunburst of a firework label radiates from the mover's roundel, the mover's figure reaches out
with a striker under his finger, and the waiting side's label is printed quiet, its warm inks off, in black
and blue alone, like a proof pulled from two plates. A won board is cheered while its points are counted into
the winner's figures; a won game raises the winner's arms with a marigold garland and sets off printed
fireworks round their label, the other's head bowed and their label quiet. All of it is invented after the
look of the labels above (figures framed in a cartouche, a lettered brand ribbon, rays behind, few flat
inks); no particular label, brand or lettering is copied. No Tamil is lettered: the toy has no licensed
Tamil font, and Tamil drawn by hand without one would risk being wrong. The separations of a real label were
drawn by hand by its artists; how they were made in Sivakasi was not found in any fetchable source.

## The sound

The pieces' sounds are made from the board's physics (`sound.rs`), each strike struck again at its strength
and place: the striker's crack on a carromman, carromman on carromman, the rubber cushion's thock over the
plywood's low thrum, a fingernail's flick on the striker, a carromman dropping into the net (and clicking on
those already in it), the powder's hiss under everything sliding. All modal synthesis and noise; no
recordings. Its frequencies are drawn (invented), not measured.

The period voice is the club's radio playing Tamil film music of the 1960s as Viswanathan–Ramamoorthy
scored it (`music.rs`):

- Randor Guy, on *Paava Mannippu*, *The Hindu*, as reprinted at <https://www.newtfmpage.com/ppp/randor.html>:
  "The accordion, piccolo, melodion, xylophone, tuba, and many new percusion instruments ...
  Viswanathan-Ramamurhy used them all."; "the orchestration, the arrangement of musical instruments"; "It was
  facinatingly melodious ... something of a novelty in Tamil cinema"; their "hour of glory began only in
  1961 with 'Paava Mannipu'".
- Wikipedia, "Viswanathan–Ramamoorthy": "They worked together on over 100 films, from 1952's Panam to 1965's
  Aayirathil Oruvan."

Drawn: the instruments are built from partials (a xylophone's bar, two accordion reeds a few cents apart, the
lead accordion's three reeds with the player's vibrato, a piccolo with breath, a tuba, bongos); the notes are
Mohanam's five (the major pentatonic, Sa on D). The radio plays a tune, a line on the lead accordion doubled
an octave up by the piccolo over a tuba bass and bongos, clearly over the board's clicks: a short one as each
board's break is flicked, another when a board is won, a longer one for a won game (`music.rs`: `OPENING`,
`BOARD`, `GAME`, invented in the manner of a film song's orchestral interlude, not quoted). Checked by
spectrum (`tools/toys/carrom/radio.py` on the start film's sound): at the break and at a won board every
window of 0.17 s has a pitched peak 35 to 60 dB over the rest of the band, on the tune's notes. The other
phrases (a note climbing the scale for each of your
carrommen pocketed in a turn, a note for each of a won board's points as it is counted in, the piccolo's trill for the
queen, the accordion's chord when she is covered, the tuba's sigh for a due, chords and bongos under a
board's and a game's tunes) are invented, not quoted from any song. The radio is a narrow band and a
little overdriven valve, its hiss only while it plays.

## The computer

`ai.rs`, written here: for each of its carrommen (and the queen when the laws let it) into each pocket, from
nine places along its base line, the "ghost ball" aim of cue sports (strike where the striker touches the
coin on the line from the pocket through the coin), at the speed estimated to carry the coin home and harder;
the best by a cheap measure kept (12, 36 or 90 by strength), each then played out to rest on a copy of the
board with the same physics and judged by the same laws: its own carrommen pocketed, the queen covered, the
turn kept, against a due and the other side's carrommen, a board won or lost. Its hand shakes in angle and
power, more at the weak end. It thinks in slices of the board's work (about 2.3 ms a frame on the build
machine), no threads. Nothing is copied from another program.

The toy opens on its own first game at full strength on one seed of its choices (`OPENING` in `lib.rs`): of
the first 300 seeds (`examples/opening.rs`), the one whose breaker clears the board quickest, in eight strokes
(about 17 s), so the card shows a board won and counted in. A game someone joins is played at the middle
strength until its stars are touched. A saved game keeps its seed, so a restored one plays on as it would
have.
