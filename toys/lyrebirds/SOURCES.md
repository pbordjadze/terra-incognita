# Lyrebirds: sources

Two male superb lyrebirds (*Menura novaehollandiae*) in Sherbrooke Forest, Dandenong Ranges National Park,
Victoria, Australia (37.885 S, 145.36 E), a duel of call and copy for two people on one phone. Every page below
was fetched on December 28, 2026; quotations are verbatim. What is drawn or invented rather than attested is said
under each heading.

## The real thing

**What the males sing, and when.** A. H. Dalziell, J. A. Welbergen and R. D. Magrath, "Male superb lyrebirds
mimic functionally distinct heterospecific vocalizations during different modes of sexual display", *Animal
Behaviour* 188 (2022) 181–196 (the author's copy at https://par.nsf.gov/servlets/purl/10378331):

- The site: "We studied the sexual displays of male superb lyrebirds in Sherbrooke Forest (37°53′, 145°21′),
  part of the Dandenong Ranges National Park, in the traditional Country of the Wurundjeri People, Australia.
  The Sherbrooke lyrebird population has been studied for more than 60 years by the Sherbrooke Lyrebird Survey
  Group". "Morning focal watches were carried out from June to August, which is the key egg-laying period".
- The mounds: "individual males build multiple display mounds comprising circular patches of dirt on the forest
  floor, 1–2 m in diameter. During the breeding season, males keep their display mounds scrupulously clear of
  debris."
- Two displays: "Males most commonly sang recital song sequences with their tail folded while perched but ...
  they sang dance song sequences from terrestrial display mounds", the male "dancing with his tail inverted
  over his head".
- What each copies: "Heterospecific songs were regularly imitated during recital displays, but never during
  dances ... Instead, mimicry during dances comprised almost entirely imitations of heterospecific alarm calls".
  The dance's calls were "the mobbing alarm calls of five species of passerine (white-browed scrubwren, brown
  thornbill, eastern whipbird, eastern yellow robin ... and red wattlebird ...)"; "lyrebirds regularly imitated
  the songs of eastern yellow robins, eastern whipbirds and red wattlebirds in recital displays", and the
  recital's models include "laughing kookaburras" and the "grey shrike-thrush".
- The players' colours: "The Sherbrooke lyrebird population has been studied for more than 60 years by the
  Sherbrooke Lyrebird Survey Group ... and many males are colour-banded (Maisey et al., 2016)"; "Thirteen of
  these males were colour-banded and three others were distinguishable by plumage." So each bird wears his
  player's colour as two leg bands (red near, yellow far), and that colour is his cards' ribbon, his half of
  the roll, his thread and his score.
- The order: males "appear to order their songs such that each new song type is different from the previous one
  ('singing with immediate variety')"; and "how is mimetic accuracy maintained" is asked of "Accurate vocal
  mimicry in lyrebird recital song".

