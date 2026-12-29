# Termites: sources

A *Macrotermes michaelseni* mound near Otjiwarongo, Namibia (20.42 S, 17.07 E), cut away, with its fungus
garden underground, as a one-player balancing game: a day of the mound's breathing in about a minute. Every
page below was fetched on December 28, 2026; quotations are verbatim. What is a model's or drawn rather than
measured is said under each heading.

## The real thing

**How the mound breathes.** H. King, S. A. Ocko and L. Mahadevan, "Termite mounds harness diurnal temperature
oscillations for ventilation", *PNAS* 112 (37), 11589–11593, 2015 (preprint fetched at
https://arxiv.org/abs/1703.08067 and its PDF). Their mounds were *Odontotermes obesus* near Bangalore; the
toy's Namibian species was measured the same way two years later (below).

- "The thin outer flute-like conduits heat up rapidly during the day relative to the deeper chimneys, pushing
  air up the flutes and down the chimney in a closed convection cell, with the converse situation at night.
  These cyclic flows in the mound flush out CO2 from the nest and ventilate the colony".
- "During the day, when flows are relatively small, CO2 gradually builds up to nearly 6% in the nest, and drops
  to a fraction of 1% in the chimney. At night, when convective flows are large, CO2 levels remain relatively
  low everywhere."
- "This forcing mechanism is inherently transient; if the system ever came to equilibrium and the gradient
  disappeared, ventilation would stop."
- "the mound surface behaves like a breathable windbreaker" and wind "could produce a maximum dynamic pressure
  ... 0-15Pa, giving a maximum flow through the surface of 0.01mm/s ... If macroscopic holes penetrated the
  mound surface in some locations, they would dramatically change the permeability estimate".
- "The temperature differences between interior and flutes ... are significantly larger at night than during
  [the day]" and "a dead mound shows the same gradients and flows as a live one".

