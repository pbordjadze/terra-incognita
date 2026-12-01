# Calving: sources

What is real and what is drawn. Every source below was fetched and read on November 29–30, 2026, and
the quoted words are from those pages. Calving loads no files of its own; the fjord, the glacier and
the plate are made in code.

## Real

- **The place.** "Ilulissat Icefjord (also known as Kangia) is a 50 km long east–west-oriented fjord
  at the eastern edge of Disko Bay, West Greenland"; at its head is "the fastest-flowing glacier of
  Greenland, Sermeq Kujalleq (also known as Jakobshavn Isbræ)". "The sill at the mouth of Ilulissat
  Icefjord is relatively high – approx. 250 m – compared to the fjord depth, which is 700–800 m".
  "Iceberg drafts can reach down to 400–500 m (Enderlin et al., 2016), causing these large icebergs to
  spend substantial amounts of time on the sill" (Kajanto, Straneo & Nisancioglu 2023, *The
  Cryosphere* 17, 371–390, https://doi.org/10.5194/tc-17-371-2023, fetched from
  https://par.nsf.gov/servlets/purl/10485679). The toy's bed (`fjord.rs`, `bed`) is that section:
  a basin behind a sill whose crest is about 250 m down (the toy's basin is 700 m, a little shallower
  than the real one). The sill's switch drops it to the basin's depth. The glacier stands on a shoal
  about 330 m down, so its slabs are shorter than the basin is wide; that shoal is the toy's own, to
  fit the squeezed fjord, and so its slabs are shorter than the real front is tall.
