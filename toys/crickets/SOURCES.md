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
  into step in a second or two. A player's chirps are heard by each field cricket four times in ten.
- Each cricket's own rate is up to 4% off the field's; with the temperature's rule off, each takes a rate
  of its own, half to one and a half times the field's at 65 °F.
- Rests: a cricket rests for 2 to 7 seconds about once a hundred chirps, listening all the while.
- The night: 74 °F at dusk cooling toward 56 °F over seven minutes, then a short day before the next
  dusk. A plausible August night in Medford, not a record of one.
- The pulses' rate kept in step with the chirps' (52 a second at 77 °F); the tone falling 9 Hz a degree.
  Both slow and fall in tree crickets as it cools; these slopes are ours.
- The crickets' eyes are a cartoon's. Ballou Hall on the hill is a silhouette after it, not a drawing of it.
- A player's steady lag (up to a fifth of a cycle late) is learned and forgiven: a phone's sound and a
  television's are each a little late.

## The look

**The Stereoptical Process.** Max Fleischer, "Art of making motion picture cartoons", US patent
2,054,414, filed 1933, granted September 15, 1936 (https://patents.google.com/patent/US2054414A/en):
background objects drawn "each on separate cards", set in grooves on a platform "spaced from the
foreground and from one another suitable distances to give the correct perspective"; "this platform is
pivoted at 22 whereby the same may be moved intermittently across the field of the camera", the sky
taking "longer to traverse the field of the camera than the intermediate backgrounds"; "the foreground
characters or objects are drawn on a transparent medium such as a celluloid sheet"; foreground lamps and
background lamps, each with a light wheel of coloured discs: "By employing these light wheels I am
enabled to use the same drawings when depicting the changing of lighting effects."

Wikipedia, *Popeye the Sailor Meets Sindbad the Sailor*: "Many of the scenes in this short feature make
use of the Fleischer's multiplane camera 'Stereoptical Process', or 'Setback Tabletop' process, which
used modeled sets to create 3D backgrounds"; "produced in Technicolor and released to theatres on
November 27, 1936". Wikipedia, *Multiplane camera*: the Fleischer apparatus "used three-dimensional
miniature sets built to the scale of the animation artwork". Wikipedia, *Fleischer Studios*: in New York
on Broadway from 1929 to 1938; by 1936 the studio had moved to three-color Technicolor.

As built (`set.wgsl`, `cel.rs`, `camera.wgsl`): four painted cards (the hill and hall, the treeline, the
meadow, the shrubs) stand in front of the sky card; the platform turns slowly through the night, each
card crossing at its own speed, the sky slowest; each card throws the background lamps' shadow on the
one behind and shows its lit cut edge; the light wheels turn from dusk to moonlight to the small hours,
dawn and day. The cel (the vines, leaves, flowers, crickets and the thermometer) is inked with a keyline
and painted flat on its back, lit by the foreground lamps. The set is photographed on twos, the cel on
ones. The camera is three-strip Technicolor printed by dye transfer: three records, three impure dyes, a
hair's misregistration. **Ours:** the patent's cards rather than Sindbad's modelled sets; the gouache
texture; the dyes' impurities and the registration error are our reading, not measured from a print.

The phones' words are lettered by hand in capitals, white with a dark keyline over the scene, after the
studio's sing-along Screen Songs (Wikipedia, *Fleischer Studios*, in paraphrase: the Screen Songs revived the
sing-along bouncing-ball format from 1929); the letterforms are ours.

## The sound

- **Each cricket's chirp** follows Walker's figures above: a sine near 2.8 kHz with a trace of its
  octave, in five or eight pulses grouped 2, 3, 3, each pulse up fast and down slower. Field crickets each
  have their own place left to right and a tone a few tens of hertz from the next.
- **The next field over**: four quieter chirps far left and right, at the field's rate on a beat of their
  own, their pulses smeared by the distance (Dolbear's adjoining field).
- **The band** is an invention in the manner of a mid-1930s cartoon studio's band (the studio's music:
  Wikipedia, *Fleischer Studios*, in paraphrase: Lou Fleischer musical supervisor 1930–42, Sammy Timberg
  1932–42; the instruments of its band are not given in what was fetched): a plucked string
  bass on beats one and three, brushes on every beat, and a vibraphone tune of our own in F, played only
  while the chorus is in unison, on its beat, so its tempo is the crickets' and slows as the night cools.
- Everything passes through the print's optical track (`toy_kit::voice::optical::Track`, 7 kHz, a little
  hiss), over a breath of low night air.
- **Round a big screen**, each phone sounds only its own cricket; the screen sounds the field, the next
  field and the band, never the phones' crickets. Alone, one device sounds all of it.

## The museum's links

Each fetched before it was written in: the patent (Google Patents), Singing Insects of North America's
page and recordings, Dolbear's paper (archive.org), and the Concise Encyclopedia of Tufts History's entry.
