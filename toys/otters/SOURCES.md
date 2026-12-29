# Otters: sources

Elkhorn Slough at Moss Landing, Monterey County, California (36.81 N, 121.78 W), where the slough meets
Monterey Bay. Every page below was fetched on December 28, 2026; quotations are verbatim. What is drawn or
invented rather than measured is said under each heading. Nothing is bundled: no data files, no recordings,
no frames of any film. The pictures and the sound are made from code.

## The real thing

**Pounding on a stone on the chest.** Wikipedia, *Tool use by sea otters*
(https://en.wikipedia.org/wiki/Tool_use_by_sea_otters): mussels are "pounded against rock or stones at a rate
of two pounds per second"; it "takes approximately 35 blows to crack open a mussel"; otters surface, lie on
their backs and set a stone on the chest as an anvil; the average dive lasts 55 seconds. Hall and Schaller's
study at Point Lobos (1964) "observed 30 separate instances of tool use behaviors"; one otter "ate 44 mussels
in one feeding episode and only used six stones". "Females are more likely to use tools to crush their prey in
situations where the prey does not necessarily require a stone."

Haslam et al., "Wild sea otter mussel pounding leaves archaeological traces", *Scientific Reports* 2019
(https://pmc.ncbi.nlm.nih.gov/articles/PMC6418163/), at Bennett Slough beside Moss Landing ("approximately
100 m west of the junction of State Highway 1 and Jetty Road at Moss Landing, California"; Elkhorn Slough is
"to the southeast"): the chest anvil is "Pounding food using a stone as a hammer or anvil on the chest while
floating at the surface"; otters there ate "about 25 to 75 mussels per hour".

Law, Tinker, Fujii, Nicholson, Staedler, Tomoleoni, Young and Mehta, "Tool use increases mechanical foraging
success and tooth health in southern sea otters", *Science*, May 16 2024 (doi 10.1126/science.adj6608; USGS
record https://www.usgs.gov/publications/tool-use-increases-mechanical-foraging-success-and-tooth-health-southern-sea-otters):
196 radio-tagged otters; "tool-using individuals, particularly females, gained access to larger and/or
harder-shelled prey", with less tooth damage.

**Stealing.** The Alaska Science Forum, "Weasels afloat"
(https://www.gi.alaska.edu/alaska-science-forum/weasels-afloat), on Riedman and Estes' years watching tagged
otters in Monterey Bay: "Crime is a way of life among the otters. They steal food from one another
incessantly." "Pups snatch meals from their mothers, and males mug any female in their territory for a
snack." "Riedman and Estes estimated that male otters obtained about a third of their caloric intake by
theft."

**The slough's otters.** Elkhorn Slough holds a few dozen resting and feeding otters near the harbour (60 to 90
in one visitors' account found by search; not quoted here as a fact). Hughes et al., *Nature* 2024 (the
"Significant Otters" cover) found that the otters returning to the slough since 1984 eat the burrowing shore
crabs that undermine the marsh banks, slowing their erosion. Their prey there is mostly clams and mussels by
day, then innkeeper worms and crabs (a NOAA repository report, 2006–2009 foraging, found by search).

**What the toy takes and what it invents.** Taken: the stone on the chest as an anvil; pounding at two blows a
second; tools opening harder shells; otters stealing from each other; the roll in the water after eating (otters
roll to clean their fur, common knowledge, not quoted); the tidal slough. Invented for a game: a shell opens
in 3 to 6 full blows, not 35; a dive takes half a second, not 55, and the two never dive at once (a washing otter rolls on until the other is up); a blow's worth against the paws' height
(nothing below a fifth of the way up, all of it at the top, so two a second beats hammering; `game.rs` tests
this); the three shells (bay mussel, gaper clam, Washington clam) and their hardnesses; the reach's speed
(0.42 s across); without the stone a blow does a third as much; the bites; a round lasting one tide of
20 seconds (a real tide runs about six hours); level shells at the turn decided at slack water by the next
shell eaten (after 8 s of it, by the shell furthest along). Invented for the duel's fairness: both otters start
each round with the same kind of shell; a half a finger has played stays that player's for the whole match;
an otter playing itself in a match is the toy's easy side (a blow a second or so, slow bites, seldom a reach),
and in a match's first round it reaches once, plainly, to show the steal (`bots.rs` plays whole matches to hold
these to account). The white glove that shows each half where to tap and which way to swipe is a ComiColor
character's own hand: a four-fingered white glove with a rolled cuff, as the period's cartoon characters wore.

**The tide.** The channel's current runs strongest at the start of a round and slackens to the turn, and the
next round runs the other way, as an ebb follows a flood. A buoy in a current leans downstream and stands up at
slack water; the toy's two channel buoys (red and green, as the channel's markers are) do so, and are the
round's clock.

## The look

**Ub Iwerks' ComiColor Cartoons.** Wikipedia, *ComiColor Cartoons* (https://en.wikipedia.org/wiki/ComiColor_Cartoons):
the cartoons were shot in Cinecolor, which used "two red-orange and green-blue strips of film for color";
"Iwerks' Beverly Hills studio expanded to accommodate the increased production"; 25 shorts, 1933 to 1936, from
*Jack and the Beanstalk* (November 25, 1933) to *Happy Days* (September 25, 1936); "Some shorts used a
multiplane camera Iwerks built from the remains of a Chevrolet automobile"; music by Carl W. Stalling and Art
Turkisher, recorded on Pat Powers' Cinephone system. The films are on the Internet Archive (for example
https://archive.org/details/comi-color-cartoons-1934x-02-the-brave-tin-soldier), where the builder looked at
*Summertime* (1935) frames for the palette and the drawing: salmon and cream skies, steel-blue shadows, dark
brown-black ink, flat-painted characters with black outlines and pie-cut eyes over soft painted backgrounds.

