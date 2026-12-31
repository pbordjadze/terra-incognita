# Ringing: sources

The ring of eight bells at St Peter & St Paul, Boughton under Blean, Kent (51.28929 N, 0.93531 E), rung in
the English way, full circle, by a band. Every page below was fetched on December 28, 2026; quotations are
verbatim. What is drawn or invented rather than taken from a source is said under each heading.

## The tower

Dove's Guide for Church Bell Ringers (Central Council of Church Bell Ringers),
https://dove.cccbr.org.uk/tower/15182:

- "8 bells, full-circle", tenor "11-0-6 (1238 lb / 562 kg) in F♯, 752.0 Hz"; coordinates 51.28929, 0.93531.
- The bells: 1 and 2 cast by Whitechapel in 2003; 3 to 6 by Pack & Chapman in 1775; 7 by Whitechapel in 1979;
  the tenor by John Warner & Sons in 1886. Diameters 26.00, 26.75, 28.75, 30.75, 32.69, 33.75, 37.00 and
  41.38 in.
- History: "1886: Samuel Snelling carried out a major overhaul. The cracked tenor was recast by John Warner";
  "1890: Snelling augmented the ring from six to eight bells"; 2003, "the ring was tuned".
- Practices: Tuesdays, marked "2nd, 4th, 5th: check".

`sound.rs` takes the tenor's nominal (752 Hz), the scale (F♯ major down from the treble), the diameters (a
bigger bell rings longer) and the casting dates (which bells are old-style) from this page.

## The ringing

Wikipedia, "Change ringing", https://en.wikipedia.org/wiki/Change_ringing:

- "each bell must strike once in each change, and its position of striking in successive changes can only
  change by one place."
- "This allows two adjacent bells to reverse positions, the quicker bell passing the slower bell."
- Rounds: "This is a repeated sequence of bells descending from the highest to lowest note."
- Plain hunt: "Each bell moves one position at each succeeding change, unless they reach the first or last
  position."
- "The first stroke is the _handstroke_ with a small amount of rope on the wheel"; the backstroke is "The part
  of a bell's cycle started by pulling on the _tail end_"; the sally is "the woollen bulge woven into the rope."
- The open handstroke lead: "It is the custom to leave a pause of one beat after every alternate row";
  closed leads: "handstroke changes follow backstroke changes with no handstroke gap."
- "a peal or a quarter tends to last about three hours or 45 minutes"; a peal "must comprise at least 5000
  changes".
- Bells "swing through a full circle from mouth upwards round to mouth upwards, and then back again."

The calls, from the Central Council's guide *Calling It Round*,
https://callingitround.cccbr.org.uk/docs/calling/1_finding_your_voice/: "Go" (said "right before or as the
treble leads at handstroke"), "That's all!" ("This call (and variants thereof) tells your band to stop
ringing the method and start ringing rounds"), and "Stand next!" or "Stand!", "between rows". "Look to,
treble's going, she's gone" as the treble ringer's call before rounds: Trebles Going,
https://treblesgoing.org.uk/roundsandccworksheet.html (via a search's excerpt, not quoted from the page).

`tower.rs` is these rules: eight bells, a row each with every bell once, rounds, the plain hunt on eight (16
changes, back to rounds), the handstroke gap, the calls. Its pace is drawn from the peal's: 5040 changes in
three hours is about 2.1 s a row, so a beat of 0.25 s (two seconds a row and a beat's gap). Invented: the
touch's shape (two rows of rounds, the plain hunt, a row of rounds, stand: a short practice touch, not a
method rung at Boughton); the band's ringers' small habits (each a hundredth or so early or late); how early a pull can come
(0.55 s), how late the band waits before catching a dropped blow (0.32 s), what counts as good striking (within
0.12 s) and as a clash (two blows within 0.07 s); the rule that an arc is gilded when at least six blows were
pulled by hand (a blow a hand dropped counting as one struck badly) and at least half of them were good; a
lost touch's bells rung down muffled (as for a funeral, a leather pad on each clapper). A real bell strikes some time after its pull; here the
blow is heard as the rope is pulled, so a finger hears itself at once.

## The bells' sound

John Hibbert's pages on bell acoustics, https://www.hibberts.co.uk/the-musical-sound-quality-of-church-bells/:

- Old-style bells: "the hum is often a tone or more sharp of two octaves below the nominal" and "the prime a
  tone or more flat of an octave below the nominal".