**How much is mimicry; Sherbrooke's pilotbird.** Wikipedia, "Superb lyrebird"
(https://en.wikipedia.org/wiki/Superb_lyrebird): "An estimated 70–80% of the male's vocalisations consisting of
imitations of other species, mostly other birds"; lyrebirds in Sherbrooke "frequently mimic the song of
pilotbirds, a species that had not been recorded in the area for over 10 years"; "The male fans out his tail
horizontally to cover his entire body and head." The same page says that of the birds in a well-known film
copying a camera shutter and a chainsaw, two of the three were captive, so those sounds are left out here.

**The rules as played.** The game is the two displays' rules made a contest: each bird copies the whole song
so far and adds one call (`song.rs`); a wrong copy loses (accurate mimicry); with *A new call each time* on, the
call added may not be the one just sung (immediate variety; its button folds away); *Songs, not alarm calls* on,
the birds sing from a perch, tails folded, the songs of four birds (eastern whipbird, laughing kookaburra, grey
shrike-thrush, pilotbird); off, they come down to their mounds and dance with the tail over the head, and the
calls are the alarm calls of the white-browed scrubwren, brown thornbill, eastern whipbird and eastern yellow
robin. Invented, for the game: the turn-taking itself (real neighbours sing over each other, not in turns), the
silence that loses (3 s between calls, 4.5 s for a turn's first, shortening by 0.3 s a call past a song of five
to 0.6 s, so a long round ends; a song of 24 goes to the bird who sang its last call), the winner coming down to his
mound to sing the song back and the loser turning away, and the self-singing birds' memory (a grown bird, singing
alone before a match, slips about once in 80/n tries on a song of n calls; the young bird a lone player meets in a
match slips about one call in four of a short song, almost one in two by five, so a careful player beats him
nearly always and a first-timer sometimes: `duel_tests.rs`). The calls' shapes (`calls.rs`) are drawn from how the models are commonly described (the
whipbird's long note and whip-crack, the kookaburra's rising and falling laugh, the shrike-thrush's pips and
"ho-eee", the pilotbird's "guinea-a-week"; scolding churrs, "tchik"s, "chuk"s and piped "chop"s for the alarms),
not measured from recordings; the dial runs 330 Hz to 3.3 kHz, below the real whipbird crack's top.

