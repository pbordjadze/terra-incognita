# Shogi: the critics' log

The builder has no way to start a fresh critic; round 1 is the thread's. Before it, the maker checked the
rendered evidence only (the plans' stills at half size, and the films' frames).

## Before round 1 (maker's checks)

- A drag in a plan written with the wrong key did nothing; with `move`, a piece slides and snaps down.
- The pieces drew as their quads with the pentagon cut out (the shape's sign was inverted); fixed.
- The brass mist covered the stands; it now lies under them.
- The sound measured -25 LUFS; raised to about -19, peaks under -2 dBFS.

## Round 1 (the thread's critic, Dec 29): Ship: No

Found: reads as shogi at once, but the Kamigata-e lived only in the museum text: a flat gradient sky with
speckle stripes, photographed wood grain, brass-dust bars floating; two red cards with 銀将 that meant
nothing cold (both shown in the alone still); whose turn unclear; the promotion's two faces floating over
the pieces beside a 角行; no ending in the evidence; "Two-pawn rule" and "Forced promotion" mean nothing to a
beginner; the check's tsuke synthetic; the 80 ms warm slice loosening; the font's notice.

Fixed (round 2's build):
1. Printed as blocks: every surface a flat colour inside the key line (the board's top, its thickness as a
   darker band, the stands, the pieces); the grain cut as a few fine lines (the kaya board's masame, the
   rosewood's); the shader's wood noise and the baren's specks gone; the ground bare washi with a bokashi
   wiped in from each player's edge; brass only on the cartouches' frames, the fiercest actor's robe, the
   promotion's panel and the mover's stand rim.
2. The strength is an actor in a cartouche, head and shoulders as Hirosada's chūban are: a wagoto lover
   (bare face, pale indigo), a mukimi hero (light red lines, pink), a suji-guma hero (bold red, black ground,
   brass robe). Only a seat the toy plays has one; its eyes go to the board while it thinks.
3. Whose turn: the mover's edge is wiped in vermilion, the other's in indigo, and the mover's stand stands
   nearer, rimmed in brass: seen from either side.
4. The promotion's two faces are on a panel of their own beside the piece's square (tested never over it);
   the piece it would take is hidden under the hand.
5. The end: at a mate the winner's actor (a person's too, as the suji-guma hero) grows across their side,
   and on the tsuke's battari the head turns and the eyes cross (a mie); the beaten actor looks down, the
   mated king lies down. Plans `won` (you mate) and `lost` (the toy mates you), restored a move before.
6. Words: switches "Taken pieces fight again", "No two pawns on a file", "A stuck piece must turn over";
   the rules say what the actor is and that touching its face makes it fiercer.
7. Sound: the tsuke's two clappers land a hair apart and each strike's modes are found afresh; a battari for
   the mie; a short room tail; the snap louder.
8. The carving's and press's pipelines compile off the frame (`Later`); toy.json's perf loosening removed.

Fixed on Dec 30 (the build for round 2, after a pause for the weekly limit):
9. The mie covered the board's last rank; it now fills the winner's side of the table only, a wide
   cartouche from the board's front to the seat's edge (tested never over the board on phone, iPad, small
   phone and on its side), the arms flung out in persimmon aragoto sleeves, one hand open and high, the
   other a fist. No stand is lit once the game is over.
10. The promotion's panel still lay over pieces; it is now off the board, just past its far edge as the
    chooser sees it, at the piece's file (tested covering no square, clear of the corners).
11. Whose move flipped a whole half of the ground; the indigo bokashi is now the same at both edges, and
    the side to move has a vermilion bokashi rubbed round its stand (atenashi) with its brass rim.
12. The bokashi's vertical stripes (the block's grain in a wiped ground): the ground is wiped without
    grain, its edge never quite straight; the other blocks' grain is fainter and wanders.
13. Restores (a fresh look at what reviewers found in the other games): a game whose switches were
    thrown mid-way failed to restore; the save now keeps the starting rules and each switch, and
    save, restore, save is a fixed point (tested through a played game). A switch that leaves no way
    out ends the game as a mate the table knows of. The engine forgets after a switch or a restore.
    Tested: game-over restores, playing again after the end, a second person taking the toy's side.
14. Warm slices fit the kit's 25 ms with no loosening: chaos longest 2.5 ms, deep 1.1 ms.

## Round 2 (the thread's critic, Dec 30): Ship: No

Found: clearly and correctly shogi; the actors read as prints, the sky a mottled bokashi, the ending reads.
Weakest: the board and pieces still a shogi app's (smooth gradient wood, bevelled shaded pieces, no key
line); the empty stands flat brown panels with random scratches, a third of the screen; whose turn needs
more than the glow; the promotion's panel off the board, away from its square; no near portrait in
two-player; "Each rule has a switch." reads as scaffolding.

Fixed (round 3's build):
1. Printed the long way: the press's baren no longer rubs a slow gradient or the block's grain into the
   flat colours, only its tooth (paper bare in fine specks) and a water colour's pooled edge; the key line
   heavier round the board (1.5 pt), its thickness, the stands and every piece (1.25 pt), its edge wandering
   a hair as a knife's, the pieces' names wobbling the same in the key block; the pieces flat boxwood, their
   side a flat band of the board's yellow, the emboss bevel gone; the board's top one flat yellow with a
   darker yellow wiped from its far edge (a bokashi) and a narrow one from its near edge, its foot wiped
   darker; the masame stripes gone.
2. The stands are komadai, smaller (2.2 rows by 4.3 squares): a carved rim round the plate, the rosewood's
   figure as a knot's rings opening into straight grain (a new Ring shape), an apron with its arch cut up
   between two legs and the shadow under it.
3. Whose turn: every seat has a figure, and the mover's wakes over 0.3 s (eyes open, an actor's gold fan
   with a red sun lifted open beside its face, a person's open hand raised), the other shuts its eyes, its
   fan folded at its chest; the vermilion bokashi and brass rim stay at the mover's stand.
4. The promotion's panel lies beside the square on the chooser's side, the nearest place covering no piece
   (rows below it first, then level); only when every place on that side is covered does it go past the
   far edge. Tested on a bare board and the start position, both seats, four sizes.
5. A person's seat has its own figure: a townsman, plain-faced, brown cotton, a plain wooden frame. The
   cartouches are now a chūban's upright shape, from the stand's top toward the seat's edge (tested clear
   of the board, the stand and the edge's buttons).
6. Words: "Any rule can be turned off. The rules are above."; the last line adds "Whoever is to move looks up."

Gates on its own target: tests 41 pass; chaos (seeds 1,2,3, 30 s) longest warm slice 3.1 ms, frames 0.04
to 0.2 ms 1 in 100, slowest 0.3 ms; deep longest slice 3.2 ms, slowest 0.4 ms; listen ok at 48 and 44.1
kHz; flashes 0.0 on every plan; save, restore, save still a fixed point (the wake time is not saved).

## Round 3 (the thread's critic): passed, with three polish notes

Fixed:
1. The promotion's panel floated up to four ranks from its square, looking for a place over no piece; it now
   lies right beside the square, inside the board: on the chooser's side first, then level either side, then
   beyond, over pieces only when every place beside it would be. The far player's is turned to them.
2. "Any rule can be turned off." is gone from the rules; "That is the gist. The rules are above." closes them.
3. The winner's mie covered their own stand; it now fills the room left of the stand (its arms flung higher in
   the narrower frame), so the pieces they took stay in sight.
