# The Barrel Post: sources

Post Office Bay, on the north shore of Floreana (Isla Santa María, once Charles Island), Galápagos (1.24 S,
90.45 W). Every page below was fetched on December 28, 2026; quotations are verbatim. What is drawn or
invented rather than documented is said under each heading. Nothing is recorded or bundled: the stamps, the
paper and the sound are all made by the toy's code.

## The real thing: the post at Post Office Bay

**What is documented, and what isn't.** John Woram, "The Galápagos Post Office"
(https://whalesite.org/GT/TEXTS/POBARREL.htm), the fullest history of the post fetched:

- On the date the brief and the travel pages give: Colnett "is often mistakenly credited with setting up the
  first Galápagos post office on Charles Island [Isla Floreana] in 1793." Woram concludes "the post office was
  not established by Colnett": the "Post Office" phrase on the chart credited to him "does not appear until
  Arrowsmith reprinted the chart in 1820", and Colnett's own account shows "the ship did not stop at Charles
  Island". **So the 1793
  date is not documented; the toy and its words don't use it.** Wikipedia's "Floreana Island" says only that
  Colnett "in 1793 gave Floreana the name King Charles" (below).
- The first account of the post itself is Captain David Porter's, of the frigate *Essex*, in April 1813: his
  lieutenant Downes "went ashore and returned to the Essex" with "several papers", taken from a box "which he
  found nailed to a post", and over the box was "a black sign, on which was painted Hathaway's Postoffice".
- Robert FitzRoy (1835), on how it worked: "Its name is the result of a custom established by the whalers";
  "a box was placed on a post, to receive letters, and homeward-bound ships examined the directions"; "taking
  with them all which they might have means of forwarding". And: "since the island has been peopled the box
  has been empty, for letters are now left at the settlement."
- A box, not a barrel ("like David Porter before him, FitzRoy also refers to a box, not a barrel"); "the
  Leander put up a post office barrel" in 1897, and it is "unknown if this was a replacement for an older barrel (or box)".
- Today: "visitors follow the tradition of dropping off mail (now, mostly post cards) in the barrel" and
  "retrieving mail addressed to locations near their home"; "If possible, such mail should be delivered by hand
  to the intended recipient."

Wikipedia, "Floreana Island" (https://en.wikipedia.org/wiki/Floreana_Island): "Since the 19th century, whalers
kept a wooden barrel at Post Office Bay, so that mail could be picked up and delivered to their destination
by ships on their way home, mainly to Europe and the United States. Cards and letters are still placed in the
barrel without any postage. Visitors sift through the letters and cards in order to deliver them by hand."
And: "Floreana was a favorite stop for whalers and other visitors to the Galápagos", for "its relatively flat
surface, and supply of fresh water, plants, and animals".

**The rule the toy follows** is FitzRoy's: a card waits in the barrel until a homeward-bound ship calls, which
takes it on; then it is carried home and on by hand. With the first switch off, any ship that calls takes it,
outward-bound ones too, which carry it to the whaling grounds and home only when their voyage is done.

**Invented, for the toy** (`log.rs`): the ships themselves. Which days a ship calls (about one day in five),
whether she is homeward bound (two in five), the hour she comes in, the day she lies in the bay, her passage
home (95 to 145 days round the Horn for a homeward ship; 380 to 800 for an outward one), the days the card is
then carried by hand (2 to 9), and what is seen each day from the shore or her deck (flukes, a porpoise, a
sunfish, rarely a whale taken) are all from the date alone, by a hash, the same for everyone. No source here
gives calls a week or passage times; the figures are chosen to be plausible, not measured. The toy's own cards
waiting in the barrel are arrangements of its own stamps, never anyone's.

## The look: whaling logbook stamps

**What they were.** Adrienne Mason, "Art and Accounting in the Age of Whaling", *Hakai Magazine*, August 8,
2016 (https://hakaimagazine.com/article-short/art-and-accounting-age-whaling/):

- "To complete his journal entry, Murdock took a wooden stamp carved in the likeness of a bowhead whale,
  dipped it in ink, and stamped three whales below the day's notes." (Henry Clay Murdock, mate of the whaling
  ship *Nassau*, June 14, 1852; the page is New Bedford Whaling Museum ODHS#614.)
- "Using the stamps, a ship's owner or his agent could scan the logs to quickly tally whales seen (usually
  denoted by a stamp of a whale's tail flukes) and killed (a stamp showing the full body)."
- "Most stamps were carved of wood, although bone and ivory were also used. Some stamps were multisided with
  two or three images on one implement; others had embellished handles or even spinning mechanisms."
- "It's likely that Murdock carved his own stamps, but anyone on board could do so with the right supplies.
  And not much was required."
- The New Bedford Whaling Museum's box of seven: "a whale, a three-masted bark, a schooner, a whale's flukes,
  an unidentified cetacean, a sunfish, and a coffin." "The bark would be used in the journal to indicate a
  ship seen or spoken to"; "The schooner denotes a pilot boat, the smaller ships used to guide a whaler into
  port."
- "Note the "cut out" in the sperm whale stamp in this collection. When the stamp was used in the log, the
  mate would record the number of barrels of oil rendered from that particular whale in the space."
- "Plenty of logbooks have no stamps in them," (Michael Dyer, New Bedford Whaling Museum).

"The Art of Whaling: Illustrations from the Logbooks of Nantucket Whaleships", *The Public Domain Review*
(https://publicdomainreview.org/essay/the-art-of-whaling), on the Nantucket Historical Association's logs:
"Others include imprints made from stamps that, cut in the likeness of whales, were fashioned from pieces of
wood, ivory, or bone. Different stamps were made to represent different species and carried different
connotations. An image of a whale's tail fluke denoted a whale sighting, whilst one of an entire whale, its
slaughter." It shows "Whale stamps in the opening endpapers of the log of the ship Alabama kept by Barker B.
Marshall (1846–1850)".

The New Bedford Whaling Museum's online catalogue (newbedford.emuseum.com) holds single stamps (a right whale,
a flukes stamp, a stamp of four whales), but its pages refused every fetch from here, so nothing of them is
quoted or followed.

**The process, as built.** The toy carves its own stamps and prints with them; nothing is a drawn icon.

- *Carving* (`carve.rs`): each block is a height field, about three texels a point. The design (`designs.rs`)
  is laid on the block; the knife goes round its outline at a slant, a bevelled wall from the face to its foot,
  wandering a little as a cut by eye does; a gouge clears the ground between bevel and the saw's line in short
  U-shaped strokes, mostly along the grain, leaving ridges of the first rough clearing; the knife's lines are
  cut into the face as V-grooves that sometimes run on past their end; the face keeps its stuff's figure (wood's
  growth lines along the block, bone's open pores, ivory's faint crossing lines) and is a little uneven, as a
  face flattened by hand is.
- *Inking* (`press.rs` `ink`): the mate "dipped it in ink", so the toy dips the block on a pad rather than
  rolling it (the brief said a roller; the source says dipped). The pad's cloth takes ink to the face where it
  meets it, more where the dab bore down, little at the edges it missed; oil ink on bone and ivory draws up in
  beads rather than wetting the face. With the second switch off the block is never dipped again, and each
  press is fainter than the last.
- *Pressing* (`press.rs` `press_rows`): the face meets the paper wherever it stands proud of the paper's tooth
  by less than the paper gives under the hand. Pressed lightly only the high places of both print, so the grain
  and the laid lines show; pressed hard, all of the face and the gouge's highest ridges print, the ink squeezed
  out a little at the edges. The hand leans (one side heavier) and sometimes slides, doubling the impression.
  Each press takes the ink it left off the block. With the third switch off every press is the same, flat and
  straight.
- *The paper* (`noise.rs` `tooth`, `page.wgsl`): laid paper, the fine laid lines across the page and the chain
  lines down it (kept faint, so the only lines down the page are the mate's ruled columns), its fibres felted; the tooth the stamp presses into is the same sum the shader draws, so the
  ink sits in the paper as it was pressed. Old rows' ink is browned; fresh ink shines until it dries.
- *The log*: the New Bedford Whaling Museum's "Introduction to Logbooks and Journals"
  (https://whalingmuseum.org/?p=1637): "It was the duty of the chief (first) mate (also just called "mate") to
  keep the log on a daily basis." "It includes the position of the vessel, the sail she was under, the wind
  speed and direction," and "Most entries will start with the day of the week and date." "However, most log
  keepers did not use the stamps consistently," and "Finally, some logbooks have profile drawings of land
  masses seen." So the page is ruled and dated by the mate's pen (`pen.rs`), in iron-gall ink gone brown, not
  printed: the columns ruled against a rule (each line nearly straight, its ink heavier where the pen was put
  down, sometimes running past its end), a month column written only when the month changes, a day column
  every row, the place column, and the remarks. A row is a day: the place column the card's (or the barrel's)
  place that day, the remarks what the day saw, in the stamps' own code: a ship for one spoken, flukes for a
  whale seen, the whole whale for one taken, the schooner for the pilot boat that brings a ship in. Where days
  were passed over with nothing to log, the break is ruled double and struck through with a long wavering
  stroke of the pen, as a ledger strikes out the space it skips. The day a card was carried the last of its way
  and handed over, its row has no place: the keeper stops, then presses the hand, hard and fresh. The last row is today's (or, for a friend's card, the last day of its way), and
  the card lies tucked into the page under that day's line.
- *The bay* (`bay.rs`, `designs.rs`): Floreana's profile on the horizon (a log's "profile drawings of land"),
  the water of Post Office Bay before it cut as broken lines of waves that stand and print, fine and close at
  the horizon and heavier toward the eye, the bay's beach coming round on the right with the barrel on its
  post on it, a ship at anchor on the days one lies there, and, when a friend's card has been taken, the ship
  that took it in the offing. All of it pressed from carved blocks, as the log's stamps are.
- *The card* (`page.wgsl` `card_on`): a piece of the same laid paper as the log, cut, lying flat on the page
  with only a thin line of shadow under its edge. It ages by the real days since it was left: toned toward the
  log's brown, foxed, its edges browned with handling, folded once across to be carried (the crease showing
  from about a week and deepening), its corners worn round, and after a couple of months one corner turned
  down on itself.
