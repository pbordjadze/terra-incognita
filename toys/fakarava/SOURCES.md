# Fakarava: sources

Everything is drawn from code; nothing is bundled. Fetched December 3, 2026.

## The place

Passe Tumakohua, the south pass of Fakarava atoll, Tuamotu, French Polynesia: 16.5183° S, 145.4616° W
(OpenStreetMap's node for "Passe Tumakohua", beside the islet of Tetamanu).

- ISRA factsheet, *Tumakohua Pass* (Important Shark and Ray Areas, sharkrayareas.org): "a 35 m deep pass,
  with the channel width ranging from 350 m at the mouth to 120 m at its narrowest point"; "incoming and
  outgoing currents shifting every six hours"; "spawning aggregations of several reef fish species occur in
  June and July, including Camouflage Grouper Epinephelus polyphekadion during full moons"; the grey reef
  sharks "used a larger space during nighttime being more active and shallower".

## The real thing

- Jublier, Bertucci, Kéver, Colleye, Ballesta, Nemeth, Lecchini, Rhodes & Parmentier (2020), *Passive
  monitoring of phenological acoustic patterns reveals the sound of the camouflage grouper, Epinephelus
  polyphekadion*, Aquatic Conservation 30, doi:10.1002/aqc.3242 (the authors' PDF at maralliance.org).
  Quoted: "a spawning aggregation abundance exceeding 17 000 individuals during the full moons of June and
  July"; the grouper's call is "a single pulse or a series of 'boom(s)' with a pulse duration of ~44 ms and
  a low dominant frequency of 103 ± 31 Hz"; a series has up to five pulses, "quite irregular period of
  321 ± 213 ms", and the figure notes "the increasing frequency of each successive boom"; "the
  camouflage grouper produces the 'booms' to initialize spawner ascent and to promote synchronous gamete
  release"; on the full moon night the booms "peaked at 05:00 h (with 75–90 booms per min)", a "major
  spawning event, together with massive gamete release, on 10 June at c. 05:30 h", then the rate fell to
  under ten a minute around sunrise; "This spawning period corresponded precisely to the falling tide, with
  the water outflow favouring egg dispersion into the ocean."
- Laurent Ballesta, *Shark Alley*, National Geographic, 2018: "Bands of a dozen or so groupers shoot upward
  all around us, like fireworks. Each band consists of many males pursuing a single female." "For the
  couple, it's over in a second; for all the groupers at Fakarava, in less than an hour." "It all happens
  at the full moon, and just before dawn." "The sharks hunt in packs, a bit like wolves, but less
  cooperatively." "A single shark is too clumsy to catch even a somnolent grouper." "The sharks plunge into
  the fray, mostly without success; the groupers are too fast." "There were some 17,000 groupers and 700
  gray reef sharks in the channel." And of the small fish high in the pass: the fusiliers "rush in to
  swallow clouds of grouper eggs and semen as soon as they appear."
- Mourier, Maynard, Parravicini, Ballesta, Clua, Domeier & Planes (2016), *Extreme inverted trophic pyramid
  of reef sharks supported by spawning groupers*, Current Biology (press release, ScienceDaily, July 28
  2016): the pass "hosts as many as 900 reef sharks"; its grouper spawning aggregations "take place every
  year in June and July".
- CNRS News (Ballesta's 2017 expedition): "nearly 700 of them crowd into a channel barely one kilometer
  long"; "the grey reef sharks of Fakarava hunt in packs".

### What the toy follows, and what is drawn

- Followed: the place and its depth; full moon, before dawn; bands of many males after one female; booms
  before the ascent, one to five, each a little higher; the cloud of eggs and milt let go at the top; the
  falling tide carrying it out of the pass (toward +x, the ocean); sharks hunting at night in packs, a lone
  shark never catching one, most rushes failing because the groupers dart away.
- Drawn: how high a band rises (8 to 13 m here; divers describe the rush, not a measured height), how
  often bands go up (one every couple of seconds in the part of the pass shown), how many fish are shown
  (120 groupers and 22 sharks of the thousands, the groupers in five knots), the odds a pack catches one, how the tide's speed (0.5 m/s
  here) compares with the real pass's, and the drag that pushes the water.
- Switches: *Full moon* off, no band goes up (a grouper booms now and then, as the hydrophones heard away
  from it) and the moon is a crescent; *Boom, then rise* off, groupers go up one at a time with nothing to
  set them off together, and their spawn is thin; *Hunt in packs* off, each shark rushes alone and never
  catches one; *Falling tide* off, slack water, the clouds hang where they were let go.

## The look: Man Ray, *Le Retour à la raison* (Paris, 1923)

- English Wikipedia, *Le Retour à la raison*, quoting Man Ray's *Self-Portrait*: "Acquiring a roll of a
  hundred feet of film, I went into my darkroom and cut up the material into short lengths," "On some strips
  I sprinkled salt and pepper, like a cook preparing a roast," "on other strips I threw pins and thumbtacks
  at random" "then I turned on the white light for a second or two, as I had done for my still Rayographs."
  "Then I carefully lifted the film off the table, shaking off the debris, and developed it in my tanks."
  "The next morning, when dry, I examined the work; the salt, pins and tacks were perfectly reproduced."
- French Wikipedia, *Le Retour à la raison*: shown the day after it was made, at the Soirée du Cœur à
  barbe (6 July 1923); edited in haste, "les colures lâchèrent" (the joins gave way); about three minutes.
- English Wikipedia, *The Gas Heart*: the Soirée du Cœur à barbe at the Théâtre Michel, July 6, 1923, with
  music by Auric, Milhaud and Stravinsky and films by Man Ray, Charles Sheeler and Hans Richter.

How it is made here (`table.rs`, `develop.wgsl`): every exposure (sixteen a second) the strip is laid
afresh and flashed. What lies on it keeps the light off, so it prints white on black. Salt is thrown
anew where each cloud of spawn hangs, so the clouds seethe as Man Ray's salt does; pepper is the water's
specks. A thing raised off the film lets the lamp's light creep in under its
edge and throws a larger shadow (the lamp is near it), so nearer fish are larger and softer; the light
falls off from the lamp's foot toward the strip's ends. Each flash is a little different, the grain new
each frame, and now and then a join runs through the frame.

Invented: that the fish are cut card (Man Ray's film also has things the camera shot, a turning paper
spiral and an egg crate, and his still rayographs used every kind of object, but not cut-out animals),
the punched marbling, the reef cut from card (coral heads, staghorn, table corals, sea fans), the fusiliers, the rippled glass for the surface, the moon as a round
thing laid at the strip's top, and laying the strip again each frame so the fish move.

## The sound: Russolo's intonarumori (Paris, 1921)

- English Wikipedia, *Intonarumori*: a wheel "rattled or bowed the strings", a drum acted as a resonator;
  "Pulling the handle raised the tone, and the horn attached to the box amplified the sound"; 27 varieties.
- thereminvox.com, *Intonarumori*: "The performer turned a crank or pressed an electric button"; inside each
  box "a wooden or metal wheel" makes "a catgut or metal string vibrate"; pitch set by "a lever on top of
  the box"; varieties named for their sound: "howling, thunder, crackling, crumpling, exploding, gurgling,
  buzzing, hissing"; in 1921 Russolo "presented three concerts in Paris (Théatre des Champs-Elysées)".

What plays what (`sound.rs`): the groupers' boom is the thunder box, its wheel's teeth snapping the string
for about 44 ms at the boom's own pitch (about 103 Hz, each boom of a series higher); a band going up is
the howler, the lever pulled as they rise; the spawn is the crackler, denser as the cloud is fresher; the
sharks are a hissing box cranked faster as they rush; the tide is the gurgler; a catch is the exploder.
All through a horn's narrow band and one reflection off the hall's back wall.

Invented: the pairing of each box with each sound of the pass, the boxes' tunings, the horn's band and
the hall. No recording of an intonarumore is used; the period's own recordings (1921) were not heard.
