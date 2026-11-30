# Uyuni: sources

Everything quoted here was read on the page or in the document named beside it (fetched November 30, 2026).
What is made up is said so, at the end.

## The place

**Salar de Uyuni**, Wikipedia (<https://en.wikipedia.org/wiki/Salar_de_Uyuni>):

- "Salar de Uyuni is the largest salt flat in the world, with an area of approximately 10,582 square
  kilometres", "at an elevation of 3,656 m (11,995 ft) above sea level."
- "During the rainy season (December to April), the flat turns into a shallow lake", and it "transforms the
  flat into the world's largest mirror, 129 km (80 miles) across."
- "The average elevation varies by less than one meter over the entire area of the Salar."
- A photograph's caption: "Hexagonal formations in the Salar de Uyuni during the dry season."
- "the mountains Tunupa, Kusku, and Kusina, which surround the Salar"; "Incahuasi Island".

Used: the mirror after rain, its depth of a few centimetres (`FLOOD_M`, 3 cm), Tunupa on the horizon ahead
and to the right, Incahuasi a low hump to the left, the far rim of hills all round.

## The polygons

**Lasser, Nield, Ernst, Karius, Wiggs, Threadgold, Beaume and Goehring, "Salt polygons and porous media
convection"**, Physical Review X 13, 011025 (2023); arXiv:1902.03600v4 (<https://arxiv.org/pdf/1902.03600>):

- The polygons are "approximately a meter in diameter", and crusts "predominantly express polygons about 1–2
  m across".
- "We show that they are consistent with the surface expression of buoyancy-driven convection in the porous
  soil beneath a salt crust."
- "the density-driven convective dynamics of groundwater can lead to variations in the salt flux into the
  crust, with faster precipitation along the boundaries between convective cells facilitating the growth of
  a polygonal network of salt ridges".
- In three dimensions the convection organises "into a closed polygonal network of downwelling sheets, which
  surround patches of upwelling fluid."
- "about a two-fold faster deposition of salt at downwellings, relative to upwelling regions."
- "Such feedback could act through a spatial modulation of the evaporation rate E based on salt coverage,
  which then acts to pin the position of the downwellings in space."

Used: the polygons' size (`salt.rs`: cells about 1.5–2 m), ridges growing over the sinking sheets and only
there, the sheets as the boundaries round upwelling patches (`cells.rs`), and the pinning: once the ridges
grow, the convection under them is held still.

A fact in the toy's brief corrected by this paper: the polygons are a closed polygonal network, five-, six-
and seven-sided, not hexagons as such (the toy's are mostly six-sided because the model below favours
hexagons). The paper itself places "Salar de Uyuni in Chile"; it is in Bolivia (Wikipedia above).

## The waves on the water

The dispersion of capillary–gravity waves on water of depth h, ω² = (g k + σ k³ / ρ) tanh(k h), with clean
water's surface tension 0.072 N/m, is the textbook relation (`water.rs`); a test checks that the short
ripples' group speed exceeds the longer waves', which is why a ring's finest crests lead.

## The style: reflection mapping

**James F. Blinn and Martin E. Newell, "Texture and Reflection in Computer Generated Images"**,
Communications of the ACM 19:10, October 1976, 542–547; presented at SIGGRAPH '76 (the University of Utah's
copy: <https://graphics.cs.utah.edu/teapot/Texture%20and%20Reflection%20in%20Computer%20Generated%20Images.pdf>):

- "For each picture element, the vector from the object to the observer and the normal vector to the surface
  are combined to determine what part of the environment is reflected in that surface neighborhood."
- "the object is positioned at the center of a large sphere on the inside of which a picture of the
  environment has been painted. These simplifications allow the environment to be modeled as a
  two-dimensional intensity map indexed by the polar coordinate angles of the ray reflected". "(Such maps
  will be shown with azimuthal angle plotted as abscissa and polar angle plotted as ordinate.)"
- "Use of the surface normal alone is tantamount to modeling the environment on an infinitely large sphere
  ... This deficiency can be corrected by using both the surface normal and surface position".
- The lighting: "i = s(L.N) + g(L'.N)**n where L' = virtual light source direction, g = glossiness of surface
  (0 to 1)", shown "with n = 60".
- The filter: "a square pyramid with a base width of 2 × 2 picture elements"; textures from "Fourier
  synthesis. A two-dimensional frequency spectrum is specified ... This is a simple way of generating wavy or
  bumpy patterns."
- The machine: "generated on a PDP-11/45 computer having a 256K-byte random access frame buffer which was
  used as the depth buffer", "Images of nontextured objects of the type used in this paper take about 25
  minutes", "All images have a resolution of 512 × 512 picture elements"; textures "stored as 256X256
  element pictures".

**Paul Debevec, "The Story of Reflection Mapping"** (<https://pauldebevec.com/ReflectionMapping/>): the
first environment-mapped object was the Utah teapot, its map a room image "made with a paint program (which
Blinn wrote)". Blinn's own early maps and renders are on <https://pauldebevec.com/ReflectionMapping/Blinn/>:
the room map (`ROOM_adj.gif`) is a 256 × 256 picture of nine flat grey levels, and the map the teapot
reflects (`ROOMB.gif`) is the same shapes softened; the teapots are grey, on black.

**The University of Utah's history** (<https://www.sci.utah.edu/~nathang/utah-history/utah-history-analysis.pdf>):
"A camera then recorded the image, without the image ever being displayed on a screen. Color images required
several photos, each with a different colored filter." (of Utah's equipment in 1968).

How it is followed (`sky.rs`, `frame.wgsl`, `film.wgsl`):

- The sky is painted as a paint program paints: flat fills, the sky in bands (no gradient), each cumulus a
  heap of round dabs each with one flat level, the hills flat, every edge a hard step between texels, as in
  ROOM. It is stored by azimuth across and polar angle down, and looked up by the reflected ray's two
  angles, one texel for each picture element, unfiltered, so the paint's edges are the frame's stair-steps.
- The frame buffer has 512 lines; each picture element is one sample, so where the water meets a ridge the
  edge is a stair-step. The flat's normal is known at every element; the ray from the eye is reflected about
  it, using the surface's position as well as its normal, the paper's own correction (a flat mirror lit by
  the normal alone would reflect one colour everywhere). The lighting on the salt is the paper's
  s(L.N) + g(L'.N)^60 with the sun as its light source.
- The wind's ripples are a Fourier synthesis; each sinusoid's share is weighted by sinc², the transfer of a
  pyramid filter, across the picture element's footprint on the water (so ripples too fine to resolve are
  averaged away, not aliased). The crust's ridge picture is filtered by averaging four texels into one, level
  by level (the GPU's mip levels stand in for the per-element pyramid).
- Colour: three separations, red, green and blue, each a grey picture; the film pass exposes them off a tube
  whose beam draws each line, the three a fraction of an element out of register, with grain and the lens'
  fall-off.

## The sound: a MUSIC V orchestra

**Max V. Mathews, *The Technology of Computer Music***, MIT Press, 1969 (its Music V manual; a scan:
<https://auzflodykqpwhwkadtpq.supabase.co/storage/v1/object/public/library-files/mathews-technology-of-computer-music/source.pdf>):

- "Our solution to these problems involves three principles: (1) stored functions to speed computation, (2)
  unit-generator building blocks for sound-synthesizing instruments to provide great flexibility, and (3)
  the note concept for describing sound sequences."
- "In the training orchestra each function is represented by 512 samples." "Actually only 511 numbers are
  independent since F3(0) = F3(511)." "The programs that calculate and store the numbers are called GEN
  routines".
- "This would produce an oscillation whose peak amplitude would be 1 and whose frequency would be 20,000/511
  = 39.14 Hz." "The simplest OSC algorithm truncates [Si]Mod511 to the next smaller integer value. More
  complex OSC routines interpolate".
- RAN: "a source of random signals with controlled amplitude and spectrum", made of "independent random
  numbers ... connected by straight lines"; "The maximum useful value of I2 is 512."
- The converter: "At low rates (10,000 Hz), ... out-of-band energy from 5000 Hz to 10,000 Hz must be
  carefully removed", "Thus 400 12-bit sound samples can be recorded on each inch."
- It has a "Pitch-Quantizing Example" (PLS) in its contents.

How it is followed (`sound.rs`): every voice is computed at 20,000 samples a second; OSC truncates into
512-sample stored functions; RAN joins random numbers with lines, its bandwidth set by I2; the output is held
at twelve bits and smoothed by a two-pole filter at about 7 kHz; pitches quantized to a pentatonic scale.
The stored functions are made by a GEN that reads the painted sky: a ring's note repeats the sky's row at the
elevation its water reflects, and the low hum repeats the ninety degrees of sky ahead, read again as the
walker turns.

## Made up

- The model of the convection is the Swift–Hohenberg equation (Swift and Hohenberg, 1977, the standard
  model of convection's patterns), not Lasser's Darcy-flow solve; an uneven ground (a small random change to
  its control) keeps the polygons irregular. The sheets are drawn as the boundaries between the field's
  upwelling peaks. Ridge heights (to 4.5 cm), the time scales (a season in 86 seconds; ridges in about
  twenty), and rain dissolving the ridges in seconds are invented for the toy; in the field crusts grow by
  millimetres a month.
- The network is bent by a smooth field of long waves that moves each upwelling patch's centre, so the
  cells come out of uneven size; the model alone grows a near-regular honeycomb. Each ridge is drawn as a
  tent, planar flanks to a sharp crest, and the lighting is held to a few levels, so the crust is lit in flat
  fills; real ridges are rounder and rougher. The water's Fresnel term is laid in bands down the screen.
- The dark lines under the water where the sheets sink (wet salt is darker) are invented.
- The water's reflectance is Fresnel's rise toward grazing laid over a floor of 0.62 so the mirror holds to
  the walker's feet; Blinn and Newell had no Fresnel term.
- The sky is painted 2048 × 512 a sky, the upper half of the sphere only, not the paper's 256 × 256: the
  teapot never showed its environment directly, and here the sky fills half the screen, so the map is as fine
  as the frame buffer's lines. Blinn and Newell filtered their textures; this lookup is not filtered,
  softening ROOM into ROOMB is left out, and the ripples' Fourier synthesis keeps the paper's filter instead.
  The paper's images are black and white; the colour by three filtered exposures follows what Utah's history
  records of 1968, not anything recorded of Blinn's 1976 pictures. The ridges' crests are sharpened close to
  (the texture's blend steepened).
- Raindrops too small to draw one by one roughen the water as a flickering noise; the drops' and steps' rings
  are drawn as four wave trains each.
- Using the sky as the oscillators' stored functions is this toy's invention. MUSIC V was Bell Labs', not
  Utah's: the book says "It ran on a General Electric 635 computer"; a University of Iowa handout
  (<https://theremin.music.uiowa.edu/EMS.Files/Handouts/2005/S.2005/EMS.S2005.MusicVOverview.pdf>) that it
  "ran on an IBM 360". It is the digital synthesis of the style's decade, not of its building.
