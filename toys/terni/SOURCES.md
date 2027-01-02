# Three in a row: sources

A working title. Noughts and crosses and the Roman three-pebble game on a board scratched into the steps
of the Basilica Julia in the Roman Forum. Quotations are from the pages as fetched on December 28–29,
2026; what is ours, not theirs, is said so.

## The place

The Basilica Julia, on the south side of the Forum Romanum, Rome (41°53′31″N 12°29′05″E; the toy's
light at 12.4847, 41.8919).

- Wikipedia, "Basilica Julia" (https://en.wikipedia.org/wiki/Basilica_Julia): construction "began under
  Caesar in 46 BC" and it was "completed by Augustus, who dedicated it in 12 AD" (the page also gives
  54 BC for the first works). On its pavement are game diagrams "scratched into the white marble"; one
  stone "is marked with an eight by eight square grid". A row of marble steps runs along the side facing
  the Via Sacra.
- Musei Online, "Basilica Giulia" (https://www.museionline.info/roma-musei-e-monumenti/basilica-giulia):
  "Sui gradini della basilica verso il Foro e sul pavimento delle gallerie è possibile ancor oggi notare
  alcune tracce incise", game boards like chess, filetto (morris), tris (noughts and crosses) and the
  fossette or tropa game: tabulae lusoriae. (A visitors' site, not a scholarly one; the scholarly
  dating of the boards is open: L. Dal Monte, "Su alcune tavole lusorie dai Fori Imperiali", 2024,
  https://iris.uniroma1.it/handle/11573/1737216, calls the Imperial Fora's boards decontextualised and
  reads them as Late Antiquity's use of the monumental centre.)

## The game, and what is known of it

- **Ovid**, *Ars Amatoria* III, 363–366 (Latin Library, https://www.thelatinlibrary.com/ovid/ovid.artis3.shtml):
  "Parva tabella capit ternos utrimque lapillos, / In qua vicisse est continuasse suos." In A. S.
  Kline's translation (https://www.poetryintranslation.com/PITBR/Latin/ArtofLoveBkIII.php): "a smaller
  board presents three stones each on either side / where the winner will have made his line up
  together." Ovid names no game and gives no more rules. "Terni lapilli", the name the toy's id comes
  from, is a modern label made from his words, not a Roman name we have.
- **The wheel.** Ulrich Schädler, « Encore sur la « marelle ronde » : cent ans après Carl Blümlein »,
  *Kentron* 34 (2018) (https://journals.openedition.org/kentron/2666; PDF at Zenodo,
  https://zenodo.org/records/2852663): the circle crossed by four lines "est certainement le motif le plus
  fréquent" among the marks cut in Roman pavements; the idea that it is a round three-stone morris "est
  née autour de 1900"; Carl Blümlein gave its rules in 1918; Schädler: "ce jeu n'est attesté nulle part
  dans le monde et que des « roues » d'entre 70 et 120 cm de diamètre gravées dans les dalles de la
  Basilica Iulia ne permettent certainement pas de placer trois petits pions en ligne", and the round
  morris "devrait donc être définitivement écartée"; a throwing game like the « franc du carreau » is
  "très vraisemblable". One wheel on the Basilica Iulia's steps rings an inscription (« Senatus
  populus(que) [Romanus ex] oraculo », CIL VI 29850). **So the toy's wheel switch is a modern game on an
  ancient mark, and its rules page and museum label say it is a guess.** Its rules here are a museum's
  modern ones: Torquay Museum, "The Roman Game of Rota" (https://torquaymuseum.org/uploads/Files/Learning/romanrotagame.pdf):
  "Each player has 3 game pieces"; "Once all 3 pieces are on the board, players can move their pieces
  from line to line, but only to a line next to the one that they're on"; "Three in a row around the
  edge of the circle counts as well as three in a row crossing the centre."
- **Three men's morris**, the square (Wikipedia, https://en.wikipedia.org/wiki/Three_men%27s_morris):
  three pieces each placed on empty points, then moved; "The winner is the first player to align their
  three pieces on a line drawn on the board"; "3 horizontal lines, 3 vertical lines and 2 diagonal
  lines"; in Murray's variant a piece moves only to an "adjacent linked empty position", and "there is a
  winning strategy for the player who goes first, unless the first player is not allowed to place the
  first piece in the centre". The toy plays Murray's variant with that rule (and applies it on the wheel
  too).
- **Noughts and crosses** (Wikipedia, https://en.wikipedia.org/wiki/Tic-tac-toe): "The first print
  reference to 'noughts and crosses' ... appeared in 1858, in an issue of Notes and Queries"; "In misère
  tic-tac-toe, the player wins if the opponent gets n in a row"; "A 3×3 game is a draw."
- **Ours, not the sources'**: a moving game is drawn after 30 slides with no line (the sources give no
  end to a game that goes round and round); a side that cannot slide loses (as in the larger morris
  games; the sources above don't say); noughts and crosses played on the wheel (its twelve lines) is our
  combination of two switches, not a documented game. The solver (`src/solve.rs`) found plain noughts and
  crosses a draw, misère a draw, both moving games a draw with the middle barred, and noughts and crosses
  on the wheel a win for whoever begins (the rounds take turns beginning).

## Where the game comes from

For Terra's Games wing (`Exhibit::game`, when it lands):

- **title:** Three stones each (Ovid's words; the Roman name is lost)
- **by:** Rome, about 2 AD
- **how:** Ovid's small board for three in a row; boards for it are cut in the Forum's steps, and on paper
  it is noughts and crosses.
- **link:** "Read about it", https://journals.openedition.org/kentron/2666
- **lon/lat:** 12.4847, 41.8919 (the Basilica Julia, where the board in the toy is cut)

## The look: *Notturno n. 2* (Francesco and Fernando Cerchio, Turin, 1935)

- Alessandro Scrimitore, in *Cabiria* 178 (2015), the Università di Padova's animation pages
  (https://www.animata.beniculturali.unipd.it/wp-content/uploads/2015/04/Cabiria-178-Scrimitore.pdf):
  at the Cine Guf of Turin the brothers "giunsero nel marzo del 1935 alla realizzazione del loro film a
  disegni animati"; it took first prize at the national competition in Genoa in 1935. Francesco
  Cerchio's own account (*Cinema*, n. 6, 25 September 1936, pp. 237–238), as Scrimitore quotes it: a
  field of "18 x 24 cm"; "ogni scena con un unico disegno di fondo e le parti in movimento disegnate su
  fogli trasparenti sovrapposti"; for the transparent sheets "si è scelta la carta da lucido (simile a
  un sottile vetro smerigliato) la quale, se non è trasparente come la celluloide usata dai
  professionisti, ha il vantaggio del basso costo e della massima facilità di disegno e coloritura";
  the film, "16 mm., circa 90 m.", took "20 giorni consecutivi di lavoro di sette persone, delle quali
  due disegnavano a matita i trasparenti e i fondi, quattro rifinivano i disegni", while Francesco shot
  them as they were ready. Of the film: "pupazzetti scarabocchiati dai ragazzi che nottetempo si
  animano" (little figures scribbled by boys that come alive at night), "essenziale nelle linee e nei
  disegni".
- The Amateur Cinema Database (University of Calgary,
  https://www.amateurcinema.org/index.php/film/notturno-n2-nocturne-n2): "Notturno n°2", Fernando
  Cerchio, 1935, Guf di Torino, "Silent", held by the Museo del cinema di Torino.
- **As built:** the step and its board are one pencil drawing for the scene (`scene.rs`), drawn once and
  never redrawn while the rules stay the same: the marble's veins and cracks, the step's two worn and
  chipped edges with the risers' shadow beyond them, grass and weeds in the joints, and other idlers' boards
  cut in the same stone (a wheel ringed by worn capitals, as the one with CIL VI 29850 is; a corner of a
  grid of eight by eight, as the Wikipedia page describes one). Everything that moves (the marks, the
  pebbles, the two little players, the tallies) is drawn again in pencil on a fresh tracing sheet for
  every picture (`overlay.rs`), laid over the ground drawing a hair off where the last lay, with a
  pressed hand: each stroke swells where the pencil presses, thins where it lifts, trembles and now and
  then skips (`Pencil::scrawl`). The camera (`camera.wgsl`) sees the ground through the tracing paper's
  milky veil, the tracing sheet's graphite on its smoother face, and a 16 mm black-and-white frame's
  grain, flicker and weave. **Ours:** twelve drawings a second, each shot twice (the account gives no
  rate); the amount of veil, wander and grain; the little players as the game's players (the film's
  figures are on a wall and dance; ours are a child's drawing of two Roman children, a boy in a short
  belted tunic and a felt cap, a girl with curls in a long one, and they play); the two kinds of stone
  (a round black pebble, a chip of white marble); the letters' shapes and the inscription's words placed
  round our wheel (the real one's text is in the line above); the pier's shadow.

## The sound

*Notturno n. 2* is listed silent (the Amateur Cinema Database); Scrimitore describes the surviving copy
opening "con un sottofondo musicale" and "una buona sincronizzazione tra disegno e musica", without saying
what the music is or when it was added. No score is used here. The sound is the board's own, made live
from what happens on it (`sound.rs`): charcoal rubbed on marble (noise through resonances, the grit
catching and letting go), a pebble set down (two stones' click and a small bounce, the pale stone a
little higher), a pebble slid, the hard scrape of the line cut through three in a row, a pebble knocked
on the step for the count-in and three rising knocks for a match won, a hand sweeping the board. Under each
blow the stone rings faintly, as a marble slab rings like a lithophone's bar (a free bar's partials, 1, 2.76
and 5.40): each of the nine points has its own note of the Dorian mode on D, the lowest at the bottom
player's edge, so a game plays a slow tune; the three in a row ring in turn as the line is cut through them,
the count-in walks down to D, and a match won rings D, F, A, D. **Ours**: the mode (the Greek modes are what
Roman music theory taught; that a step was tuned to one is our fancy) and every pitch. Every
sound goes out into the square and comes back: early echoes at 71, 146, 236 and 338 ms (about 12, 25, 40
and 58 m away: the colonnade, the Temple of Castor and Pollux, across the square; **our** rough figures,
not measured), then a short open-air tail. Under it, very low, a projector's claw at 16 frames a second,
the speed silent films were commonly shown at (**our** assumption for a 1935 amateur 16 mm screening).

The museum's sound card points to *Hearing the Forum*: a Humboldt and Technische Universität Berlin
project (Susanne Muth, Christian Kassung, Stefan Weinzierl) in which "computer programs simulated the sound
landscape of the virtual Roman Forum and the various positions of the stage" (Berlin University Alliance,
2018-07-11, https://www.berlin-university-alliance.de/en/impressions/20180711-forum-romanum/index.html).
Our echo times are not taken from it; they are our rough figures, as above.

## The voice

Every line the reader sees (the demo, the rules, the switches, the museum labels) is written in the app's
one narrator's voice.
