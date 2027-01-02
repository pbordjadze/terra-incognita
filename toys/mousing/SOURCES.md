# Mousing: sources

Every quotation below is from a page fetched while the toy was built (December 28, 2026). What is ours and
not from a source is said so.

## The real thing

J. Červený, S. Begall, P. Koubek, P. Nováková and H. Burda, "Directional preference may enhance hunting
accuracy in foraging foxes", *Biology Letters* 7 (3): 355–357, 2011, https://doi.org/10.1098/rsbl.2010.1145
(the record at the Czech Academy of Sciences:
https://asep.lib.cas.cz/arl-cav/en/detail-cav_un_epca-0354391-Directional-preference-may-enhance-hunting-accuracy-in-foraging-foxes).
From the summaries fetched (phys.org, January 14, 2011,
https://phys.org/news/2011-01-predation-foxes-aided-earth-magnetic.html; National Geographic,
https://www.nationalgeographic.com/science/article/foxes-use-the-earths-magnetic-field-as-a-targeting-system):

- phys.org: "A total of 84 wild red foxes were observed in 65 locations in the Czech Republic", "to make
  hunting jumps on 592 occasions in total", "with their body aligned in a roughly north-easterly direction";
  "Burda said their favorite hypothesis is that the fox uses information on the Earth's magnetic field as a
  range finder".
- National Geographic: "They found that foxes strongly prefer to jump in a north-easterly direction, around
  20 degrees off from magnetic north." "If they pounced to the north-east, they killed on 73% of their
  attacks;" "if they jumped in the opposite direction, they success rate stayed at 60%." "In all other
  directions, only 18% of their pounces were successful." The mechanism is a hypothesis, not proven; the
  same page gives John Phillips's picture of it: "Imagine you had a flashlight attached to your belt that
  was pointed down at the ground at a fixed angle of say 60 degrees."

In the toy (`hunt.rs`): the line is 20° east of north and its opposite, within 16°. The study's success
rates are not imposed as dice: a leap along the line gets the hypothesised "shade" (a violet arc on
the snow where the leap will land, and the snow over the vole darkened when the arc lies over it, where
the sound and the shade meet: the rangefinder made visible, our invention) and a larger reach for the
nose (0.46 m against 0.3 m by ear alone), so leaping along the line is easier, as it was for the foxes.
Ours, not from the study: the leap's lengths (0.3 to 3.4 m) and the crouch that sets them, the vole's
speed and pauses, its bolting after a near miss, that north is the top of the screen (magnetic declination
in Bohemia is a few degrees and is ignored), the low winter sun in the south throwing shadows north.
The vole is heard under the snow and seen only as the snow trembling over it.

## The look

Hermína Týrlová (1900–1993), *Sněhulák* (*The Snowman*), Krátký film Praha, Filmové studio Gottwaldov,
1966, about 9 minutes, music by Zdeněk Liška (credits: rarebit.org, https://rarebit.org/?p=9660; Zlín Film
Festival archive, https://archiv.zlinfest.cz/en/film-detail?id=19711, "A boy builds a snowman next to his
house."). Wikipedia (https://en.wikipedia.org/wiki/Herm%C3%ADna_T%C3%BDrlov%C3%A1): born "11 December
1900 in Březové Hory", "In 1941, she moved to Zlín in eastern Moravia to work with Ladislav Kolda at Bata
Studios, where she remained for the rest of her life." (Zlín was called Gottwaldov from 1949 to 1989.)

Her wool films, from Animation Obsessive, "A Legend's Animated Wool"
(https://animationobsessive.substack.com/p/a-legends-animated-wool):

- "The team laid strands of wool onto glass and arranged them into characters."
- "All were shot “flat,” with wool strands on sheets of glass under the camera."
- "Footage from the studio shows the artists animating the characters with tweezers and their fingers."
- "A Wooly Tale was done primarily “on ones” (24 new frames of animation per second)."
- Týrlová: "Wool is delicate, tender and malleable"; the "wispy line of wool looks magical in the right
  lighting."
- The wool films listed there: *Two Balls of Wool* (1962), *A Wooly Tale* (1964), *The Snowman* (1966) ("Here,
  it’s winter, and a snowman comes to life."), and others to 1969.

As built (`wool.rs`, `scene.rs`, `glass.wgsl`):

- Every mark that moves, and every mark of the meadow, is a strand of yarn or a tuft teased from one: a
  strand is two to six plies twisted round its middle, with loose fibres standing off it; a tuft is short
  curled fibres. The fox's body is rows of strand laid side by side and an outline strand, as tweezers would
  lay them; nothing is a filled shape.
- The camera looks straight down at the glass, so the meadow is seen from above, north up.
- On ones: a new arrangement each 1/24 s. What was moved is laid again a little differently (its fibres
  shift: the "boil"); what nobody touched lies exactly as it did (the same seed, the same strand).
- Under the glass a card: the snow painted on it, faintly mottled, and the lee of each drift and every
  shadow washed on it in blue (ours: the sources do not say what was under the glass).
- The wool on the glass throws a soft shadow on the card below, offset from the lamp (the gap between
  glass and card); the side light catches the strands' lit edges and shines through their loose fibres.
- Dust on the glass stays put from frame to frame; the lamp's sheen sits in one corner; each frame its own
  grain, a little gate weave, colour negative's soft shoulder.
- The round's dusk is the table's lamp going down; between rounds it nearly goes out and comes up again.

Ours, not attested: the colours of the yarns, the card's colours, the lamp's place, the snow and grass as
wool, the score (each vole caught hung by its tail from a red yarn, the blue button sewn on past the best
round, three balls of wound white wool on the yarn's end for the misses left), the beat the meadow holds still
on a catch with a ring of straw-gold yarn thrown round it, the fox backing out of an empty hole after a
miss, the compass rose stitched in the snow (its north arm red and lettered, the line 20° east of
it in the shade's violet), the fox laid about a third bigger than life so it reads at a phone's size, and that the
film's snow looked like this at all (the film itself was not seen; only its credits and synopsis).

## The sound

The instrument: the dudy, the bagpipe of South Bohemia and the Chod country. From Wikipedia's "Bock
(bagpipe)" (https://en.wikipedia.org/wiki/Bock_(bagpipe)): "The drone of the Bock is usually pitched two
octaves below the tonic of the chanter."; "The single drone and single chanter have cylindrical bores and
employ single reeds."; it is now mainly played in the Czech Republic, particularly in South Bohemia at
Strakonice, and the current kind is generally bellows-blown.

The film's own score was Zdeněk Liška's; the toy does not imitate it (another toy on the globe already
plays in the manner of Liška's studio). It takes the place's own instrument instead, as a 1960s film's
mono optical track would carry it.

As built (`sound.rs`): two single reeds on cylindrical bores (odd harmonics: a sine pushed into a rounded
square, brighter the harder it is blown), the drone two octaves under the chanter's keynote. The chanter
slides from note to note without a break (ours: a bagpipe's way, not from a fetched page on the dudy). A held crouch climbs the scale as
the leap grows, so the leap's length can be heard; a leap is a quick run up; a catch the jaws' snap and the vole's
three falling squeaks at once, then a cadence home, longer the more voles hang on the yarn; the best round an octave leap; a miss a soft low flump of empty snow, the bag's falling groan, the fox's sneeze and
the vole's two rising chirps from where it is; the leap's push a tenth of a second of crunched snow. The drone
sags and dies as the light goes and starts again with a squawk at dawn. The meadow's own sounds: the vole
under the snow as a crackle of tiny high grains, placed left or right where it is (the game is listening
for it: kept in stereo, though a 1966 print was mono), the snow's crunch at a step, the dive's thump, the
fox's sneeze after a miss. All through a sound print's band (about 90 Hz to 6.5 kHz), its hiss and its
sprocket wow. Ours, not attested: the keynote (E♭, a common bagpipe pitch, not found for the dudy in a
fetched source), the scale (major with a flattened seventh above), the tunes, every sound of the meadow.