- **The glacier's pace.** Wikipedia's Jakobshavn Glacier page
  (https://en.wikipedia.org/wiki/Jakobshavn_Glacier) gives about 20 m a day, then annual averages
  above 45 m a day, and says it has slowed since. "Tens of metres a day" in the rules is that range.
- **How a slab goes.** Peters et al., *Dynamic jamming of iceberg-choked fjords*
  (https://arxiv.org/pdf/1412.1467), at Jakobshavn: "We observed seven full-glacier-thickness calving
  events. During these events, one to several icebergs with spatial dimensions of hundreds of meters
  detach from the glacier and subsequently capsize. The detachment and capsize of each iceberg lasts
  about 5 min; rapid motion of ice mélange generally continues for 30–60 min", and calving makes
  "icebergs in the fjord to quickly accelerate to speeds of about 1 m/s". The toy's slabs are full
  height, hundreds of metres, and shove the bergs and brash in front of them. The paper's title is
  the other rule the toy keeps: when the basin is choked wall to wall with bergs, the jammed mélange
  holds the front and no slab comes off until it clears.
- **Why it rolls.** Burton et al. 2012, *Laboratory investigations of iceberg capsize dynamics,
  energy dissipation and tsunamigenesis*, *J. Geophys. Res.* 117, F01007
  (https://website.whoi.edu/gfd/wp-content/uploads/sites/14/2018/10/Burton2012_146467.pdf): "For
  icebergs in seawater, ɛc ≈ 0.75" (the critical width over height, after MacAyeal et al. 2003);
  "The maximum kinetic energy of the iceberg is 15% of the energy it released during capsize, and
  thus 85% of the energy must be immediately released into the water"; "maximum amplitude of
  glaciogenic tsunamis is ≈0.01H"; "The tsunami begins with a small crest that is followed by a large
  trough". In the toy nothing is told to roll: each body floats by buoyancy at the centroid of its part
  under the line of the sea (`body.rs`, densities 917 and 1025 kg/m³), so a slab narrower than about
  0.75 of its height turns over by itself and a wider one does not (`body.rs`'s test). The turning
  body pushes the water, which is where most of its energy goes, as churn drawn in the plate.
- **Verne's own iceberg.** In *The English at the North Pole* (Captain Hatteras, 1866; the English
  text fetched from https://archive.org/download/englishatnorthpo00vernuoft/englishatnorthpo00vernuoft_djvu.txt),
  the *Forward* passes Disko, and Dr Clawbonny explains an overturned iceberg: "their base, shaken by
  the collision with other icebergs, begins to melt and weaken; it then happens that their centre of
  gravity is displaced, and, naturally, they overturn." The toy's first rule ("The sea eats away the
  foot") is the melting he names.

## Drawn

- The fjord is squeezed: about 640 m of it is on the screen, the sill brought within 500 m of the
  front so both show (the real sill is some 50 km out). The camera sits close on the front and the
  waterline; the basin's floor and the rock under it are mostly cut away. The bed's line is a sketch of the section above, not a
  survey; its rubble is invented.
- Time runs fast and gravity is 70 times Earth's, so a capsize that takes minutes takes seconds and
  the glacier's metres a day are metres a second. The wave is drawn 3 times its height, and the
  water's answer to a body is scaled for the screen.
- The crevasses, their spacing (130–400 m, with one gap in six wider and so a stable slab), the
  seracs, the notch at the waterline and the hollow at the foot are the toy's own rules for when and
  where it breaks. A finger hastens them.
- The light, the clouds, the far bergs, and the two towering bergs and the glacier's face going away
  across the fjord, painted on the plate's glass in the manner of Riou's plates, not drawn from any
  photograph. The opening's slab already going over and the berg stranded on the sill are staged.

## The look: Karel Zeman's *Vynález zkázy* (1958)

- **The film.** *Invention for Destruction* (Filmové studio Gottwaldov, 1958), after Verne's *Facing
  the Flag*, made to look like the engravings of Verne's first editions by Riou and Benett. From
  https://en.wikipedia.org/wiki/Invention_for_Destruction: "Zeman's crew made and used hard rubber
  paint rollers to add engraving-like hatching to scenery and costumes", and the look was achieved "by
  printing the film with lined filters and matted-in sky backgrounds"; Zeman said the film "must
  maintain at least the impression of engravings". It was shot in black and white
  (https://blog.animationstudies.org/?p=4032, which also shows that "Mystimation" was the US
  distributor's word, not Zeman's). scifist.net (https://scifist.net/2024/09/07/invention-for-destruction/)
  says the same strip of film went through the camera "three or four times" for its layered shots, and
  that the hatching hid the wobble at the edges of the composites.
- **The engravings.** Wood engravers for Hetzel's Verne volumes (Hildibrand among them,
  https://en.wikipedia.org/wiki/Henri_Th%C3%A9ophile_Hildibrand) made tone with "white lines of
  varying thickness and closeness" (https://en.wikipedia.org/wiki/Wood_engraving).
- **Here.** Every tone in the toy is line coverage, as in the film. The plate (`plate.wgsl`) is the
  painted glass and the lined-filter footage: ruled sky heavier toward the top, hatched shore, rock in
  crossed hatching along dipping beds, and the water as horizontal lines whose weight is its depth and
  churn. The cut-outs (`ink.rs`, `draw.rs`) are paper filled and rolled with hatching in the body's
  own frame, so a berg's lines turn with it, outlined heavier on the side away from the sun. Each pass
  weaves a little on its own, as layers exposed separately do, and the cut-outs move on twos
  (`lib.rs`); the projector adds its own weave, flicker, a new grain each film frame and the lens's
  falloff (`print.rs`). Moving cut-outs on twos is our guess at the film's animation, not a fact we
  found written down.

## The sound: Zdeněk Liška's studio (in his manner, not his score)

- Wikipedia (https://en.wikipedia.org/wiki/Invention_for_Destruction) credits Liška's "innovative use
  of electronic music techniques"; scifist.net calls the score "eerily mechanical, string-heavy";
  https://cinescores.dudaone.com/zdenek-liska-revolution-behind-the-silver-screen describes sounds made
  with early oscillators and "the industrial rhythms of motorised valves"; the Prague 2 encyclopedia
  (https://encyklopedie.praha2.cz/osobnost/3389-zdenek-liska) lists spinet, orchestra, electrophonic
  organ and electroacoustic effects in the film's music.
- **Here** (`sound.rs`), all made from the simulation: a plucked spinet (Karplus–Strong, in D dorian,
  our choice) for touches and seracs, ring-modulated oscillator glides for cracks and the break, a
  thunder of filtered noise and a slowed sheet-metal comb that follows how fast the ice is turning,
  splashes and knocks where bodies hit, valve chuffs while a berg grinds on the sill, and an organ
  fifth that swells with the waves, all through a tape stage (saturation, wow and flutter, hiss). None
  of it is Liška's music.

## The museum card

- **The look:** the Karel Zeman Museum's page for the film, https://muzeumkarlazemana.cz/vynalez-zkazy/
  ("Černobílé vyprávění vychází z rytin Édouarda Rioua a Léona Benetta – prvních ilustrátorů
  Verneových románů"; it lists where the restored film can be watched).
- **The real:** the official site of the Ilulissat Icefjord World Heritage area, its page on the glacier,
  https://kangia.gl/en/fakta-om-isfjorden/sermeq-kujalleq-verdens-hurtigste-gletsjer ("Sermeq Kujalleq –
  the World's Fastest Glacier").