- "the quint is tuned to a fifth above the strike pitch, or equivalently a fourth below the nominal"; "The most
  important partials in this respect are the hum, prime and nominal." The strike note is heard about an
  octave below the nominal.

From the same site's search excerpts (Perrin, Charnley and Depont, 1982, hosted at hibberts.co.uk): the ideal
partials at -2400, -1200, -900 (the tierce, a minor third above the prime), -500 and 0 cents from the nominal,
and Taylors "the first UK founders to adopt the Continental practice of true-harmonic tuning".

`sound.rs`: each blow is nine partials (hum, prime, tierce, quint, nominal, superquint, octave nominal and two
above), each a near pair a fraction of a hertz apart so it beats. The 1775 and 1886 bells get a hum 160 cents
sharp and a prime 140 cents flat. Invented: the partials' strengths and decay times, the pairs' splits, the
clapper's knock (a burst of noise at about two and a half times the nominal), the rope's thump and rub.

## The look: Smallfilms

- Wikipedia, "Smallfilms", https://en.wikipedia.org/wiki/Smallfilms: the business was in "a disused cowshed at
  Firmin's home in Blean near Canterbury, Kent"; Postgate worked "his 16mm camera frame-by-frame with a
  home-made clicker"; a caption: "16 mm Bolex Camera used for all the Smallfilms programmes"; Smallfilms could
  "produce two minutes of TV-ready film per day". *Ivor the Engine* 1959–1963 in black and white, remade in
  colour 1975–77.
- Wikipedia, "Ivor the Engine", https://en.wikipedia.org/wiki/Ivor_the_Engine: "Ivor the Engine used stop
  motion animation, of cardboard cut-outs painted with watercolours."
- Rapido Trains, "Ivor the Engine", https://rapidotrains.co.uk/ivor-the-engine/: "The animations were created
  using cut-out painted cardboard items held together with pins and Blutack." "A single frame camera
  controlled by a small electric motor with some Meccano, a rubber band drive and a manual clicker".
- Eye Magazine, Clare Walters, "Storytelling on a shoestring", 14 October 2014,
  https://eyemagazine.com/blog/post/storytelling-on-a-shoestring: "a home-made animation table using Meccano
  and bicycle chains"; "specially adapted Bolex cine camera".
- Great British Life, Julian Read, "Peter Firmin's small worlds",
  https://www.greatbritishlife.co.uk/magazines/essex/22619907.peter-firmins-small-worlds/: "Oliver scripted,
  voiced and animated the stories, which Peter illustrated"; "By the early 60s, the pair had exchanged flat,
  cardboard figures for three-dimensional puppets."

As built (`cut.rs`, `card.wgsl`, `scene.rs`, `hands.rs`, `camera.rs`, `print.wgsl`): every piece is cut by
scissors from card (short straight cuts, the same cut each time it is laid), inked round its edge and painted
in watercolour (granulation, pooling, blooms and tide lines, the brush's strokes), a sliver of white card
showing where the cut went wide; each lies a hair above the one under it with a small shadow; the hands are
jointed pieces with a brass pin at each wrist. The set (walls, boards, ceiling, rose) is laid once; the
ropes, sallies and hands are laid afresh twelve times a second and each placement shot twice by the camera,
whose exposures each have their own grain, gate weave and flicker, through a 1970s colour stock's curve.
Invented: the scene itself (Smallfilms never filmed a ringing chamber), the view from the floor looking up,
twelve placements a second (on twos; how often Postgate moved his pieces is not in these sources), the
colours (after the colour *Ivor*, not taken from any frame), the 16 mm print's look.

## The sound's voice: Vernon Elliott

Wikipedia, "Vernon Elliott", https://en.wikipedia.org/wiki/Vernon_Elliott: "a British bassoonist, conductor and
composer"; in 1959 asked by Postgate to help "by writing a bassoon theme for *Ivor the Engine*"; Bob Stanley's
"playful, but extraordinarily melancholy ... led by Elliott's bassoon with support from woodwind, piano and the
odd choir". The Ivor page: "The music was composed by Vernon Elliott."

`sound.rs` plays the conductor's calls ("Look to", "Go", "That's all", "Stand") and the gilding of a petal on a
bassoon: a reed's narrow pulse through two formants, with vibrato and breath. The phrases are ours, not
Elliott's. Everything is heard through a 16 mm optical track's band (90 Hz to 6 kHz), its wow, hiss and soft
limit (invented: what track Smallfilms' prints carried is not in these sources).
