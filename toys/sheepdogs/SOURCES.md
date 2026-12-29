# Sheepdogs: sources

A duel for two on one phone: one flock on a Welsh field, a pen at each end, each player's finger a collie.
Nothing is loaded: the field, the flock, the dogs and the pens are drawn from code, and the sound is made
live. What follows is what each part stands on, quoted from the pages as fetched (December 28, 2026), and
what is our own.

## The place and the trial

Garth Coch, about a mile from Bala in Gwynedd, where R. J. Lloyd Price of the Rhiwlas estate held the first
recorded sheepdog trial in Britain in October 1873.

- Wikipedia, "Sheepdog trial" (https://en.wikipedia.org/wiki/Sheepdog_trial): "The first recorded trials
  involving more than one country were held in 1873 in Bala, Wales"; a handler from Scotland took first
  prize. The course's parts: the outrun, the lift, the fetch, the drive, the shed, the pen; "The handler
  stays mostly stationary" and directs the dog by voice, gesture and whistle.
- Wikipedia, "Richard John Lloyd Price" (https://en.wikipedia.org/wiki/Richard_John_Lloyd_Price): in 1873
  Sewallis Shirley "persuaded Price to hold at his estate in Rhiwlas the U.K.'s first sheepdog field trials."
- The Working Kelpie Council of Australia, "History of Sheepdog Trials"
  (https://www.wkc.org.au/Historical-Trials/History-of-Sheepdog-Trials.php), quoting *The Field*: "The Bala
  trial was held in October, 1873"; "10 dogs were entered"; in the first test "three Welsh mountain sheep
  were released" and were driven into "a small pen with an entrance of about six feet wide"; the winner was
  Jamie Thomson with Tweed, "a small black and tan dog, with a white forefoot", who worked "without
  frightening his charges" and was seen "dropping to a signal at least a hundred yards away from his
  master." Sources differ on the day (9 or 18 October); the toy names only the year.

What is ours: a game, not a trial. Both handlers share one flock of eleven (a trial ran three sheep a dog)
and race for it; the field is as long and wide as the screen gives it (about 16 m across, 34 m long on a phone), far smaller
than Garth Coch's 500 and 800 yard courses; the pens stand against the field's ends with a gate 3.8 m wide
(the 1873 pen's was about six feet) and the handler at it turns in a sheep at the mouth.
Two stone walls (the wings) run from each pen's front corners to the side walls, so the field's end narrows to
the gate: a trial course has no such walls, they are ours, to keep a duel's flock from being pinned beside
the pen. The top player's
dog is black and tan, as Tweed was; the flock's one black ewe is ours.

## The flock and the dogs (`src/flock.rs`)

D. Strömbom, R. P. Mann, A. M. Wilson, S. Hailes, A. J. Morton, D. J. T. Sumpter and A. J. King, "Solving
the shepherding problem: heuristics for herding autonomous, interacting agents", J. R. Soc. Interface 11
(2014) 20140719, https://pmc.ncbi.nlm.nih.gov/articles/PMC4191104 (CC BY):

- A sheep far from the dog grazes, now and then a small random step (p = 0.05 a step).
- Within the dog's reach (r_s) it is repelled from the dog and attracted to the centre of mass of its n
  nearest neighbours; within r_a of another sheep it is repelled from it.
- Its new heading is a weighted sum of these, its last heading (inertia h) and noise (e), with
  ρ_a > c > ρ_s > h; typical values ρ_a = 2, c = 1.05, ρ_s = 1, h = 0.5, e = 0.3.
- The shepherd: if every sheep is within f(N) = r_a N^(2/3) of the flock's centre it drives, going to a
  point behind the flock relative to the target; otherwise it collects, going to a point behind the sheep
  furthest from the centre, relative to the centre. Within 3 r_a of any sheep it stops.

Taken as published: the weights, the two moves and f(N). Ours: the distances scaled to our small field
(r_a = 1.45 m, r_s = 9.5 m, six nearest), continuous time with speeds (a frightened sheep runs up to
5.2 m/s, faster the nearer the dog; a dog under a finger 12 m/s, a dog left to itself 7.8 m/s); the dog
keeps 2.8 m off its sheep by swinging round them (a flank) rather than stopping; a dog left to itself runs
out wide round the flock first, as a trial dog's outrun does; it goes round a pen's corner rather than into
its hurdles, and brings a flock off a side wall before driving. With two dogs at one flock, a dog left to
itself sheds: it comes in between the sheep nearest its own pen and the rest. The paper has one shepherd;
the second dog, the pens and the shed are ours.

The handlers' calls (A Sheepdog's Glossary, Homestead on the Range,
https://homesteadontherange.com/2015/05/11/a-sheepdogs-glossary/): "Come bye: Circle clockwise around the
sheep." "Away (or away to me): Circle counterclockwise around the sheep." "Walk up (or walk on): Approach
the sheep." "Lie down: Stop." In the toy a finger that lifts is "lie down": the dog drops where it is, as
Tweed dropped to a signal. Every handler has his own whistles; ours are invented.

## The look: *Jerry the Troublesome Tyke* (Cardiff, 1925–27)

- Wikipedia, "Jerry the Tyke" (https://en.wikipedia.org/wiki/Jerry_the_Tyke): made by "Sid Griffiths, a
  Cardiff-based animator, and photographer Bert Bilby", who "worked as projectionists at Cardiff's Capitol
  Cinema"; Brian White later joined as co-animator; 40 animations between 1925 and 1927, shown in *Pathé
  Pictorial*, "a fortnightly cinema news-magazine"; inspired by *Felix the Cat*, and like Max Fleischer's
  *Out of the Inkwell*, Griffiths often appearing with Jerry, though "Jerry always remained on the drawn
  page." The first animated series made in Wales.
- Il Cinema Ritrovato, *Jerry the Troublesome Tyke: He Gets Fired*
  (https://ilcinemaritrovato.it/en/film/jerry-the-troublesome-tyke-he-gets-fired/): "35mm. L.: 66 m. D.: 3'
  a 24 f/s. Bn." (black and white), from the National Library of Wales Screen and Sound Archive courtesy of
  British Pathé.
- UK Animation blog (https://ukanimation.blogspot.com/2012/07/according-to-bfi-database-sidney-g.html):
  Jerry looks like a mix of Felix and G. E. Studdy's Bonzo; Griffiths was "more of a technical wizard than
  an animator" and mainly did camera work.

What we could not find, and so is our reading of the period: how each Jerry drawing was made. We follow the
general practice of 1920s cartoons on paper that the sources point to (Felix, *Out of the Inkwell*): figures
in pen line with solid black brushed in, or left white inside the line; every drawing a new sheet, so the
lines boil from one drawing to the next; shot a frame at a time on 35 mm black-and-white and printed. Here
every sheet is drawn anew twelve times a second (the field's still parts are traced on three sheets that
come round in turn, ours: a still thing traced again on each sheet boils, and three tracings do it without
a new one each time) (`src/ink.rs`, `src/scene.rs`), each photographed for two
frames of 24 (the print ran at 24 frames a second); the camera's print (`src/print.wgsl`) gives each sheet
its own seat on the pegs and its own paper, each exposure its own density, a steep print, grain new in
every frame, now and then a white emulsion scratch running down the frame and dust, and the projector's
fall-off and rounded gate. The pen line is a dip pen's, as we read it (ours, from how a flexible steel nib behaves): a bead where it
touches down, thinning as it lifts, swelling on a pull stroke down the sheet and closing to a hairline
pushing up or across, every stroke wandering a little off true and landing a little off where the last
drawing had it, every outline drawn in two strokes. No live action is used (Griffiths' own hand on the screen is the one part of the
films we leave out). The view from above, the sheep, the dogs, the handlers (a flat cap and a coat's shoulders, a crook), the
hurdles and the walls are drawn by us; so is the pointing hand before a match (the printer's fist, which
the period's posters and bills used), and the strokes of joy round a winner, which the period's cartoons
drew round a figure beside itself, as we read them.

## The walls

Wikipedia, "Dry stone" (https://en.wikipedia.org/wiki/Dry_stone): "The walls are built up to the desired
height layer-by-layer (course by course)"; "The voids between the facing stones are carefully packed with
smaller stones (filling, hearting)"; "The topmost layer of the wall consists of large stones, called
capstones, coping stones or copes"; "In some areas, such as South Wales, there is a tradition of placing
the coping stones on a final layer". Drawn from above (`src/stone.rs`): the copes on edge across the top,
alternately taller and shorter ("cock and hen" is the wallers' name; ours to use it), a course of the face's
stones either side, the dark of the joints between them. The five-barred field gates and their squared
gateposts are ours.

## The sound

Jerry's films were silent, played to the hall's music. The Capitol, Cardiff (Cinema Treasures,
https://www.cinematreasures.org/theaters/17594): opened 24 December 1921; its first organ was by S.
Dalladay of Hastings, replaced by a Hammond in 1938 (Wikipedia, "Capitol Theatre, Cardiff": "the largest
purpose-built cinema in Europe", 3,158 seats). Its organ's specification and what was played to Jerry
are not found.

So the sound is a cinema organist of 1925 at a picture house's organ, following the cartoon
(`src/sound.rs`): five ranks, each a wavetable (a big flute with the tremulant, a diapason, a vox humana, a
piccolo, a pedal bourdon); an underscore of hymn-tune chords in G, a bar each with a melody note a beat,
whose tempo follows the dogs (an andante while they lie, a gallop when they run); each handler's whistle on
the piccolo, his own pitch (the bottom player's higher): a quick rise when a finger takes a dog ("walk
up"), one falling note when it lifts ("lie down"), two notes for each flank as a dog swings hard round the
flock (low-high for come bye, high-falling for away); a frightened sheep's bleat on the vox humana, shaken;
a soft diapason note for every sheep penned, climbing the scale; the count-in on the pedal, a cadence for a
round and a fuller one for the match. Under it the organ's wind and the projector running at 24 frames a
second, in a hall of combs and all-passes. All of it is our reading: the tune and harmony are our own, not a
named Welsh air; the ranks are those of cinema organs in general, not the Dalladay's (unknown).
