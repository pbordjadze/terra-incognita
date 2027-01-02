# Crickets: sources

What the toy shows, where each part comes from, and what is ours. Every quotation was fetched from the
page named (December 28, 2026).

## The real thing

**Dolbear's thermometer.** A. E. Dolbear, "The Cricket as a Thermometer", *The American Naturalist* 31
(371), November 1897, pp. 970–971 (the Early Journal Content scan,
https://archive.org/details/jstor-2453256):

> "At night when great numbers are chirping the regularity is astonishing, for one may hear all the
> crickets in a field chirping synchronously, keeping time as if led by the wand of a conductor. When the
> numbers are so great, the resting spells of individuals are unnoticed but when the latter recommence
> they not only assume the same rate but the same beat as the rest in that field. The crickets in an
> adjoining field will have the same rate, that is, will make the same number of chirps per minute, but
> with a different beat as one may easily perceive by listening."

> "Thus at 60° F. the rate is 80 per minute. At 70° F. the rate is 120 a minute, a change of four chirps a
> minute for each change of one degree. Below a temperature of 50° the cricket has no energy to waste in
> music and there would be but 40 chirps per minute."

His formula (the scan's OCR garbles it; his own example, "the concert of crickets is 100 per minute"
giving 65°, fixes it) is T = 50 + (N − 40)/4, the chirps in 15 seconds plus 40. The toy uses it both
ways (`chorus.rs`): the field's rate from the air, and the thermometer's column from the rate the chorus
keeps. He named no species. Wikipedia's *Dolbear's law* (https://en.wikipedia.org/wiki/Dolbear%27s_law):
"Subsequent researchers assumed it to be the snowy tree cricket, *Oecanthus niveus*", whose correct name
is now *Oecanthus fultoni*.

**Dolbear at Tufts.** Wikipedia, *Amos Dolbear*: "In 1874 he became the chair of the physics department
at Tufts University in Medford, Massachusetts"; "He died at his home in Medford on February 23, 1910."
The Concise Encyclopedia of Tufts History
(https://dl.tufts.edu/teiviewer/parent/f1881x54h/chapter/D00047): "His research on the static telephone
was conducted in his laboratory on the top floor of Ballou Hall", the first transmissions "from Ballou to
his house on Professors Row".

**The snowy tree cricket.** T. J. Walker, *Singing Insects of North America*
(https://sina.orthsoc.org/585a.htm): "Song at 25°C: Regular, melodious chirps at ca. 2.8 ch/sec. in the
east"; "Chirps usually have either 8 or 5 pulses, produced at ca. 52/sec."; "chirps generally begin with
a group of two pulses closely followed by consecutive groups of three. Thus most chirps have pulses
grouped as 2,3,3 or 2,3. Carrier frequency is 2.7 kHz" (its spectrogram: "Dominant frequency 2.9 kHz");
"Habitat: Shrubbery and vines around houses, unsprayed fruit trees, tangles of vines and trees at edges
of clearings and along neglected fence rows"; "Season: July to October"; "In eastern United States,
Fahrenheit temperature can be estimated by counting the chirps in 13 sec. and adding 40." Wikipedia,
*Oecanthus fultoni*: "light green with translucent light green wings", 15–18 mm.

Walker's modern rule (13 s) and Dolbear's (15 s) differ by about a sixth; the toy follows Dolbear's,
since the thermometer is his, and so chirps a little slower than Walker's at a given warmth.

**How they keep one beat.** T. J. Walker, "Acoustic synchrony: two mechanisms in the snowy tree cricket",
*Science* 166 (1969): 891–894, abstract (PubMed 17815755): "Snowy tree crickets synchronize their chirps
by responding to the preceding chirp of their neighbors. If a neighbor's chirp precedes his own, a cricket
shortens his chirp and the following interval. If it follows his own, he lengthens his chirp interval and
sometimes the following chirp. A single response of the first type may advance his phase of chirping 160
degrees and one of the second type may retard it 200 degrees."

## What is ours (invented or simplified)

- Each cricket answers every chirp it hears by a share of the way, more the further off (a sine phase
  response), rather than Walker's single strong response to the preceding chirp; tuned so the field falls
  into step in a second or two. A player's chirps are heard by each field cricket seven times in ten and move it five times as far as a
  neighbour's (a phone in the room is close and loud), so the room leads the field; a phone's chirp, told
  to the screen late, is answered as of when it was made.
- Each cricket's own rate is up to 4% off the field's; with the temperature's rule off, each takes a rate
  of its own, half to one and a half times the field's at 65 °F.
- Rests: a cricket rests for 2 to 7 seconds about once a hundred chirps, listening all the while.
- The night: 76 °F at dusk cooling toward 56 °F, a round of two and a half minutes (about six degrees in the first
  twenty seconds, so the chirp slows from about 0.42 s a cycle to 0.50 s as you watch), then a short day
  before the next dusk; a real night takes hours. A plausible August night in Medford, not a record of one.
- The pulses' rate kept in step with the chirps' (52 a second at 77 °F); the tone falling 9 Hz a degree.
  Both slow and fall in tree crickets as it cools; these slopes are ours.
- The crickets' eyes are a cartoon's, and the players' coloured wings and marks are ours (a snowy tree
  cricket is pale green). Ballou Hall on the hill is a small model after it (a long block, a low roof, a
  cupola), not a survey of it.
- A player's steady lag (up to a fifth of a cycle late) is learned and forgiven: a phone's sound and a
  television's are each a little late.

## The look

**The Stereoptical Process, as the studio built and shot it.** Three kinds of source, each fetched.

The patent: Max Fleischer, "Art of making motion picture cartoons", US patent 2,054,414, filed November 2,
1933, granted September 15, 1936 (https://patents.google.com/patent/US2054414A/en): "a plurality of miniature
scene objects spaced apart linearly of the camera"; "This platform is pivoted at a point remote from the
camera and preferably in the line of the optical axis of the lens", and "the platform 4 is moved about its
pivot intermittently with the intermittent operation of the camera", each object moving "at a speed
corresponding to its distance from the pivot point"; the cel on "the usual pins" in a frame; "foreground
lamps 25 and 26, the rays of which are directed on the sheet", and "independent reflective illumination for
the background in the form of lights 29, 30, 31 and 32", through light wheels, so the same drawings show
changing light. The patent's own drawings stand flat cards in grooves; the studio's sets went further.

What the studio built (two reports of 1936, as reproduced): Modern Mechanix, July 1936 (transcribed at
https://bennypdrinnon.blogspot.com/2018/01/movie-cartoons-gain-third-dimension.html): "The sets are built in
segments shaped like a piece of pie"; "They are not built to scale"; "this is part of the secret of the
process"; "Between the camera and the set is a frame on which the celluloids with their drawings are
mounted"; the cameras "have the lenses set for an infinity of six feet"; "When the table revolves, the
portion of the set which is closest to the camera seem to be moving more rapidly". A syndicated feature of
December 1936 (the Mexia Weekly Herald, December 18, reproduced at
https://tralfaz.blogspot.com/2020/08/popeye-3-d-man.html), on Sindbad's island: "a huge turn-table, 12 feet in
diameter, which is mounted in front of the movie camera"; "As Popeye walks, the set behind the frame is
rotated, so that scenery moves past him"; "putting the turntable on a geared shaft so that it can be raised
or lowered at will"; props stood in front of the frame "so that Popeye disappears momentarily behind trees,
or boulders". Wikipedia, *Popeye the Sailor Meets Sindbad the Sailor*: "the Fleischer's multiplane camera
'Stereoptical Process', or 'Setback Tabletop' process, which used modeled sets to create 3D backgrounds";
released November 27, 1936. Wikipedia, *Fleischer Studios*: in New York on Broadway from 1929 to 1938.

**As built**, frame by frame (`set.wgsl`, `cel.rs`, `stage.rs`, `camera.wgsl`):

1. The set is a model, not a painting: a turntable (radius 1, the 12 feet) carrying rings of modelled
   objects, nearest the camera a bank of shrubs and vines clump by clump, half way in a split-rail fence row
   with leaning posts and vines heaped along it, toward the axis a low hill with an orchard, Ballou Hall (block,
   hipped roof, cupola, lit windows) and on the far side of the turn a farmhouse with its porch lamp. It is
   ray-marched as solid shapes, each painted in gouache on its own surface (the brushwork turns with it),
   shadowed by the background lamps and greyed with distance. Its pieces shrink toward the axis faster than
   perspective alone (not built to scale).
2. The camera stands level with the turntable, the axis its vanishing point (the horizon), the lens shifted
   rather than tilted; the turntable's height and the lens differ for the big screen, a phone alone and a
   pad (the geared shaft).
3. The turntable turns a step at each drawing of the set (twelve a second, on twos), about once round in nine
   minutes: the shrubs at the rim cross the frame in about a minute, the fence slower, the hill and hall
   hardly at all, the sky card at the axis least.
4. The cel stands in its frame in front: vines, leaves, the field's crickets and the players' crickets, inked
   with a keyline and painted flat on the back, lit by the foreground lamps, on ones; the light wheels turn
   both sets of lamps from dusk to moonlight, dawn and day.
5. The crickets move as the studio's figures did (below, *How the studio's figures moved*): each leg one
   even hose with no knee, bowing out as the body comes down on it so its length holds (a real cricket's
   legs are jointed; the hoses are the cartoon's), the body squashed wide and stretched thin with its
   volume kept, the antennae flung down a drawing after it lands. The dance is a cycle of six drawings a
   beat, held between, as the crowd's below is: contact and squash on the beat, rebound, stretch, the top,
   the fall, down to meet it; a chirp squashes it a drawing deep, then pops it up off its feet stretched for
   a drawing, the antennae snapped up straight. Every cricket in the field is on the same drawing, as a
   Fleischer crowd is, standing on the hanging vines, each its own size; the field dances bigger, and the
   vines' leaves dip with it, the more of the room is in time, and with players in time the foreground lamps
   catch the field's crickets in moon-gold on the beat (a lamp's pool and a lit rim are ours) and their
   chirps grow louder: the whole field joins the room.
6. Three-strip Technicolor printed by dye transfer: three records, impure dyes, a hair's misregistration,
   the gate's weave, grain and dust.

**How the studio's figures moved.** Two kinds of source.

An animator's own account: Gordon Sheehan, who painted cels, traced and in-betweened at Fleischer's before
he animated, interviewed by Harry Arnold and Dave Daruszka for *Zoetrope* (about 1976), reproduced by Mark
Mayerson (https://mayersononanimation.blogspot.com/2008/02/gordan-sheehan-part-2.html): "In inbetweening you
learned to work from exposure sheets"; "you studied them to learn how drawings were combined and timed";
"you were handling experienced animators' extremes all the time"; "An animator judged his timing and the
effect of his action, by flipping the drawings"; "Pencil tests just weren't heard of in those days except
in a few extreme cases"; the rotoscope was used for characters "such as a dance scene in which the rhythm
and movement were important." So the toy's dance is drawn as extremes on the beat with breakdowns between,
not a smooth curve. Wikipedia, *Rubber hose animation*: limbs "drawn as flowing curves, without
articulation (no hinged knees or elbows)"; Fleischer Studios "held on to the rubber-hose style the
longest".

The films themselves, stepped through a frame at a time: *Swing You Sinners!* (Talkartoon, 1930, directed by
Dave Fleischer, animated by Ted Sears and Willard Bowsky, the credits say; the Internet Archive's
transfer, https://archive.org/details/swing-you-sinners, at 23.76 frames a second). What its frames show,
measured by us:
- At 5:58 two ghosts dance side by side on the same drawings, on ones, in a cycle of four: arms out with the
  fingers splayed, a breakdown, the arms bent into one hoop with no elbow, a breakdown. The arms stay one
  width all along; the bend is the whole limb. The phrase ends with both squashed down into a puddle and
  stretched back up.
- At 7:36 a crowd of a few dozen waves its arms as one, every figure on the same drawing, a cycle of six
  drawings on twos, about twelve frames, which is the beat its soundtrack's onsets give (about 0.47 s).

**Ours:** the six drawings of the crickets' dance and their sizes (read from the frames above, not traced
from them); the set's contents (the studio's were Sindbad's island and the like); the ray-marching standing in
for a model shop; the turn's speed; the gouache texture; the dyes' impurities and the registration error
(our reading, not measured from a print). The patent's light wheels and lamps are followed; their colours are
ours.

The phones' words are lettered by hand in capitals, white with a dark keyline over the scene, after the
studio's sing-along Screen Songs (Wikipedia, *Fleischer Studios*, in paraphrase: the Screen Songs revived the
sing-along bouncing-ball format from 1929); the letterforms are ours.

## The sound

- **Each cricket's chirp** follows Walker's figures above: a pure sine at his carrier, 2.7 kHz at 25 °C
  (a little lower as it cools), in five or eight pulses grouped 2, 3, 3, each pulse rounded up and down so
  the tone stays pure. Field crickets each
  have their own place left to right and a tone a few tens of hertz from the next.
- **The next field over**: four quieter chirps far left and right, at the field's rate on a beat of their
  own, their pulses smeared by the distance (Dolbear's adjoining field).
- **The band** is an invention in the manner of a mid-1930s cartoon studio's band (the studio's music:
  Wikipedia, *Fleischer Studios*, in paraphrase: Lou Fleischer musical supervisor 1930–42, Sammy Timberg
  1932–42; the instruments of its band are not given in what was fetched): a plucked string
  bass on beats one and three, brushes on every beat, and a vibraphone tune of our own in F, on the chorus's beat. Round a
  big screen the players make it: each one keeping the beat brings more of the bass and brushes in, the tune
  only once half the room is in time, and a player who stops takes their share away (with no one playing,
  the field keeps a quiet bass and brushes going); so its tempo is the crickets' and slows as the night cools.
- Everything passes through the print's optical track (`toy_kit::voice::optical::Track`, 7 kHz, a little
  hiss), over a breath of low night air.
- **Round a big screen**, each phone sounds only its own cricket; the screen sounds the field, the next
  field and the band, never the phones' crickets. Alone, one device sounds all of it.

## The museum's links

Each fetched before it was written in: the patent (Google Patents), Singing Insects of North America's
page and recordings, Dolbear's paper (archive.org), and the Concise Encyclopedia of Tufts History's entry.
