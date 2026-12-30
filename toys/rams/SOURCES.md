# Rams: sources

Bighorn rams (*Ovis canadensis*) on a ledge of Ram Mountain, Alberta (about 52.36 N, 115.73 W). Every page
below was fetched on December 28, 2026; quotations are verbatim. What is drawn or invented rather than
measured is said under each heading.

## The real thing

**The clash.** National Geographic, "Bighorn sheep"
(https://www.nationalgeographic.com/animals/mammals/b/bighorn-sheep/): "Fighting for dominance or mating
rights, males face each other, rear up on their hind legs", and hurl themselves at each other "in charges of
some 20 miles an hour"; "The resounding clash of horns can be heard echoing through the mountains"; "A
bighorn ram's horns can weigh 30 pounds—more than all the bones in his body combined." Its data box gives
117 to 279 pounds; "When fall mating arrives, rams gather in larger groups and ram fighting escalates."

Idaho Fish and Game, *Wildlife Express*, February 2009
(https://idfg.idaho.gov/sites/default/files/old-web/docs/wildlifeExpress/2009feb.pdf): "During the mating
season, the rams charge at each other at speeds over 20 miles per hour. The sound caused by the horns
crashing may be heard more than a mile away. Bighorn rams may battle like this for over a day until one ram
finally gives up."

Denver Zoo, "Rocky Mountain Bighorn Sheep" (https://denverzoo.org/animals/rocky-mountain-bighorn-sheep/),
in the page's own words summarised: the hard outer rim of the hoof digs into ground, snow or ice; the soft,
spongy inside gives traction; the split hooves pinch and hold rocks and the higher claws brake on loose rock;
rams "rear up and charge" in the fall rut, and the sound carries a mile.

`ledge.rs` turns these into the game's rules. A held ram walks backward up its end (1.25 m/s) and rears; let
go, it accelerates at 8.5 m/s² toward the other up to 9 m/s (the sources' 20 mph), so speed grows with the
run-up as v² = 2ad. When the horns meet, the two lock and move as one body: an inelastic collision, so the pair
carries m₀v₀ − m₁v₁ over both masses (both 110 kg, in the sources' range) toward the one that came in slower,
and the hooves' friction on rock (μ = 0.6, μ = 0.07 with the grip switched off, as on ice) brings them to a
stop. **Invented, for the game:** the rates, μ, the 4.2 m from the ledge's middle to each brink, the rule that
hind feet over the brink lose the round (real rams don't go over cliffs in a fight; here the loser scrabbles
down the scree and climbs back), the equal masses (real rams differ, and the heavier-horned usually win:
the duel is made fair), the ram's own mind that plays a side no one holds, and the head-turning after a
clash (an observer's account of rams showing off their horns, not a study). Real contests last hours and are
mostly displays; here a round is seconds.

**What makes it a game (round 3), from those and invented.** The sources' rams "rear up on their hind legs"
before they charge, and a ram "finally gives up": so a ram must be held up on its hind legs (0.3 s) before
letting go runs it (a tap only stamps), can't stay up past 1.6 s (it drops, blown, until the finger lifts),
and one that hasn't charged for 8 s while the other has turns away and loses the round. The Denver Zoo's
hooves that dig in and hold give the brace: a ram standing settled on four hooves grips the rock 2 times as
well against a shove, one caught up on its hind legs backing 0.4 times, so a charge into a rearing ram
knocks it a long way and one into a braced ram gains a little. Real rams battle on "until one ram finally gives up", so one shove is seldom the end: a ram shoved from up its end catches on its lip, hind hooves scrabbling, and goes over only if it is shoved again from there; on its lip it can't rear, and held it scrambles back up first, so a round takes two or three meetings. **Invented:** those numbers, the breath (a
charge spends a quarter of it, standing gets it back, a blown ram runs at half the push and its breath
steams), the footing's dice (±0.3 m/s on each shove), the lip, and the long round's end: past 16 s the ledge's ends
crumble a bite at a time until one ram goes with them. A ram's own mind stands braced, goes at a ram it sees
rearing, reeling or unsettled, and meets a charge when it is up; against a person it is slower to see and
sometimes misses. `tests/bots.rs` holds the game to it.

**The ewes below.** Ram Mountain's study follows its ewes as closely as its rams (Phys.org, above, is about
the ewes' horns); here a band of ewes and lambs grazes the meadow far below in the mountain's shadow, each a
back with a head, four thin legs and their lines in its shadow, and looks up at each clash. Invented: where they graze and that they look up.

**The rams of Ram Mountain.** D. W. Coltman, M. Festa-Bianchet, J. T. Jorgenson and C. Strobeck,
"Age-dependent sexual selection in bighorn rams", *Proceedings of the Royal Society B* 269 (2002) 165–172
(https://pmc.ncbi.nlm.nih.gov/articles/PMC1690873): of "Ram Mountain, Alberta, Canada", "Mating success
increases as a nonlinear function of age", and horn length's correlation with mating success grew more
positive in older rams. Phys.org, September 2022 (https://phys.org/news/2022-09-female-bighorn-sheep-smaller-horns.html):
the population lives in "a remote area about 30 kilometers east of the Rocky Mountains near Nordegg,
Alberta"; "Researchers examined 45 years' worth of data". Red Deer Advocate, "Sheep wranglers find aggression
can be genetic" (https://www.reddeeradvocate.com/uncategorized/sheep-wranglers-find-aggression-can-be-genetic/):
"a corral trap that's baited with salt"; "The Ram River research site was first opened by Alberta Fish and
Wildlife staff almost 40 years ago".

**The place, as drawn.** Invented from those: a bench of grey limestone high on the mountain, the valley of
the Ram River far below with spruce, bare aspen, dry meadows and the first snow (the rut runs into late autumn,
when aspens are bare). No source here describes a particular ledge. The sun is drawn from the west and higher
than November's at 52° N (about 19° at noon), so a ram's shadow keeps its body's shape beside it on the
bench. The valley in the mountain's shadow is the same meadow darker and cooler, with talus, grey outcrops
and spruce woods seen from above as small dark stars.

## The look

**Amanda Forbis and Wendy Tilby, *Wild Life*** (National Film Board of Canada, 2011; they are based in
Calgary). The NFB's page (https://www.nfb.ca/film/wild_life/): "This animated short is about the beauty of the
prairie, the pang of being homesick", a young Englishman sent to ranch in Alberta in 1909. How it was made:

- Skwigly, "Annecy 2022: A Conversation with Amanda Forbis & Wendy Tilby"
  (https://www.skwigly.co.uk/amanda-forbis-wendy-tilby/): "We animated digitally for Wild Life but ended up
  hand-painting it all in gouache on paper", the frames printed with registration marks, painted over and
  scanned back in; "even now you can't replicate the real paint."
- Cinema Without Borders (https://cinemawithoutborders.com/2935-amanda-forbis-wendy-tilby-wild-life/): they
  "animated by using Flash software on the computer", "printed out each frame onto paper and then painted on
  top of that", paint "like an opaque water color", and "we scanned every image back into the computer."
- Short of the Week (https://www.shortoftheweek.com/2015/12/31/wild-life/): "printing out images onto paper,
  hand-painting over-the-top of them and then scanning them back in"; Tilby: "We like the randomness that comes
  with it and the textures."
- Wikipedia, "Wild Life (2011 film)" (https://en.wikipedia.org/wiki/Wild_Life_(2011_film)): they "drew and
  painted every animation frame".

How it is done here, the long way. What the film's paint looks like was studied from two of its stills
the NFB and Short of the Week publish (the key art, https://assets.nfbcdn.ca/medias/norman/thumbs_xlarge/2024/wildlife_en_keyart_16x9.jpg,
a town seen from above on the prairie; and the hero under a blue sky,
https://www.shortoftheweek.com/wp-content/uploads/2015/12/Wild-life-wendy-tilby-amanda-forbis.jpg): large
areas are flat, opaque washes, a shape at a time with a clean edge, the only texture the brush's fine marks
along the pull; modelling is a gentle change of colour across a shape; the printed drawing shows only as
thin dark lines where the paint stops short of it; the palette is khaki, olive and cream haze under a pale sky.

So the figures are posed on the computer each frame (`ram.rs`: a few solid parts, tilted back for the rear,
the head dropped for the blow, rolled over in a tumble), as the film's were animated in Flash. Each frame is
then printed (the thin dark line under every part, `ram.rs`) and painted over: every mark is a stroke of
gouache (`brush.wgsl`), opaque and matte; a large area is laid as a wash (`Hand::shape` in `brush.rs`): the
edge cut in along the outline with a smaller brush, the inside filled in wide strokes along one direction,
each a hair off the last in colour, keeping only the bristles' fine streaks; a part of a ram is a stroke of
its shade the part's width and narrower strokes of its lit colour toward the sun, its torso one shape seen from above (haunches, waist, shoulders, the neck into the horns), its edge broken by short strokes of the brush's tip laid with the hair, as the film's painters let a coat's edge go ragged where a printed line would have been clean; its shadow is that same top-down outline laid flat beside it. Dust
alone is scumbled with a dry, broken brush. No two sheets are painted alike, so the rams and clouds boil,
twelve paintings a second, each shown for two frames. The ground is two paintings made once and held
(`ground.rs`), as a film's background is composited under its animation: the valley far below, and the bench
with the mountain's flanks and broken ends on clear paper, laid over the valley and the clouds that pass
between (`layer.rs`, `clouds.rs`). Each painted sheet goes onto the scanner a little off the last, and the
scanner (`scan.wgsl`) reads the paper's tooth in the paint and the cream paper where the paint missed.
**Invented:** the film's sheets were painted whole; here only the animation is repainted each frame and the
backgrounds are held, which is how the compositing would have worked but not something the sources say. The
two rams' colours (a cinnamon ram with amber horns for the near player, an ash-grey ram with pale horns for
the far), its score marks and its thumb's ring in the same, are ours, inside the real range of bighorn coats.
Reduce Motion paints six sheets a second, each the same painting.

## The sound

The film's sound is credited to Judith Gruber-Stitzer (original music) and Patrick Butler (sound supervision
and editing) on the NFB's page; no source fetched here says how its effects were made. The toy's sound is a
Foley stage's, the way effects for an animated film are made by hand to the picture. Wikipedia, "Foley
(filmmaking)" (https://en.wikipedia.org/wiki/Foley_(filmmaking)): "Coconut shells cut in half and stuffed with
padding make horse hoof noises"; "These floors, known as Foley Pits, vary from marble squares to gravel and
rock pits"; "It is named after sound-effects artist Jack Foley", who "started working with Universal Studios
in 1914".

Built in `sound.rs` on `toy_kit::voice`, all from the simulation and played at once to every touch:
- **hooves**: a padded coconut half on a gravel pit (a hollow knock of two modes about 430 and 1020 Hz and a
  crunch of tiny clicks through a band-pass), a hoof down every half stride, harder and quicker in a charge;
- **the clash**: two blocks of hardwood struck (five modes from 190 to 3650 Hz, each a little off each time, a
  burst of noise and a thud of body dropping in pitch), as hard as the closing speed;
- **the valley**: what is loud comes back off the near wall about a second later and the far slope about three
  and four seconds later, each return smeared over a few metres of rock and duller, as a crack carries across a
  mile (the sources' "heard more than a mile away"; the walls' distances are invented); the echo switch
  stops new returns;
- **scree** at a brink and the **cascade** of stones when a ram goes over: pebbles let down a board, clicks at
  a rate set by how hard the shove;
- **a snort** as a ram rears: a breath through cupped hands, noise through a narrow band-pass, fluttering;
- **the count-in**: both rams stamp on each beat, the last harder with a snort;
- under it, the wind over the ledge (pink noise in a slowly gusting band) and the river far below;
- the mix goes through a peak limiter that hears 2 ms ahead, as a mastering limiter does: the gain eases
  down to meet a crack before it arrives (an instant drop squares its front, which overshoots between the
  samples), holds the samples under -2.6 dBFS and the true peak under -1, and comes back over a tenth of a
  second, so the whole sits near -16.5 LUFS; a stamp is a hoof's knock, a winded ram's breath has no sound.
Invented: every number above; Foley artists' own recipes for a clash of horns aren't in the sources.
