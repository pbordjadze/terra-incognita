# Fog Beetle: sources

What the toy follows and what it draws. It loads no data: the dune and the beetle are a few rules
(`src/dune.rs`), the set is drawn by code (`src/set.wgsl`, `src/puppet.rs`), the sound is made live
(`src/sound.rs`). Every quotation below is from the page named, fetched on December 28–29, 2026.

## The place

- **Gobabeb, in the Namib, Namibia** (the toy's light at 15.042° E, 23.561° S, the station's own
  coordinates). The Gobabeb Namib Research Institute (https://gobabeb.org/): "Gobabeb sits in the heart of
  the hyperarid Namib Desert", with "the Sand Sea to the south, the Gravel Plains to the north, and the
  riparian woodlands of the ephemeral Kuiseb River"; "Gobabeb also is situated on the ecotone between fog
  and rain precipitation". The page does not say whether visitors can stay, so the toy's link says only
  "Read about Gobabeb".
- **When the fog comes.** The Baseline Surface Radiation Network's record for its Gobabeb station
  (https://doi.pangaea.de/10.1594/PANGAEA.805117): "There are regular fog events varying in frequency over
  the year"; "Usually the fog appears in the second half of the night and disappears a few hours after
  sunrise"; the station at 407 m, -23.5614, 15.04198. The toy's round is one such morning: the fog thick
  as the sun rises, burned off by the time it is about 20° up (the sun's height is drawn, not measured).
- Wikipedia's "Gobabeb" gives about 94 fog days a year; its page asks for more citations, so the toy
  says nothing of how often.

## The rules it follows

- **The beetle and its stance.** T. Nørgaard and M. Dacke, "Fog-basking behaviour and water collection
  efficiency in Namib Desert Darkling beetles", *Frontiers in Zoology* 7:23 (2010)
  (https://pmc.ncbi.nlm.nih.gov/articles/PMC2918599): "The ventral side of the beetle was held at an angle
  of approximately 23° (22.7 ± 0.65°, mean ± SE, N = 15) to horizontal"; of four species, "only
  *O. unguicularis* could be observed to actively collect water from the fog"; live beetles "assumed a
  fog-basking position after 114.5 ± 9.28 sec."; after two hours *O. unguicularis* "had collected
  0.16 ± 0.03 (mean ± SE) ... ml of water". Its elytra are smooth with regular grooves (the same study),
  so the puppet's wing cases are carved with grooves, not bumps. `dune::STUDIED` is the 23°; the pilot
  (the beetle left alone) stands timidly, its head only a little down, and bows near it only now and then,
  so a reader who holds it there drinks several times more (`dune::tests`).
- Wikipedia, "Onymacris unguicularis" (https://en.wikipedia.org/wiki/Onymacris_unguicularis): in fog
  "these beetles climb sand dunes and stand on their forelegs to collect water droplets"; they position
  themselves against the wind; "a fully black beetle, with a fused elytra and no wings"; some gain little
  or no water, while "others have been recorded taking in 34% of their total body weight" (citing Hamilton
  and Seely, *Nature*, 1976, the first account of fog basking). `dune::PERCENT_A_DROP` is set so a morning
  stood well drinks about a third of its weight, and the belly is drawn full at 36%.
- **The toy's own rules (drawn, to make the stance a game; not measured):**
  - drops on the wind meet whatever part of it faces them, and stay only where its back faces more to the
    sky than to the wind; so a beetle stood level, its front to the wind, keeps few;
  - a bead holds on the back until the slope beats its grip, sooner the bigger it is (a big drop runs
    first: so far as the fetched sources say, only that water "drains towards its mouthparts"); beads that
    stay dry as the sun climbs;
  - its hold on the crest: 36° in still air, less in a gust; held past it, it slips and tumbles down the
    slip face, losing its beads, and climbs back;
  - the wind drags each bead toward the tail, as if the back were tipped about 9° the other way (more in a
    gust): a back held level or nearly so has its beads blown off its tail into the sand;
  - the night pressed into a round of about 45 s; the wind and its gusts invented.
  The switches: "Drops run downhill" off, beads never move and it drinks nothing; "The wind gusts" off, a
  steady wind; "Too steep, it tumbles" off, it never falls.

## The look: The Lion and the Song

- *Lev a písnička* (*The Lion and the Song*), Břetislav Pojar, 1959. KVIFF's archive
  (https://www.kviff.com/en/programme/film/11/3061-the-lion-and-the-song): a puppet film, 16 min, colour,
  35 mm, made at Kreslený a loutkový film Praha; "expressive puppets" by Zdeněk Seydl; set "in the scorching
  haze of a desert oasis"; photography by Vladimír Malík, music by Wiliam Bukový; it "won the Grand Prix in
  Annecy in 1960". Cartoon Brew's obituary of Pojar
  (https://www.cartoonbrew.com/animators/czech-animation-legend-bretislav-pojar-dies-at-89-71767.html):
  "Pojar became Trnka's key animator on numerous puppet shorts in the late-1940s and early-1950s"; "The short
  won the top prize at the very first Annecy animation festival held in 1960".
- How the Trnka studio's puppets were made and shot, from the search summaries of several pages (not
  fetched whole, so held loosely): figures of wood and cloth with fixed painted faces, character carried by
  gesture, framing and light; moved slightly between exposures, about twenty-four photographs for a second.
- **As built:** a set photographed one picture at a time, 12 a second, each held for two of the film's 24
  frames ("on twos", stop motion's common economy; no fetched source says how this film was shot)
  (`PHOTOGRAPHS_HZ`), so the puppet moves in small visible steps: nothing moves
  between photographs, and each photograph the hand that moved the puppet is a little off (a fraction of a
  degree, a fraction of a pixel), the gate weaves, the lamps differ a little and the stock's grain is new.
  The beetle is a carved wooden puppet: ellipsoids for its wing cases (grooved), belly, shield and head,
  cut in small flat chisel planes, painted black with a brush along its length over the wood, varnished,
  the wood's brown showing at the planes' worn edges; its belly swells as it drinks, its plates parting on
  pale, wet joints; lit by a key lamp that is the sun, low from the right, and a cool fill; its legs are lacquered
  rods on wooden ball joints, its feet set on the sand by two-rod reach. The sky is a painted cloth with the
  sun a lamp behind it; the far dunes are painted card flats; the near dune is real sand piled on the table
  (its grains a fine dither, the wind's ripples drawn in it, the slip face at the angle of repose); the fog
  is gauze hung in front and slid a little each photograph, with soft tufts like cotton wool (invented)
  carried on the wind in banks, parting round the beetle; the beads on its back are glass. Each player's beetle has its knee joints painted
  in an enamel, as field workers mark beetles with a dot of paint (moved off its back so the belly alone tells how
  much it drank). A full belly is drawn as clear water under a stretched skin, its surface held level inside as the body tips, with the lamp's window on it (invented). **Invented:** all of the set's details: no fetched source shows how
  *The Lion and the Song*'s desert, haze or lighting were made, and the film is not quoted or copied.
- The Namib's own animation: no Namibian animated film with a documented technique was found (the searches
  turned up the Cinema of Namibia's pages and a 2025 animation department); so the style was chosen from a
  puppet film set in a desert.

## The sound

- **Drawn.** The film's music is Wiliam Bukový's (KVIFF); what instruments it uses was not found, and no
  recording is used. The toy plays a small button accordion. Wikipedia, "Accordion"
  (https://en.wikipedia.org/wiki/Accordion): a "bellows-driven free reed aerophone", the bellows letting
  "air to flow across strips of brass or steel, called *reeds*"; "The production of sound in an accordion
  is in direct proportion to the motion of the bellows by the player"; the Stradella bass "uses single
  buttons for bass notes and additional rows of single buttons for preset major, minor, dominant seventh,
  and diminished chords".
- **As built** (`src/sound.rs`): each note two free reeds (band-limited saws) a few cents apart, beating;
  the bass buttons D and A and a D major chord, the bellows pressed as the beetle's back meets the fog
  wind; the chord tightens and the bellows tremble as it nears losing its hold; each gulp of fog water the
  next note of a little tune in D major's pentatonic on the treble reeds (the tune drawn); a tumble a run
  down the keys and a wooden knock; the joints creak as it is tipped; a drop on the lacquer ticks; the fog
  wind is filtered noise. Heard through a 35 mm optical track's band (about 90 Hz to 6.5 kHz) and its hiss.
