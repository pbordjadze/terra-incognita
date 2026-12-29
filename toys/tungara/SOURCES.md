# Túngara: sources

Túngara frogs (*Engystomops pustulosus*, formerly *Physalaemus pustulosus*) calling in a puddle at Gamboa,
Panama, at night. Every page below was fetched on December 28, 2026; quotations are verbatim. What is drawn
or invented rather than measured is said under each heading.

## The real thing

**The call.** Wikipedia, "Túngara frog" (https://en.wikipedia.org/wiki/T%C3%BAngara_frog):

- "Males produce a call that consists of a whine, and can also add up to seven short chuck sounds to their
  mating call." "Whine is a long, frequency-modulated sound with five harmonics, fundamental frequency
  sweeping from 900 Hz to 400 Hz"; "Chuck is a short, high amplitude burst of sound with 15 harmonics,
  fundamental frequency of about 200 Hz", "dominant frequency of about 2500 Hz", "duration of about 45 ms."
- "Males produce complex calls more often when there are other calling males nearby, forming what is known
  as a chorus." "When males are alone, they produce mostly simple calls".
- "They favor complex calls over simple calls, low frequency chucks over high frequency chucks", "as well as
  ripples in the water caused by its production, to locate her new mate."
- "frog-eating bats, Trachops cirrhosus, and blood-sucking flies, Corethrella spp., prefer complex calls to
  simple calls." "The mating calls of túngara frogs increase their risk of falling victim to predators such
  as fringe-lipped bats", "with more complex calls increasing the ability of bats to detect the frogs."
- "During the breeding season, the males group together at night in temporary pools and call to attract
  mates." "amplexus occurs at the edge of the water and the male creates a foam nest in which the eggs are
  laid". "is a small species of terrestrial frog growing to a length of between 25 and 35 mm".

**The chorus's timing and the females' choice.** L. C. Larter and M. J. Ryan, "Female Preferences for More
Elaborate Signals Are an Emergent Outcome of Male Chorusing Interactions in Túngara Frogs", *The American
Naturalist* (2023; the accepted manuscript at https://par.nsf.gov/servlets/purl/10554926), on frogs from
"urban breeding sites around Gamboa, Panama":

- "When chorusing, túngara frog calls consist of a whine typically followed by one to three chucks." The
  whine is "a continuous descending frequency sweep whose fundamental frequency changes from ∼1,000 to
  ∼450 Hz over ∼330 ms".
- "When possible, males call in the silent gaps following rivals' calls, resulting in alternation in smaller
  choruses where silence is plentiful". "As choruses became larger and silence became increasingly scarce,
  males exhibited a shift in the way they timed their calls": "the following call beginning just before the
  leading call's chuck". "Calls beginning ∼50 to ∼225 ms after onset of any chorus-mates' whine were
  exceedingly rare in all chorus sizes, suggesting strong inhibition by the high-amplitude beginning of all
  chorus-mates' whines."
- "Females strongly preferred leading calls when following calls began 50 or 400 ms after the leading call"
  but "switched to strongly preferring following calls when following calls began 250 and 350 ms after the
  leading call, that is, when any part of the first 150 ms of the following call's whine overlapped the
  leading call's chuck."
- "Playback experiments revealed that such overlap reduced the attractiveness of calls to females but that
  appending additional chucks mitigated this effect. Thus, more elaborate calls were preferred when calls
  suffered overlap, although they were not preferred when overlap was absent." "males overwhelmingly
  produced two-chuck calls in even the largest choruses". Females "prioritize call complexity over call
  order, preferring complex following calls over simple leading calls".

L. C. Larter and M. J. Ryan, "Sensory-motor tuning allows generic features of conspecific acoustic scenes to
guide rapid, adaptive, call-timing responses in túngara frogs", *Proc. R. Soc. B* 291: 20240992 (2024;
https://par.nsf.gov/servlets/purl/10554895), on males "from urban breeding sites around Gamboa, Panama
(9°070″N, 79°419″W), near the facilities of the Smithsonian Tropical Research Institute": "In smaller túngara
frog choruses (≤3 males) males alternate calls without overlapping"; "males of this species exhibit an
effector delay (the time elapsing between a call being triggered and actually being produced) of ~50 ms";
"Immediately after calling, males exhibit an absolute behavioural refractory period".

**The ripples.** Leiden University, "Call-induced water ripples put frogs at risk of bat predation" (January
2014, on Halfwerk, Jones, Taylor, Ryan and Page, "Risky Ripples Allow Bats and Frogs to Eavesdrop on a
Multisensory Sexual Display", *Science* 343: 413–416;
https://www.universiteitleiden.nl/en/news/2014/01/call-induced-water-ripples-put-frogs-at-risk-of-bat-predation):
calling also stirs the water, rival frogs and frog-eating bats both pick the ripples up, bats attacked model
frogs more often when ripples were added, and "Frogs quickly stop calling when disturbed, but they cannot
stop the ripples that fade out slowly on the water surface."

**The bat.** Wikipedia, "Fringe-lipped bat" (https://en.wikipedia.org/wiki/Fringe-lipped_bat): "They hunt by
following sounds of insects and frogs"; "It is medium in size, about 32 grams."

**The place.** Wikipedia, "Gamboa, Panama" (https://en.wikipedia.org/wiki/Gamboa,_Panama): "Gamboa is located
on a sharp bend of the Chagres River at the point which feeds Lake Gatun." "In September 2016, the Smithsonian
Tropical Research Institute inaugurated its Gamboa Laboratory."

**How the toy follows them** (`src/pond.rs`). A call is a whine of 330 ms (falling 1000 to 450 Hz) and up to
seven chucks of 45 ms. Each frog no one plays keeps his own pace (1.2 to 2.6 s between calls), never starts
within 225 ms of a rival's onset, mostly answers in the silence after a rival's call ends (about 60–140 ms
after, the 50 ms effector delay included), and in a chorus of three or more sometimes starts 250–310 ms after a
rival's onset, just before his chucks. Alone he gives mostly simple calls; in company one to three chucks,
two most often. Every call the keeper hears is judged once: a chuck is hidden if it falls in the first 150 ms
of a rival's whine; the whine is worth 1, the first chuck heard 1.2 more and each further one 0.25; the leading
call of a close pair (onsets within 450 ms) gains 0.3, the following one loses 0.3, unless chucks were hidden.
A female swims to the male whose calls lately drew her most (that worth, fading over 3.5 s) and changes her
mind only for a much stronger pull. These weights, her swim of about 9 s, a female every 10–15 s and three at
most, amplexus of 7 s ending in a foam nest, and a night of two minutes with nine seconds of rain between are
ours, set so a round can be felt.

The bat comes once the chorus has called enough (chucks and ripples, about half a minute of an even chorus;
the weights invented), circles for 4 s while most of the males fall quiet (the "stop calling when disturbed"
above), then closes on the male whose chucks and ripples are strongest (ripples fading over 1.6 s, after the
frog is quiet) and takes him if he called in the last 0.9 s or his ripples are still strong. A taken male's
place is empty for 5 s; then another male swims in. The bat's wings, its circling and its speed are drawn,
not measured. Nests are washed off by the rain between nights: invented (the eggs' fate is not followed).

**Drawn larger than life.** The frogs are 25–35 mm; the camera is low at the water's edge, 11 cm from the
front frog, as a close-up flash picture would be. The sac's size, the frogs' poses, the ripples' speed
(6 cm/s) and their life (2.6 s), the far street lamp (the breeding sites are urban: its place is ours) and the
bank are drawn.

## The look: Edgerton's multiflash photographs

- Harold Edgerton (Wikipedia, https://en.wikipedia.org/wiki/Harold_Eugene_Edgerton): "Edgerton was appointed a
  professor of electrical engineering at the Massachusetts Institute of Technology (MIT) in 1934." "He is
  largely credited with transforming the stroboscope from an obscure laboratory instrument into a common
  device." "When taking multiflash photographs this strobe light equipment could flash up to 120 times a
  second." "In 1940, his high speed stroboscopic short film Quicker'n a Wink won an Oscar."
- *Quicker'n a Wink* (Wikipedia, https://en.wikipedia.org/wiki/Quicker%27n_a_Wink): a 1940 short documentary
  directed by George Sidney, produced and narrated by Pete Smith, about "stroboscopic photography and the work of
  Doc Edgerton, a professor at the Massachusetts Institute of Technology"; it won Best Short Subject (One-Reel)
  at the 13th Academy Awards; black and white, 10 minutes.
- The method (International Photography Hall of Fame, https://iphf.org/hof-harold-edgerton): "the subject
  needed to be in total or near darkness until the flash had exposed the film." "Therefore the camera's shutter
  was opened and the exposure was determined by the duration of the flash." Edgerton helped "pioneer the
  stroboscopic and multi-flash methods of capturing images."
- What multiple flashes do to one negative ("Some Stroboscopic Spinoffs in Photographic Technology", RIT,
  mirrored at https://luk.staff.ugm.ac.id/fotografi/off/www.rit.edu/andpph/text-strobe-spinoffs.html): "a
  stroboscope is set to repeat at a known frequency"; "The subject, placed against a black background,
  executes its motion"; "stationary parts of the subject are multiple exposed building up high densities."
- The lamp (Wikipedia, "Flashtube", https://en.wikipedia.org/wiki/Flashtube): "The flashtube was invented by
  Harold Edgerton in the 1930s as a means to take sharp photographs of moving objects."

**Here** (`src/plate.rs`, `plate.wgsl`, `plate_add.wgsl`, `scene.rs`): the shutter is open and the puddle is
dark; a stroboscope beside the lens fires 15 times a second. Each flash paints the puddle as it is at that
instant, lit only by the lamp, its light falling with the square of the distance (so the bank is dim and the
forest behind it black), into an exposure, which is added to the plate. What keeps still builds up to full
density; what moves (a sac swelling, a female's kick, the bat) is laid down once a flash, a row of separate
images with the dark between them. So that the plate can be a moving picture, its older images fade: each
flash makes 0.3 of it, so an image five flashes older keeps about a sixth of the newest's light, and the newest
is always the brightest. The sac's skin is drawn as a dark bubble with a thin hard bright edge, and it fills evenly through
the whole whine (drawn, not measured), so each of the whine's five flashes leaves an outline a size bigger,
the full one, held through the chucks, the brightest. Each flash is painted at its own instant, not the
screen's frame, so a moving thing's images fall evenly apart. The bat is drawn as a solid silhouette, small
enough to clear its last image, and its strike is a column straight down with its wings held up, in seven
flashes, each finding it a whole step lower with the dark between; it holds over the frog for three flashes
(the brightest image) and is gone in two; its path and speeds are drawn. The plate is developed with a
shoulder (density saturates), grain and the lens's fall-off, and printed in black and white. Ours, not the
sources': the flash rate, the fading plate, the tone curve, the grain, the dawn's light in the sky between
nights and the distant street lamp, steady on the open shutter.

## The sound: the chorus on Voders

Wikipedia, "Voder" (https://en.wikipedia.org/wiki/Voder): "It was invented by Homer Dudley in 1937–1938";
"Performances on the voder were featured at the 1939 New York World's Fair and in San Francisco." "A buzz tone
generated by a relaxation oscillator produced the voiced vowels and nasal sounds." "A hissing noise produced by
a white noise tube created the sibilants." Both "passed through a bank of 10 band-pass filters that were
selected by keys", "with the pitch controlled by a foot pedal." "The operator could select one of two basic
sounds by using a wrist bar." "Additional special keys were provided to make the plosive sounds such as 'p' or
'd'."

*Quicker'n a Wink*'s own sound isn't described in the pages found (its narrator was Pete Smith); the toy is
voiced instead with its years' electrical voice, the Voder, which is a machine for exactly what a túngara
does: a buzz whose pitch falls, shaped by bands.

**Here** (`src/voder.rs`): each frog has a Voder of its own, placed where its frog is in this phone's view. The
whine is the buzz (a ramp that charges and snaps back, unsmoothed) with the pedal falling from 1000 to 450 Hz
over 330 ms, through the keys that hold its first five harmonics, loudest at the start. A chuck is a stop key:
the buzz at about 200 Hz through the upper keys for 45 ms, strongest in the band round 2500 Hz. The hiss
through the low keys, pulsing, is the bat's wings (louder as it closes, a rush when it strikes); through the
middle keys in short wet bursts, a male kicking up the foam; through the upper keys, the rain, with a stop key
for a drop now and then. Under the chorus the night goes on, quiet, on three machines of its own: a cricket
(the buzz at 4.5 kHz through the top keys, chirps of two to five pulses at an uneven pace, in bouts with
rests between), a katydid (the hiss through the highest keys, beating about 55 times a second, its rate
wandering, in long uneven stretches with silences) and drips from the leaves (a short falling buzz through the middle keys).
The insects and their rates are ours: the pages found don't say which call at Gamboa's puddles. A loudspeaker's band (90 Hz to 6.5 kHz) and a soft limit after. Ours, not the
sources': the ten bands' edges (0–225, 225–450, 450–700, 700–1000, 1000–1400, 1400–2000, 2000–2700, 2700–3800,
3800–5400, 5400–7500 Hz), the keys' weights, the envelopes, the loudspeaker.

## Played together

Each friend's phone is a frog in the same puddle, their seat's slot, and each sees the puddle from behind its
own frog (the same world, the frogs' places turned). On every phone a friend's frog carries the light of their
own lamp: he is brighter than the pond's males, a round soft spot of light about him, his ripples brighter.
When a friend comes, their frog swims in, laid down by every third flash (a row of him coming), and their
lamp comes up with a ring on the water and a splash; when they go, it goes out and their frog dives off in
toward the middle, the stroboscope finding him three times in the leap (each pose painted by one flash, the
dark between), then rings where he went in, and after a few seconds a male of the pond's swims into the empty place. (The lamps are ours: a
way to see who is who on a black-and-white plate.) A friend's whine is heard when their word arrives (lag),
their chucks when they let go. The lowest seat keeps the world: the frogs no one plays, the females, the bat,
the night and the judging of every call it hears; when it leaves, the next carries on from the last world it
was sent. (`src/room.rs`, `src/net.rs`, `src/look.rs`.)
