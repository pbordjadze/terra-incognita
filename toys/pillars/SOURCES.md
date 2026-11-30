# Light Pillars: sources

Nothing is loaded: the strait, the boats, the ice, the film and the sound are all made by code. What the
code follows, and where it comes from. **Attested** means a fetched source says it; **reading** means it is
this toy's own interpretation, chosen where the sources are silent.

## The place and the phenomenon

- **Light pillars over Hakodate's squid boats (漁火光柱, isaribi kōchū).** On the night of 24 November 2016
  many pillars of light stood over the sea off Hakodate and the Tsugaru Strait, reflected by plate or column ice
  crystals formed in cold air (ITmedia Nlab, 25 Nov 2016,
  <https://nlab.itmedia.co.jp/cont/articles/3261727/>; attested). Hakodate is the best documented of the
  candidate places I could find: reports also exist for Otobe (Hakodate Shimbun, 2018) and Iwanai (2023), and
  an uncorroborated guide mentions the Shiretoko range in 2012; nothing fetched placed them at Monbetsu or
  Esashi. So `PLACE` is the sea off Tachimachi Cape, Hakodate (140.728 E, 41.742 N), looking south across the
  strait toward Shimokita (reading: the exact vantage).
- **How pillars form.** Plate crystals fall with their large faces near horizontal; light glints off the upper
  and lower faces; "the best pillars need wobbly crystals with tilts of several degrees from horizontal"
  (Atmospheric Optics, <https://www.atoptics.co.uk/fz645.htm>; attested). Larger tilts give taller pillars
  (Atmospheric Optics, HaloSim runs, <https://old.atoptics.co.uk/halo/pillalt1.htm>, via search; attested in the
  search summary). Plate tilts are normally distributed about horizontal (JOSA A 4(3), 1987, abstract via
  search; attested). The pillar is not a beam: it is the set of crystals whose tilt sends the light to you.
- **The geometry** (`src/optics.rs`). Each near crystal's needed tilt is the exact half vector between the way to
  the lamp and the way to the eye (attested physics: mirror reflection). The far crystals are integrated in closed
  form with the same law in small angles (`scene.wgsl`; derived here, and held to the exact form by
  `optics::tests`). Plates' still-air spread about 2° plus a wobble of about 1.7° (reading, inside "several
  degrees"); the layer of crystals is 320 m deep (reading); Fresnel's reflectance of ice (n = 1.31) at the
  grazing incidence pillars use (attested physics).
- **The switches.** *Flat plates*: off, the crystals are columns spinning on their long axes, whose faces point
  every which way (σ ≈ 50°), so the light is scattered into a faint diffuse glow (reading of the attested point
  that pillars need horizontally oriented faces). *Still air*: off, a restless wind tilts and stirs the crystals
  all the time, so the pillars lean and blur (reading). *The cold*: off, no crystals form and the ones there fall
  out in a second or two, so the pillars go (attested: the crystals need cold air).
- **The boats.** Squid boats light rows of metal-halide lamps of about 4 kW each over the deck, an industry cap
  of 160 kW of lamps a boat, and some have moved to LED (Tottori Prefecture,
  <https://www.pref.tottori.lg.jp/secure/1286522/siryo34503.pdf> and
  <https://www.pref.tottori.lg.jp/secure/556276/1-1led.pdf>, via search; attested). The lamps' colours here
  (metal-halide white, an LED green, a harbour's sodium orange) and the row of seven lamps are readings. The sea
  under them is a rough mirror whose facets' slopes spread as Cox and Munk measured (reading of the method; the
  slope numbers are tuned).

## The style: Moholy-Nagy's Light Prop, as filmed in *Ein Lichtspiel schwarz weiss grau*

- **The machine** (attested, Moholy-Nagy, "Lichtrequisit einer elektrischen Bühne", *Die Form* 5, 11/12, June
  1930, pp. 297–299, with E. T. Scheffauer's abridged English translation; fetched as
  <https://monoskop.org/images/a/a1/Moholy_Nagy_Laszlo_1930_Lichtrequisit_einer_elektrischen_Buehne.pdf>):
  a cubic box 120 × 120 cm with a circular stage opening; round it on the back of the front plate, and round a
  second opening on a plate inside, "about 70 illumination bulbs, each 15 watt power and 5 searchlight bulbs, each
  100 watt", yellow, green, blue, red and white; "Solitary bulbs flash up in various places according to a
  pre-arranged plan", the plan drawn as one turn of the switching drum, "two minutes, 31 phases"; the light falls
  on a mechanism in constant movement on a revolving circular plate in three sectors, of transparent,
  translucent and perforated materials (gauze, rods, wire netting; a perforated nickel-plated polished brass disc
  before a fixed aluminium one; a glass spiral on a glass rod over "a slanting, bisected glass plate ... suspended
  above another circular plate which reflects the movements above"), throwing linear shadows and reflections on
  the box's rear wall or, in a dark room, on a screen of any size. Designed by Moholy-Nagy, constructed by Stefan
  Sebök, built by AEG's theatre department for the Werkbund exhibition in Paris, 1930.
- **The film.** *Ein Lichtspiel schwarz weiss grau* (1930), silent, black and white, about six minutes, of the
  Light Prop's patterns of light and shade, with superimposition, lens fragmentation and a brief negative
  sequence (IMDb, BFI, Vimeo listing via search; John Coulthart,
  <https://www.johncoulthart.com/feuilleton/2015/06/27/lichtspiel-schwarz-weiss-grau-a-film-by-laszlo-moholy-nagy/>;
  attested). Harvard's Light Prop is "still operational today" (<https://harvardartmuseums.org/art/299819>).
- **How the toy follows it.**
  - Coloured lamps switched to a plan: the boats are the bulbs, and the fleet is switched by a drum of 31 phases
    a two-minute turn from the opening, two berths' contacts a phase; a finger stops it and it takes over again
    after 12 s untouched (`fleet.rs`; the numbers attested, their use here a reading).
  - Small moving mirrors catching the light: the crystals are the Prop's polished mirrors and the sea is the
    mirror plate under the glass; each is a reflecting surface with its true geometry (`air.rs`, `scene.wgsl`).
    The few brightest flashes each frame are drawn with a hard cross, as a polished point flares in a lens
    (reading), so single mirrors can be seen.
  - The light thrown on the dark: the pillars are the light the mirrors throw onto the night, as the Prop's
    were thrown on its wall (reading).
  - Filmed in black, white and grey (`film.wgsl`): the scene is lit in colour, as the Prop's bulbs were, and seen
    by a black-and-white stock whose colour sensitivity (blue-heavy, weak in the red) is an early panchromatic
    film's (reading: the film's stock is not recorded), so a sodium lamp prints darker than a white one;
    developed as a negative on a characteristic curve with grain in its density, printed as a positive through
    it (reading of standard practice); 24 frames a second, each held, with the film's weave in the gate, the
    shutter's flicker, halation round bright points, and now and then dirt on the negative printing white
    (reading). The lens is a long one focused on the boats, so near crystals are soft discs (reading).
  - The turning parts (`machine.rs`, `scene.wgsl`): what Lichtspiel films is mostly the light the Prop throws,
    hard-edged dots, moving shadow lines and caustics on the dark, not the machine itself. So the boats' lamps
    are the bulbs and the crystals the screen: each lamp shines through one of the Prop's parts as it turns, a
    perforated disc (rings of round holes: dots sweeping on arcs), wire netting (a grid of hard shadow lines),
    or a glass spiral (its caustics, thin bright lines winding outward), so each pillar is made of that part's
    light, and the sea gives it back mirrored (the parts attested; their place in front of the lamps a
    reading). At each of the drum's phases every lamp moves on to its next part at once, the turning lurches
    and reverses, and every pillar flares: the drum's beat, with its relay's click; each phase throws two
    contacts, so boats light and go out on their own (reading). A shake prints a few frames as the negative (the brief negative sequence, attested;
    its timing a reading). Not done: the prism shots and the superimposition of whole shots.
  - The boats themselves: hull, wheelhouse, masts and the wire the lamps hang from stand black against the
    light behind them, riding the swell (reading of squid boats' common layout); a pillar is as wide as its
    boat's row of lamps, a column rather than a wedge from a point (the geometry's, `scene.wgsl`).
  - The crystals fall in drifts and clumps that the breeze and their fall carry through each pillar, so the
    pillars breathe (reading: real pillars flicker and pulse as the crystal density changes).

## The sound: Berlin, 1930

- **The Trautonium** (attested, Wikipedia, <https://en.wikipedia.org/wiki/Trautonium>): invented in 1930 by
  Friedrich Trautwein at the Rundfunkversuchsstelle of the Berlin Musikhochschule; neon-tube relaxation
  oscillators giving sawtooth-like waves, through two parallel resonant filter circuits; played by pressing a
  resistive wire to a metal plate, so the pitch glides, with the finger's pressure as loudness; first heard in
  June 1930 (the 20th or the 30th: sources differ) at "Neue Musik Berlin 1930" (Sala and Hindemith); Hindemith wrote trios for three Trautoniums
  tuned bass, middle and high. Sala's noise generator, subharmonics and formant banks came later and are not used.
- **How the toy uses it** (`sound.rs`; readings): the three brightest pillars are three Trautoniums, bass,
  middle and high by nearness; a boat's place on the strait picks its note on a wire marked in fourths and
  fifths; the pillar's light (its glow and the flashes in it) is the finger's pressure; the lamp's colour sets the
  two resonances; the wind's lean bends the notes as a finger slides, and turbulence shakes them. Each crystal
  that flashes is a short tick of the same neon oscillator, higher the higher up the sky. The Light Prop's own
  sound is its switching: every lamp lit or put out, and every phase of the drum, is a relay's click.
- **The generators.** Each lit boat's diesel generator turns at 1500 a minute for 50 Hz (Hokkaido is on 50 Hz;
  attested common knowledge), heard far off as a low beat, each boat a little off the others (reading).
- **Considered:** Moholy-Nagy's own sound work, *Tönendes ABC* (1932/33), drawn and photographed signs read by
  the projector's optical sound head (BFI, via search; attested), is two years later and was not used.

## Museum card

For `Toy::museum` once the kit has it (`info::Exhibit`, PR 78); every URL fetched on 30 Nov 2026.

```rust
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Light Prop for an Electric Stage",
                "László Moholy-Nagy, Berlin, 1930",
                "Bulbs switched by a drum lit moving mirrors, glass and perforated metal; he filmed the light it threw.",
            )
            .see("See it at the Harvard Art Museums", "https://harvardartmuseums.org/art/299819"),
            Exhibit::sound(
                "The Trautonium",
                "Friedrich Trautwein and Oskar Sala, Berlin, 1930",
                "A neon tube's sawtooth through two resonant circuits, played by pressing a wire to a rail.",
            )
            .see("See it at the Deutsches Museum", "https://artsandculture.google.com/story/the-legacy-of-oskar-sala/2AXRwg7z734RKQ"),
            Exhibit::real(
                "Light pillars",
                "Kenneth Sassen, Journal of the Optical Society of America A, 1987",
                "Plate crystals' tilts spread normally about level: each a mirror, together a column over every light.",
            )
            .see("Read the study", "https://opg.optica.org/abstract.cfm?URI=josaa-4-3-570"),
        ]
    }
```

- Harvard Art Museums, the Light Prop (Busch-Reisinger Museum), "still operational today": fetched.
- Deutsches Museum's story on Google Arts & Culture: the Rundfunkversuchsstelle Trautonium of 1930, "the oldest
  Trautonium", kept there: fetched.
- Sassen, "Polarization and Brewster angle properties of light pillars", JOSA A 4(3), 570–580 (1987): the
  abstract, fetched.

Wired in on November 30, 2026, with a place label: Hakodate's tourism site (hakobura.jp, features/8, from 2012) on the
squid boats' lights (漁火) lining the Tsugaru Strait; its features page on the squid season gives June to January.
Fetched that day.