(Checked again on December 28, 2026: arXiv 1703.08067 is this paper, "Termite mounds harness diurnal temperature
oscillations for ventilation", King, Ocko and Mahadevan, its abstract "the mounds of the species Odontotermes
obesus". The museum card's science label is therefore the Namibian work's, linked to its abstract below.)

**In Namibia.** S. A. Ocko, H. King, D. Andreen, P. Bardunias, J. S. Turner, R. Soar and L. Mahadevan,
"Solar-powered ventilation of African termite mounds", *J. Exp. Biol.* 220, 3260–3269, 2017. The journal's
pages refused the fetch; the authors' conference abstract (SICB, "Solar-powered ventilation in African termite
mounds", King, Ocko, Mahadevan, https://sicb.org/abstracts/solar-powered-ventilation-in-african-termite-mounds)
was read instead (the museum card's science label links it): "Subsequent study of Macrotermes michaelseni, in
Southern Africa, reveals the same general mechanism: circulating flow driven by transient thermal gradients";
"thermal gradients in the African mounds appear to be directly influenced by the motion of the sun in the sky,
adding a solar-powered component". *Macrotermes michaelseni* mounds in southern Africa use the same mechanism, the sun adding to
it, and their CO2 is better mixed, so their gas exchange leans more on diffusion through the wall.

**The builders and the tunnels.** P. M. Bardunias, D. S. Calovi, N. Carey, R. Soar, J. S. Turner, R. Nagpal
and J. Werfel, "The extension of internal humidity levels beyond the soil surface facilitates mound expansion
in *Macrotermes*", *Proc. R. Soc. B* 287, 2020 (https://pmc.ncbi.nlm.nih.gov/articles/PMC7423481/):

- "we sampled three mounds of Macrotermes michaelseni (Sjostedt) ... in May 2017 at the Cheetah View Field
  Biology Station near Otjiwarongo, Namibia (20° 25′S, 17° 4′E). For each of the three mounds, a small breach
  in the outer surface of the mound was made by cutting directly into an internal conduit".
- "Macrotermes maintain humidity in homeostasis to ensure the health of the termites and their mutualistic
  fungus gardens"; "symbiotic fungus gardens that will only grow over a narrow range of environmental
  conditions".
- "workers ... bringing up and depositing soil that is far wetter than the soil of the surrounding mound
  surface"; "conduits within the mound may be excavated or remodelled without removing soil from the mound".

**The soldiers' alarm.** Phys.org on F. Hager and W. Kirchner, "Vibrational long-distance communication in the
termites Macrotermes natalensis and Odontotermes sp.", *J. Exp. Biol.* 216, 3249–3256, 2013
(https://phys.org/news/2013-08-headbanging-termites.html): "the M. natalensis termites drummed their heads
rapidly, 11 times per second", "raising their heads upwards before bashing them into the ground".

**The place.** The Cheetah Conservation Fund (https://cheetah.org/): "Our Research and Education Centre is
located in Otjiwarongo, Namibia." "We encourage visitors to see our facilities in person."

### What the game makes of it, and what is a model's

- Real: the loop's direction by day and by night and its turning over at dawn and dusk, when it stalls; the
  weak daytime flow and the CO2 that builds up then; the strong night flow; the skin warming in the sun and the
  thick core lagging; the porous wall leaking gas while the wind can't push through it, and an open hole
  letting the outside (and the wind) in; workers plugging tunnels with wet soil or digging them out; the fungus
  needing a narrow band of warmth and damp; soldiers drumming their heads in alarm, eleven strikes a second.
- A model's (`src/mound.rs`): every number. The mound is five quantities (the skin's, the core's and the nest's
  temperatures, the nest's and mound air's CO2) and the garden's dampness, stepped by hand-tuned rates so a
  day keeps the measured shape; they are never shown. The band (23–30.5 °C, under 5.5% CO2, damp) is chosen
  for play, not measured for *Termitomyces*. The day/night asymmetry is put in as measured; its cause is not
  settled. Respiration rises with warmth (a common rule of thumb, not measured here).
- Simplified: the six tunnels are the player's levers. Real *Macrotermes michaelseni* builders seal breaches
  and remodel conduits as the colony's own work, not on command, and King et al. saw them leave narrow test
  holes open; the game hands that work to a finger. Three mouths through the skin stand for the openings
  builders make and close; three underground tunnels for the conduits between the nest and the mound.
- What is going wrong is drawn at the combs, each cause its own mark (the heat's red shimmer, the chill's blue
  frost, the stale air's green mist, the drying's cracks in the floor): blinking as the garden nears the edge of
  its band, lit past it. A lost garden is named by the cause that did it the most harm, its mark flashing while
  the panel holds still a moment.
- Losing: heat and drying brown the comb and the workers carry it out; chill and stale air let the weed fungus
  (*Pseudoxylaria*, which takes over combs in failing colonies) furr it and send up its dark stalks. Both are
  drawn, not measured in a timescale of hours. A day survived ends with *Termitomyces* mushrooms, which really
  fruit from *Macrotermes* mounds (after rain, not every dawn: the mushroom is a tally, not a forecast).
- The seasons: a hotter one (whose colony also breathes harder, so a mound kept sealed goes stale by dusk), a
  gustier one, a bigger colony; each round of four a little harder. Weather is seeded each go (a noon cloud or
  none, the gusts' times).
- A knock on the mound away from a tunnel sets the soldiers drumming for a moment: they drum at a disturbance,
  as Hager and Kirchner recorded; the knock changes nothing else.

## The look

**Bandai's FL games.** The Handheld Museum's Bandai page (https://handheldmuseum.com/Bandai/index.html):
"FL stands for Flourescent Lamp, and indicates the use of a VFD display in the game." It lists *Crazy Climber
(a.k.a. Crazy Climbing)* among them. MAME's driver for these games
(https://raw.githubusercontent.com/mamedev/mame/master/src/mame/handheld/hh_ucom4.cpp):

- "NEC uCOM4 MCU tabletops/handhelds or other simple devices, most of them (emulated ones) are VFD electronic
  games/toys."
- "Bandai Crazy Climber (manufactured in Japan) * PCB labels: SM-020/SM-021 * NEC uCOM-43 MCU, label D553C 170,
  1-bit sound * cyan/red/green VFD NEC FIP6AM2-T no. 1-8 2 * color overlay: score/bird rows: pink" and "Japan:
  FL Crazy Climbing, published by Bandai".
- "VFD colors used in MAME SVGs: - #20ffe0: cyan (alone) - #80fff8: cyan (multi color VFD, relatively the
  brightest) - #ff4820: red - #50ff30: green - #4840ff: blue - #ffff48: yellow". The toy's phosphors are these.
- "FIP = fluorescent indicator panel g = number of grids".

**How a VFD is made.** Wikipedia, "Vacuum fluorescent display" (https://en.wikipedia.org/wiki/Vacuum_fluorescent_display):
"The device consists of a hot cathode (filaments), grids and anodes (phosphor)"; the cathode "is made up of fine
tungsten wires"; the grids "are made up of thin (50 micron thick) stainless steel"; "The anode consists of a
glass plate with electrically conductive traces"; "This technology was also used from 1979 to the mid-1980s in
portable electronic game units"; "early games achieved color effects using transparent filters".

As built: every picture the panel can show is a fixed segment laid out once (`src/panel.rs`, about four hundred
of them), lit or dark and nothing between, in the five phosphor colours; motion is a light stepping between
segments (`src/show.rs`), the sun across thirteen places, the air as chevrons marching along the channels at the
flow's pace. Unlit segments show faintly, as a VFD's grey phosphor does under room light; each anode is a little
brighter or dimmer than its neighbours. The tube's grid mesh darkens every lit segment with a fine hexagonal net
and five filament wires cross the panel (`src/glass.wgsl`). The unchanging picture (horizon, acacia, the mound's
skin and channels, the nest's hollow, the soil) is the screen-printed front glass, never lit (`src/print.rs`).
Drawn rather than attested: this panel's layout (it is not Crazy Climbing's, only made the way such panels were),
the mesh's pitch and the filaments' number, the cabinet; the original's multiplexing flicker is left out.

## The sound

The FL games' sound was "1-bit sound" (MAME, above): one pin of the NEC uCOM-43 into a small speaker. As built
(`src/sound.rs`): one pin, high or low, chosen each sample by a program with priorities (a tune, then a soldier's
strike, then the digging, then the veld, then the breath), every tone's period a whole number of ten-microsecond
steps, through a model of a small speaker cone in a plastic cabinet (no bass, a hump near 2 kHz). The mound's
breath is the pin flipped at random as often as the air moves; the soldiers' alarm is a click at each strike,
eleven a second (Hager and Kirchner, above); the veld is falling chirps at dawn, a cicada's gated buzz at noon,
crickets at night, all square waves. A day survived plays a rising four-note tune; a lost one the same notes
falling, slower. Drawn rather than attested: the program, its step, the speaker's response, and every tune.
