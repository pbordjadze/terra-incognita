# Firehawks: sources

Kites over a grass fire in the Top End of Australia's Northern Territory; the light stands in Kakadu National
Park (12.68 S, 132.55 E). Every page below was fetched on December 28, 2026; quotations are verbatim. What is
drawn or invented rather than measured is said under each heading.

## The real thing

**The birds.** M. Bonta, R. Gosford, D. Eussen, N. Ferguson, E. Loveless and M. Witwer, "Intentional
Fire-Spreading by 'Firehawk' Raptors in Northern Australia", *Journal of Ethnobiology* 37(4):700–718,
December 2017, doi:10.2993/0278-0771-37.4.700
(https://bioone.org/journals/journal-of-ethnobiology/volume-37/issue-4/0278-0771-37.4.700/Intentional-Fire-Spreading-by-Firehawk-Raptors-in-Northern-Australia/10.2993/0278-0771-37.4.700.short).
The paper gathers Aboriginal knowledge and other witnesses' accounts of three raptors, the black kite, the
whistling kite and the brown falcon, carrying burning sticks to start new fires and taking the prey the fire
drives out.

Mongabay's account of it (https://news.mongabay.com/2018/01/for-australias-fire-starting-falcons-pyromania-serves-up-the-prey/):

- the fire and the hunters: they "flush out smaller birds, insects, frogs and other prey";
- carrying: "a whistling kite flying about 20 meters [66 feet] in front of him with a smoking stick in its
  talons"; "transporting them over 50 meters [164 feet], dropping them, and, thus, igniting unburned grass";
- how many: "there are several hundred of us there, we can all get a meal" (Robert Gosford, one of the
  authors, putting it as the birds might);
- the places: "the Ranger uranium mine near Kakadu, Northern Territory", "the Barkly Tablelands", "Mount Etna
  Caves National Park, Central Queensland".

`birds.rs` is that: nine kites wheel over the burning front, stoop on the grasshoppers the flames drive out of
the grass downwind, and, with "Kites carry fire" on, now and then one takes a burning stick from the front,
carries it forward over a creek or a track and drops it, and the grass there catches. Every few seconds one also turns back with its stick
and drops it on the line the reader's kite held when it turned, a couple of seconds ahead (where the grass is
thick: `Fire::drop`), so a kite that never steers is soon burnt. That is the game's, not the birds': no
report says a kite aims fire at another bird. The grasshoppers are drawn three times their size, or a phone would show them as specks. Invented: nine kites
(the reports say hundreds; nine is what a phone shows clearly); only grasshoppers as prey (the most
countable of the "insects"); the carrying distances (tens of metres, the toy's scale; the reports go to 50 m and
more); the stooping and wheeling as drawn.

**The fire.** Kakadu National Park, "Caring for Country"
(https://kakadu.gov.au/discover/culture/caring-country/): "As the land dries out, this vegetation can become
fuel for dangerous bushfires." "We light small, cool and patchy grass fires across the landscape during the
early dry season"; "Using small fires also means animals have plenty of time to escape to unburnt habitat".

`fire.rs` is a grid of grass cells, each with its fuel; a burning cell lights its neighbours, much faster
downwind than across or upwind, so the head of the fire runs with the wind and its flanks creep; a creek or a
track (bare cells) stops it unless a kite carries it over. Flames stand taller where the grass is thicker.
Drawn, not measured: the rates of spread (chosen so the head comes on at a pace a thumb can steer, and found in
no source here as metres a second); the flames' heights (up to 2.8 m in the thickest grass, low enough in thin
grass to fly over); the lumps of thick and thin grass, the creeks and tracks; the lines of fire coming one
after another, as if a burn were lit in strips upwind. Real early dry-season burns are "small, cool and
patchy"; the toy's fronts are taller and closer together than that, so there is always fire to fly into.

**The kite going the wrong way.** The toy's one kite flies into the fire, the way the kites in the reports go
to the smoke while everything else flees it, and takes the grasshoppers at the flames' edge; a tall flame
burns it and the next kite comes. Its loop is a game's, not a bird's: the closer to the flames a grasshopper
is taken, the more it counts, takes in a row make a chain, and the pace rises as the kite goes on (`against`,
the crate the four wrong-way toys share). Invented.

## The look

*The Old Man and the Sea*, Aleksandr Petrov, Pascal Blais Studio, Montreal, 1999. Wikipedia
(https://en.wikipedia.org/wiki/The_Old_Man_and_the_Sea_(1999_film)): "pastel oil paintings on glass"; Petrov
worked "using his fingertips instead of a paintbrush on different glass sheets positioned on multiple levels,
each covered with slow-drying oil paints"; "After photographing each frame ... he had to slightly modify the
painting for the next frame"; more than 29,000 frames, painted from March 1997 to April 1999, shot with an
IMAX camera on a motion-control stand.

`glass.rs` keeps that process rather than a filter over a drawing. There are two sheets of glass at two
levels, the ground and what is above it (smoke, birds, the kite), and the paint stays on them from one frame
to the next. Each painting (24 a second; 12 with Reduce Motion) starts from the last. The old paint is
smeared along the way the ground moves and dragged a little, as a fingertip drags oil. Then `scene.rs` lays
new strokes over it: short dabs and wipes, never whole shapes. The upper sheet is thinned each time, as
Petrov wiped back what had moved. The two sheets are photographed together under a lamp with the glass's
grain. Each stroke is a fingertip's drag (`finger.rs`): a few streaks side by side, thinning as the paint
runs out, broken where the finger lifts; and each painting also drags the old paint a little sideways
before the new strokes go on, so what is left of the frames before smears instead of only fading. Invented: the number of sheets (Petrov used more), the half resolution of the paint, the palette (a
dry-season afternoon: straw, red earth, char, flame and haze, not the film's sea), and the stroke shapes.

## The sound

The film's music is by Normand Roger and Denis L. Chartrand; its sound by Marcel Pothier (Canadian Film
Encyclopedia, https://cfe.tiff.net/canadianfilmencyclopedia/content/films/old-man-and-the-sea). Its world is built
of sound effects laid with the score.

`sound.rs` takes that sound stage's way of making fire: a crackle like cellophane crushed by a microphone, a
flag's flutter for the rush of flames, a soft thump when a stick's fire takes. Under it are plucked strings
(a Karplus-Strong string) on a pentatonic scale, one note for each grasshopper taken, rising as a chain goes
on. Over it are the kites' calls: the whistling kite's long falling whistle and stuttering rise, and the
black kite's thin whinny, drawn as pitch contours from field descriptions, not from recordings. Invented, all
of it: no stage recordings of the film were used, and the scale and the contours are the toy's.