**The place.** Parks Victoria, Dandenong Ranges National Park
(https://www.parks.vic.gov.au/places-to-see/parks/dandenong-ranges-national-park): "Deep in the Sherbrooke
Forest, you'll find Sherbrooke Falls"; "Living among the greenery are wallabies, lyrebirds, wombats and the
Powerful Owl". The first recording: Wave Farm's archive of the *Radia* show quoting Fullagar and Slater
(https://wavefarm.org/archive/hzb06a): "The first sound recording in Australia of a wild bird was made 28 June
1931. On that day the song of the Superb Lyrebird Menura novaehollandiae was preserved on sound-film in Sherbrooke
Forest in the Dandenong Ranges, east of Melbourne", "made ... with the assistance of Ray Littlejohns". Drawn
from the place and not measured: mountain ash trunks (pale, shedding ribbons of bark), soft tree ferns, a fallen
log, the leaf litter.

## The look: Grainger and Cross's Free Music machines

Percy Grainger and the physicist Burnett Cross built machines to play Grainger's Free Music at the Graingers'
house in White Plains, New York, "from the late 1940s onwards" (the panel below) to Grainger's death in 1961;
the Kangaroo-Pouch is in the Grainger Museum, University of Melbourne (its film, below).

- 120 Years of Electronic Music, "The 'Free Music Machine'. Percy Grainger & Burnett Cross, USA/Australia, 1948"
  (https://120years.net/the-free-music-machinepercy-grainger-burnett-crossusaaustralia1948-2/), which reprints
  Grainger's description: Grainger's free music was "unconventionally notated on graph paper"; the machine was
  "able to play the gliding tones and irregular (beatless) rythms of Graingers FREE MUSIC"; on the front of "A
  sheet of light brown wrapping paper 80 inches high" (the main paper) are four pitch-control graphs of "mauve
  and greenish paper" and four tone-strength graphs of "pinkish paper", their top edges cut into hills and dales,
  each sewn to the main paper at its foot; a "towered metal disc" in each pouch between the main paper and a
  graph rides its edge and turns the oscillator's pitch or strength through metal arms; "The blue-and-white
  discs controlling tone strengths are smaller than the variously coloured discs"; "The electric eye tone tool
  Cross-Grainger 1957-59, the last remaining component."
- The Percy Grainger Society's exhibition slides, *Tone, Rhythm, Pitch*
  (https://percygraingerhouse.wildapricot.org/resources/Tone%20Rhythm%20Pitch%20exhibition%20slides.pdf): "Ex.2.
  'Hills-&-dales' method of playing gliding tones (Free Music) on oscillator. Reproduction of sketch by Percy
  Grainger November 12, 1951"; "Kangaroo-Pouch Method of Synchronising & Playing 8 Oscillators, April 24-26,
  1952"; "Photo of Ella and Percy working on the 'Kangaroo Pouch' machine, 1952"; and the Grainger Museum's film
  of the machine, *Experiments in Freedom: Kangaroo Pouch Tone Tool Exhibit* (2017,
  https://vimeo.com/237490377, whose page title was fetched; the film itself is behind a check).
- Its panel *Percy Grainger and Free Music*
  (https://percygraingerhouse.wildapricot.org/resources/Documents/PG_FreeMusic_Panel_1B.pdf): "Free Music drew its
  inspiration from the sounds of nature and was music free from the constraints of conventional rhythm and
  individual pitch"; the machines "were constructed from wood, paper, cardboard, string, and other found
  objects."
- Wikipedia, "Percy Grainger" (https://en.wikipedia.org/wiki/Percy_Grainger): the "Cross-Grainger
  Kangaroo-pouch", "completed by 1952"; his "Free Music" statement dated 6 December 1938.

As built (`paper.rs`, `paper.wgsl`, `scene.rs`, `bird.rs`): everything is a piece cut from paper (an edge of short
straight cuts, the same cut each frame) laid on brown wrapping paper with a small shadow. Each call is the
machine's two graphs: a pink tone-strength graph and, above it, a pitch graph whose top edge is the call's pitch
curve, from the same functions the sound reads (`calls.rs`). As a bird sings, the call's two graphs are sewn onto
his side of the main roll (a running stitch), and the roll carries them under a tone arm whose blue-and-white
disc rides the pitch edge. The four buttons are the four calls' graphs on cards. Invented: the forest, the birds
and the buttons in the same paper (Grainger cut graphs, not pictures); the blue and black papers for the third and
fourth calls (the machine's pitch graphs were mauve and green); the two halves of the roll running opposite ways,
one for each player; each player's cards standing on a ribbon of his colour, each on a tab, raised off the paper when it is his turn,
the card to copy next rising and ringed with his thread while the song is short (and the card of each call the
other bird sings bobbing as it is heard); a stitched tether from his ribbon to his half of the roll, tinted and
edged in his colour; the score as three rings of his thread beside his bird, each filled when he wins a round with
a disc of his colour and a lyrebird's tail feather cut and laid on it; a wrong copy torn open across the piece
and the roll, the fibres pale on its lips and a corner folded back, and the loser's tail hanging limp; at the
match's end the winner dancing on his mound, the loser turning away and walking off into the trees; the count-in
as three discs punched out.

## The sound

The voice is the machines' own (`sound.rs`): every call is an oscillator gliding along its pitch graph, its
loudness following the strength graph, beatless and between the notes, as Free Music is.

- The oscillators: the slides above describe one they used, a "Bud Codemaster, Model CPO-128 ... a Morse code
  practice device with a continuously variable pitch produced by a loudspeaker (in the case). Its single vacuum
  tube operated on house current (110 volts). PG at once set to work to find out how its pitch knob could be
  controlled." The 120 Years page: the arms' movement is passed "to each oscillator's axle and tone-strength
  control box".
- As built: each bird is one oscillator (a sine with a little second harmonic, driven soft, as a single valve
  might), its dial read off the graph through an arm with a few milliseconds' lag, through a small loudspeaker
  in a case (no bass, a box resonance near 1.1 kHz, the top rolled off above 4 kHz), with a trace of 60 Hz mains
  hum. The paper roll rustles while it runs; a wrong copy is the arm slipping off and the paper tearing; a refused
  button is a dry rustle; the count-in is a test tone of the same kind (the Grainger Museum holds a c.1952
  recording of the Kangaroo-Pouch "creating test patterns with three oscillators", named in its audio collection's
  catalogue, which could not be fetched here). A faint wind in the trees is under it all. Invented: the timbre's
  details (no recording of the machines was heard), the case's resonance, the hum's level, the tear and rustle.

## Licence

All code and drawing here are the project's own. No recording, image or text of the originals is bundled.