- *The stamps at hand*: the blocks lie loose on the page at its foot, face up, their inked faces showing,
  beside a pad of cloth tacked to a board, black with ink, that has stained the page where it was set down
  before. No fetched page shows how a mate kept his stamps at the desk; the Hakai article's museum stamps sit in
  a box, which a desk would not need while the log was being kept.
- *The find* (`find.rs`): a friend who opens the link first sees the card come up out of the barrel (still
  waiting) or off the ship that took it (aboard, or home), already stamped, held up a moment, then laid in the
  log at its day; only then are the days of its way pressed around it, and the stamps come back. A card carried
  home is not found in the barrel or on a ship: it comes up from below, held out, as a card is handed over. A card of
  the barrel's own, taken out alone, comes the same way.

**Invented**: the barrel stamp, the hand holding out a card, Floreana's profile and the bay's block are this
toy's (no log's box held them), the island cut in level lines as a woodcut shades a mass, its skyline and the beach drawn, not
surveyed. The coffin of the museum's box is left out. The columns (month, day, place, remarks) are this toy's
choice, from the museum's "day of the week and date" and its list of what an entry holds; no fetched page
shows a ruled log page, so the ruling is drawn, not copied. Real entries were mostly written prose; this log
writes only its dates, and the stamps are the rest. The figures are a hand of the toy's own.

