# Bats: sources

What is real, what is drawn, and where each comes from. No data file is bundled: the dusk, the land and
the bats are worked out from the constants and rules in `src/`.

## The place (real)

- **Bracken Cave**, on the northern edge of San Antonio, Texas, in the Hill Country: the summer home of
  the world's largest bat colony, "more than 15 million Mexican free-tailed bats" from about March to
  October (Bat Conservation International, cited by the Texas Parks and Wildlife Department's
  brochure, https://tpwd.texas.gov/publications/pwdpubs/media/pwd_bk_w7000_1411.pdf; other outlets
  give up to 20 million). They come out at dusk to feed, for hours; the emergence shows on weather
  radar.
- **Hawks hunt the emergence.** Swainson's hawks taking Brazilian (Mexican) free-tailed bats as they
  leave their roost: C. H. Brighton, L. Zusi, K. McGowan, M. Kinniry, L. N. Kloepper & G. K. Taylor,
  "Aerial attack strategies of hawks hunting bats, and the adaptive benefits of swarming",
  *Behavioral Ecology* 32 (2021) 464–476 (studied at a cave in New Mexico, not Bracken). They found no
  stereotyped escape by single bats, and that lone bats were caught far more often than their share.

## The rules (drawn, after the real behaviour)

- A bat leaving the cave circles as it climbs, pulled toward the column's radius; at the column's top
  each takes a lane in one of two streams and follows a point a little ahead on it. Speeds (about 10
  m/s climbing round, 16 m/s in the streams) are of the right order for free-tailed bats; the column's
  height, the streams' paths and the pulses of the emergence are drawn.
- The ripple is drawn: a bat within sight of the hawk jinks aside and down, and a bat within 3.6 m of
  one that jinked copies it 0.07–0.16 s later, a little weaker, unless it jinked in the last 1.8 s (an
  excitable medium, the same family of rule as a stadium's wave). Bats also keep clear of the hawk.
  Real bats' escapes are not known to pass on like this (Brighton et al., above); it is the toy's
  picture of a startle spreading through a crowd.
- The hawk follows the finger on a spring, so a flick is a stoop; it folds its wings when fast and is
  drawn larger than life (a 1.3 m wingspan, shown at least 30 points across) so it can be seen.

## The look (drawn)

- The sky (a dusk gradient toward the west, the Earth's shadow behind, thin clouds, the first stars),
  the hills, the scrub, the sinkhole and the near junipers: drawn in `land.wgsl`, no data.
- The sound: below, *The sound*.

## The look: a pinscreen film (after the real method; the details drawn)

- **The pinscreen**, made by Alexandre Alexeieff and Claire Parker, "between 1932 (first tests) and
  1935" (https://en.wikipedia.org/wiki/Pinscreen_animation); the patents were in Parker's name
  (https://en.wikipedia.org/wiki/Claire_Parker). Their first pinscreen film was *Une nuit sur le mont
  chauve* (Night on Bald Mountain, 1933), which "took the couple two years to make"
  (https://en.wikipedia.org/wiki/Alexandre_Alexeieff).
- **How a picture is made**: "The screen is lit from the side so that the pins cast shadows", and
  "The white screen becomes darker the farther the pins are pushed out"; the films "have a monochrome
  nature, due to the images being created using shadows over a white surface". Frames are made "one at
  a time, each frame being the incremental modification of the previous one", the pins pressed with
  tools (Pinscreen_animation, above). Screens have had "between 240,000 and 1 million" pins (Claire_Parker).
- **Here** (`src/pinscreen.rs`, `pinscreen.wgsl`, on the kit's `film`): the dusk is drawn as before, then
  read into 360 pins across the screen's short side, each pushed out as far as the picture is dark
  beneath it; each pin's shadow falls down and to the right, up to 4.6 pins long. Drawn, not sourced:
  the pin count and spacing (rows offset by half), the shadows' direction and length, the pins' small
  lean, the lamp pooled low over the cave, the sparkle of pin heads, twelve frames a second (each shown
  twice), the grain and flicker, the hawk drawn pale inside a dark edge so it reads against both the
  deep sky and the glow. Pins pushed by a program, not by hand: the toy's picture of the method.

## The sound: an orchestra off a 78

- The film's soundtrack was a commercial record: "Musique : Moussorgsky arrangement de Rimsky Korsakoff
  Hamelle et Bessel, éditeurs"; "Disque His Master's Voice, interprété par le London Symphony Orchestra, sous
  la direction d'Albert Coates"; "Film 35 mm noir et blanc, sonore" (Centre Pompidou,
  centrepompidou.fr/en/ressources/oeuvre/cezK8g). No source found says the makers made any sound of their
  own; the music came off a disc.
- Here (`src/sound.rs`) an orchestra, synthesised, plays the dusk, and is heard as off a disc. The strings
  are the column by the cave mouth: a whirling figure in D minor (the key of Mussorgsky's piece), bowed
  tremolo, the octave above joining as the column thickens. The brass, a low D minor chord, is struck the
  moment a finger dives and swells with the stoop. A swerve running down the stream is a woodwind run down
  the scale; a bat taken, the timpani and a cymbal. Then the disc: one groove, so near mono; a band of
  roughly 100 Hz to 5 kHz; the needle's hiss and crackle; the turntable's wow once a turn at 78 rpm, and a
  scratch ticking at every turn.
- **Drawn, not sourced:** the figure (not Mussorgsky's notes), the voicing, every level; the recording's
  band (an estimate), the wow's depth, the crackle and the scratch. Coates's record was not heard.
