# Barn Raising: sources

A Pennsylvania barn's timber frame raised by many hands in one day, in Lancaster County; friends play it on
their own phones, each a crew at one side of the bent. Nothing is fetched at run time and no file is loaded:
the farm, the frame and the people are made by code (`src/`), and photographed and projected by shaders.

## The raising

- **Victor C. Dieffenbach, "Raising the Barn"** (manuscript, May 27, 1955, near Jonestown, Pennsylvania; Alfred
  L. Shoemaker Folk Cultural Documents, Ursinus College, item 233),
  <https://digitalcommons.ursinus.edu/shoemaker_documents/233> (fetched Dec 29, 2026). Quoted from the record:
  "A dozen men lift up the bent at the innermost side, and others slide big blocks of wood under it"; the pikes
  are "long round poles of tough wood, about 12 foot long", tipped with an iron pin; "Some tie a couple of
  ropes to the top of the bent", to keep it from going over once upright; the crew calls "Up-up-up she goes!";
  the master carpenter stands with a plumb-bob and calls to the corner-post man to drive the brace
  ("Schlawg en nei!", hit it in). Over 100 men worked that barn; dinner was served at long tables in the yard.
  The bents are numbered from one end and laid on the floor in order; while one goes up, the next pile is laid.
  The bent's joints are pinned on the floor, before the lift.
- **Encyclopedia.com, "Barn Raising"**, <https://www.encyclopedia.com/humanities/encyclopedias-almanacs-transcripts-and-maps/barn-raising>
  (fetched): bents are "large vertical frames that formed the skeleton of the barn"; raising them "required many
  men to work cooperatively and use ropes and poles (or "pikes") to erect the heavy wooden bents"; "By most
  accounts, the raising process usually took a day"; "Women prepared an abundance of food for the event, and
  often served it in a large communal dinner"; Don Kraybill calls the barn raising the most dramatic example of
  "social capital" among the Amish.
- **Wikipedia, "Timber framing"**, <https://en.wikipedia.org/wiki/Timber_framing> (fetched): "Diagonal bracing is
  used to prevent "racking", or movement of structural vertical beams or posts"; pegged mortise and tenon joints.
- **Wikipedia, "Pike pole"**, <https://en.wikipedia.org/wiki/Pike_pole> (fetched): pike poles "are used to lift
  the sides of timber framed structures, as in barn raising".
- **Wikipedia, "Barn raising"**, <https://en.wikipedia.org/wiki/Barn_raising> (fetched): one or two days, often
  in June and July; experienced older members as crew chiefs; the Amish and Old Order Mennonites keep it, in
  Pennsylvania among other places.

**A correction to the brief:** the brief had the bents raised, then pegged. Dieffenbach has the bent's own joints
pinned on the floor before it goes up, and a brace nailed once it is plumb; the toy follows him (pegs on the
floor, then the lift, then the plumb line and the brace).