## The sound

Nothing recorded, nothing borrowed (`sound.rs`); the instruments are the things on the desk and in the bay.

- A block struck on the page rings the desk and book under it (two low modes) and its own stuff above (wood
  dull, bone and ivory brighter and longer), a short burst of paper noise with it; it answers the finger at
  once. No two are alike: a bigger block rings lower and moves more of the desk, a harder press is fuller and
  its paper slap brighter, and a heavy one often rocks once on its face. Stamps pressed in quick succession
  spread further still: each lands a little harder or softer, on another part of the book (its boards ring
  higher toward the edge), brighter or duller, and the two hands alternate. A finger held on the card bears
  down, and the book gives with a low creak, more the longer it was held.
- A card found has its own sound: out of the barrel, the cask knocked hollow, a stave's dry creak and the
  card drawn out over the others (a slide falling in pitch); off a ship, her timbers' slower creak and the
  water at her side, then the card; handed over, only the card drawn from a pocket; a flutter as it is held
  up, and a soft pat as it is laid in the log. The hand pressed the day it was delivered knocks low and warm,
  and the paper breathes out under it.
- As a block lifts, its ink lets go in a train of tiny clicks, more for more ink. The pad squelches when a
  block is dipped. A card dropped in the barrel slides (swept noise) and the cask booms (low modes, a long
  fall).
- A ship lying in the bay rings her bell across the water at each half hour of the bay's real day, struck in
  pairs as the classical watch system struck them: Wikipedia, "Ship's bell"
  (https://en.wikipedia.org/wiki/Ship%27s_bell): "there are eight bells, one for each half-hour of a
  four-hour watch", "Bells would be struck every time the glass was turned, and in a pattern of pairs for
  easier counting, with any odd bells at the end of the sequence"; the last dog watch's one, two, three
  before eight follows its table. The bell's partials (hum, prime, tierce, quint, nominal) are a church bell's
  ratios, assumed for a ship's small bronze one.
- The surf on the bay's shingle: pink noise swelling and draining every seven to twelve seconds (drawn).