**Cinecolor.** Wikipedia, *Cinecolor* (https://en.wikipedia.org/wiki/Cinecolor), in summary: the camera ran two
films in bipack, an orthochromatic negative dyed red-orange in front (it recorded only blue and green, and its
dye passed only orange and red to the film behind) and a panchromatic one behind; the prints were made on
duplitized film, developed as black-and-white positives, the side with the red-orange record toned blue-green
and the side with the blue-green record toned red-orange. It could show "vibrant reds, oranges, blues, browns
and flesh tones"; bright greens came out dark green and purples a muted dark magenta. Iwerks' ComiColor
cartoons were among the cartoons filmed in it, 1933 to 1935.

**How the toy is made, the long way.** The picture is painted and photographed in three steps, as a cartoon
was:

1. *The background painting* (`slough.wgsl`), made once a screen size and never moved: the slough from above in
   washes, the deep channel darker, the shallows paler, long brush strokes with the current, the wet mud of
   each bank and the pickleweed marsh in round dabs of red and green, a firm painted line at the water's edge.
2. *The cels* (`cel.rs`, `otter.rs`, `scene.rs`): every figure inked in an even black line with round ends and
   painted flat behind it, the paint's edge always under the ink; a drawing is a new set of cels, twelve a
   second (on twos), and a fresh one at once when a blow, a bite or a theft lands. Nothing is moved on a rig:
   each pose is drawn again (the roll is the otter redrawn narrower and turned over, not a sprite squashed).
   The otters are drawn in the studio's manner: round heads, pie-cut eyes, arms of rubber hose.
3. *The camera and the print* (`print.wgsl`): each exposure is split into the two records the bipack made (the
   front film's blue-green, the back film's red-orange), each record printed as a positive with a print's
   curve and toned in its dye, and the two dyes laid over the lamp's white. Every colour on the screen is
   one of those two dyes' mixtures; the scene's colours were chosen as a background painter for the process
   chose them, for what they print as (the water painted bluer than water so it prints steel blue). The two
   records are offset by a fraction of a pixel, as a bipack's two films and a duplitized print's two sides
   never quite registered, so edges carry a faint fringe of one dye. Grain new at each of the 24 exposures a
   second, a lamp a little uneven to the corners, a weave in the gate, dust.

The cartoon's conventions, drawn as new cels each time (invented in their details): an otter under water is
the same drawing painted paler toward the water's blue and outlined in deep blue, not in ink; a round's
winner holds its opened shell up to the camera and bounces on the band's beat, squashed as it lands and
stretched as it springs; the match's winner bounces higher inside a slowly turning burst of painted rays
(the rays only turn, they never flash); the loser shuts its eyes and frowns. Each player's colour is one of
the print's two dyes, red-orange for the near player and blue-green for the far, washed on their otter's
stone and painted on their score's shells.

Invented: the dyes' absorption numbers and the print's curve (tuned by eye to the *Summertime* frames); the
otters' and the slough's designs (no ComiColor cartoon has a sea otter); the plan view from above (the
cartoons were side views). Not used: the Chevrolet multiplane (one plane here: the water is flat seen from
above) and rotoscoping.

## The sound

**Carl Stalling at Iwerks' studio.** Wikipedia, *Carl Stalling* (https://en.wikipedia.org/wiki/Carl_Stalling):
"Stalling left Disney after two years, at the same time as animator Ub Iwerks." "Stalling rejoined Iwerks at
Animated Pictures Corp. in California, while freelancing for Disney and others." "Stalling served as the
music director of Iwerks' studio until the studio shut down in 1936." "The close synchronization of music and
on-screen movement pioneered by the Disney short films became known as Mickey Mousing." The ComiColor page
gives the Cinephone system as the recording.

**What the toy plays** (`sound.rs`), from sines, harmonic tables and noise (`toy_kit::voice`), nothing recorded:
a small cartoon band that plays the picture (the attested manner: music synchronised to the movement). A
two-beat oom-pah of tuba and a soft chord at 120 beats a minute (two beats a second, the otters' recorded
pounding rate, so the band keeps the knocking's best pace) through a turn of F major (F, D7, G minor, C7).
Each blow is a note, the near otter's on the xylophone, the far one's on a lower marimba, climbing the bar's
chord, an octave up for a blow from the top, over the stone's own clack (a ringing band of noise, higher for
the first otter). A shell opening: a cymbal and a crunch. A bite: a muted trumpet's "wah". A reach: a slide
whistle up; a theft, the bulb horn; an empty paw, the whistle falling. A dive: a run of bubbles. The count-in:
three bell notes and a crash with a brass chord; a round's winner a rising three notes in their own voice, a
level round the trombone's "wah-wah"; the match's end the old "shave and a haircut" tag of the period's
cartoons. All of it through an optical track (`toy_kit::voice::optical::Track`): one channel band-limited to
5.5 kHz with its hiss, crackle now and then, and a little of the two seats' stereo kept so each player hears
their own otter on their side. Invented: every tune, voicing and level; that Stalling scored with exactly
these instruments is not claimed.

## The place

Elkhorn Slough Foundation, visiting (https://www.elkhornslough.org/visit/). By search (not quoted): kayaks
launch only at Kirby Park, near the reserve's visitor centre, and at the Moss Landing harbour; otters are
common near the harbour.