**Drawn, not measured:** the barn's size (a three-bay frame of four bents, 9.4 m across with four posts, a tie beam at 4 m,
inner posts to 7.6 m; ten-inch timbers), six pegs a bent, the lift's numbers (a heave with the call lifts a side
7.5°, off it 3°; the neighbours 9° a call; the weight sags back about 2° a second; past 10° of twist the leading
side's push binds, past 17° it slips back 11°), a call each second, the length of the day. Six men a side stand
for the dozen-and-more of a real lift. That the bent twists when its two sides go up unevenly, and that braces
keep it square, follow the sources above; how much is the toy's. Lancaster County's buggies are grey-topped
(not sourced here: the drawing's choice); the dinner bell is the toy's.

**Respect:** the Amish avoid posed photographs of themselves. Nobody in the toy has a face: they are seen from
behind at the work, or too small and shaded by a brim for features, and no real person is pictured. Nobody
poses: when the frame is done the crews stand on its beams and the women and children come up the floor to look
at it, their backs to the camera.

**Playing together, and what is invented for it:** each friend is a crew at one side of the bent, in their own
dye (the same dye for a seat on every phone); on a phone, its own crew stands on a pool of its dye while
friends are here. A friend arrives with the sound of hooves, their buggy along the lane behind the barn, and
their three men come up the floor past the camera to their side, raising their hats; a friend who leaves raises
hats and grounds its pike poles, then walks back out the same way in its dye, past the camera (every phone cuts
to the wide stand to see it go), and the neighbours take their side at once, so nothing is lost. The frame
is the room keeper's: every phone runs the same steps from the keeper's word and shows what happened from the
keeper's list (`play.rs`), so both phones show the same bent at the same moment. All of this is the toy's own.

## The style: Henry Heyl's Phasmatrope (Philadelphia, 1870)

- **Henry R. Heyl's own account**, in the Journal of the Franklin Institute (April 1898), as printed in *Popular
  Science Monthly* vol. 53 (1898), pp. 440–441:
  <https://en.wikisource.org/wiki/Page:Popular_Science_Monthly_Volume_53.djvu/440> and
  <https://en.wikisource.org/wiki/Page:Popular_Science_Monthly_Volume_53.djvu/441> (fetched). The exhibition was
  at the Academy of Music, Philadelphia, on February 5, 1870, repeated before the Franklin Institute on March 16.
  The pictures were made "by time exposures upon wet plates, which photos were afterward reproduced as
  positives on very thin glass plates"; held in "a skeleton wheel having nine radial divisions", "controlled
  by a ratchet and pawl mechanism operated by a reciprocating bar"; "projected by the lantern upon a screen";
  "The waltzing figures, taken in six positions, corresponding to the six steps to complete a turn", "the
  movement of the figures was made to correspond to the time of the waltz played by an orchestra"; "A shutter
  was then a necessary part of the apparatus to cut off the light rays", a vibrating shutter "operated by the
  same draw-bar that moved the wheel"; "This movement reduced to a great extent the flickering".
- **Wikipedia, "Henry Heyl"**, <https://en.wikipedia.org/wiki/Henry_Heyl> (fetched): "glass transparencies mounted
  on a rotating disk, synchronized with music", "before an audience of about 1,500 people on February 5, 1870".
- **The Philadelphia Inquirer** (Oct 22, 2026), <https://www.inquirer.com/arts/first-motion-picture-heyl-academy-of-music-20261022.html>
  (fetched): sixteen photos, each slightly different, printed on glass; the three subjects (the acrobat Little
  Allright, Brother Jonathan, a waltzing couple: Heyl and a cousin); a 40-piece orchestra.

**As built (the process, not a filter):**
- *Posed, held positions.* The people are posed figures in a few positions each (`figures.rs`: standing, lifting
  overhead, leaning on a pike, a mallet up or down, walking, calling, hauling a rope), as Heyl's dancers were
  photographed in six held positions. The picture changes only when a new plate comes in, eight to the second
  (four with Reduce Motion).
- *Time exposures.* Whatever moved while the plate was open leaves a ghost: a crew's heave shows the bent and the
  men where they were a moment before, a mallet's swing its arc (`scene.rs`).
- *Wet collodion.* The plate is exposed by what collodion saw: only blue and violet, so the sky burns out white,
  light shirts take bright, brown oak, green fields and red faces go dark (`land.wgsl`, the exposures in
  `scene.rs`, `figures.rs`). The wide lens is a view camera's, its front raised so that the posts stay upright.
- *Thin glass positives.* Each plate has its own flaws, the same each time the wheel brings it round (sixteen
  places, as Heyl printed sixteen photographs onto glass, per the Inquirer): the pour's ripples at one edge, the bare corner it was held by while
  coated, dust and comets; the positive's tones, warm black to the limelight's cream (`plate.wgsl`).
- *The lantern and the wheel.* The plate is projected on a dark screen through a rounded window; the light falls
  off to the edges and the lens softens them; each plate comes in with the pawl's small jerk and the shutter's
  brief dimming (kept slight: "reduced to a great extent the flickering"); the picture at the end is held still.
- *The camera.* It stands on the floor a dozen metres in front of the bent being raised, with the pike crews
  and the master carpenter between, and is carried up to each new bent while its timbers come out (a new plate
  series for each bent, as a photographer would have set up again); for the finished frame it stands back.
  Not Muybridge's zoopraxiscope (another toy's style here): his discs carried painted figures traced from
  photographs; Heyl's plates were the photographs themselves.
- *The colourist.* Lantern slides of the period were often coloured by hand with transparent dyes. Each crew's
  shirts carry a dye (Prussian blue, a crimson aniline, verdigris, gamboge) brushed a little off the line, each passing the beam
  as coloured glass does, pale where the brush laid it thin and deep where it pooled, and a crew's work
  leaves a wash of its dye where it landed: the friend's heave at the pikes' irons, a peg just driven, the pegs
  each crew drove. **Invented:** no hand-coloured Phasmatrope plate is known to this toy; the dye follows lantern
  slide practice generally, and is how the toy tells one crew from another.

## The sound

Attested: Heyl's wheel was moved a picture at a time by a ratchet and pawl worked by a bar that also worked the
shutter, and an orchestra played the waltz (both above). Drawn: the wheel's click (a short wooden-and-iron tick
for each plate); no orchestra, because a raising has no instruments; instead everything is the work, made live:
the master carpenter's call (a voice: a glottal buzz through three formants, "uh", its pitch rising, stopped by
the "p"); each crew's answering "ho", in a voice of its own (the neighbours three voices together, each player's
crew its own pitch and vowel); the pikes' thud; the frame's rub as it rises and its stick-slip creak when it
racks; a groan and a thump when it slips; mallets on oak pegs (each peg its own note, each crew's mallet a
slightly different wood); the tenons seating; two nail blows on the brace; hooves on the lane when a buggy comes
or goes; the wind in the grass, a meadowlark far off; and a bronze dinner bell when the frame is done
(`sound.rs`). All of it made by code, nothing recorded.

## The place

- **Landis Valley Village & Farm Museum**, 2451 Kissel Hill Road, Lancaster, <https://www.landisvalleymuseum.org/>
  (fetched): "the State's Museum of Pennsylvania German History, Heritage, Lifeways, and Farming".
- Where it is: Lancaster County, Pennsylvania (the toy's light by Intercourse, 40.04° N, 76.10° W).
