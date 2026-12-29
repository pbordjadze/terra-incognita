# Steelpan: sources

Everything here is drawn and synthesised from code; nothing is recorded or bundled. Every page quoted was
fetched on December 28–29, 2026.

## The real thing

- **The layout.** U. J. Hansen and T. D. Rossing, "The Caribbean Steelpan, and some Offsprings", Forum
  Acusticum, Budapest, 2005 (https://www.hangblog.org/pdf/hansen_rossing_the-caribbean-steelpan-and-some-offsprings.pdf):
  "Note arrangement usually follows a circle of fifths and fourths with the middle circle following the outer
  note circle in octaves, and the inner circle in turn following with the first five notes of the chromatic
  scale in a third octave". `pan.rs` lays the 29 notes so: C4 to B4 round the outside a fifth apart, C5 to B5
  inside each, C6 to E6 in the middle.
- **Who laid it out.** Wikipedia, "Steelpan" (https://en.wikipedia.org/wiki/Steelpan): Anthony Williams
  "designed the 'fourths and fifths' arrangement of notes, known as the circle of fifths. It is now the standard
  note placement for lead pans." The UWI St. Augustine release (https://sta.uwi.edu/news/releases/release.asp?id=22369,
  as summarised by a search, not fetched) puts it in the 1950s, first on his spiderweb pan.
- **The tuning.** Hansen and Rossing 2005: "Usually the lowest three partials are tuned in octaves and twelfth
  or double octaves"; T. D. Rossing and U. J. Hansen, "Vibrational Modes and Sound Spectra of Bass Steelpans"
  (ASA, https://acoustics.org/pressroom/httpdocs/141st/rossing2.html): "In the second mode, tuned an octave above
  the fundamental, a nodal line bisects the note area"; "The third mode is generally tuned an octave plus a fifth
  above the fundamental"; "a fourth mode with two intersecting nodal lines is nearly two octaves above it".
- **The coupling.** Hansen and Rossing 2005: "arranging adjacent notes with an interval of a fifth, and the second
  circle an octave above that, and tuning the lowest three partials in a 1:2:3 frequency relationship ... leads to
  the fact that the fundamental of the middle circle G5 has a frequency of 831 Hz, which coincides with the second
  partial of the adjacent G4 note section in the outer circle, and also with the third partial of the C4".
  (831 Hz is their pan's G5; equal temperament's is 784 Hz. The toy is in equal temperament at A4 = 440 Hz.)
- **Nonlinear and split.** Hansen and Rossing 2005: "impacts with increased force do not merely cause a
  proportionate spectral amplitude increase, but rather excite additional spectral components"; the oval note
  "removes the degeneracy ... causing a mode splitting, so that modes occur in pairs".
- **Size and sticks.** Wikipedia, "Steelpan": "The larger the oval, the lower the tone"; "A pan is played using
  a pair of straight sticks tipped with rubber"; the tuning of harmonic overtones developed by Bertie Marshall and
  Alan Gervais.
- **The place.** Wikipedia, "Laventille" (https://en.wikipedia.org/wiki/Laventille): "Laventille is the place where
  steel pan was born"; "the original home of the Desperadoes Steel Orchestra"; the tuners Rudolph Charles and
  Bertie Marshall.
- **Panorama.** Wikipedia, "Panorama (music competition)" (https://en.wikipedia.org/wiki/Panorama_(music_competition)):
  "The first official Trinidad Panorama was held during Carnival celebrations in 1963"; its first winner North
  Stars with "Dan Is the Man", arranged by Anthony Williams; "each steelpan orchestra plays a popular Calypso that is
  arranged into a piece with original introductions and variations".
- **The iron.** Wikipedia, "Steelpan": the automobile brake hub "iron" as early metal percussion in the
  tamboo bamboo bands of the mid-1930s.

**Invented, or not established:** which way round the face is turned (C4 at the far side, the fifths
clockwise), each note's exact size and the inner five's places (inside their own names); the decay times, mode
amplitudes, splits and the untuned upper modes (chosen by ear, not measured); the iron's modes, the scratcher,
the bass and strumming patterns; the tune (the toy's own, a calypso shape in C, nobody's song); the band
following a finger to the nearest chord round the fifths; the untuned plate's ratios (1, 1.52, 2.31, 2.93) when
the tuner's work is switched off.

## The look

Carmen D'Avino, *Pianissimo* (New York, 1963; 6 minutes; nominated for the Academy Award for Best Animated Short
Subject). Time, "Cinema: In the Year of Our Ford" (1964,
https://time.com/archive/6872579/cinema-in-the-year-of-our-ford/): "His films are painstaking creations in color,
shot frame by frame, with meticulous painting done between shots." "Pianissimo is about a player piano." "The keys
are all white." "It starts to play." "As each key hits a note it acquires a color as well, until the whole keyboard
looks like a Mediterranean awning." "D'Avino goes on coloring everything in sight, including the punched-out player
roll itself." "The colors grow and move quite magically." The BFI's summary (quoted at
https://rareautumn.blogspot.com/2010/02/pianissimo-by-carmen-davino.html): "An animated film about what could happen
if a berserk painter were left alone in a room with a mechanical piano". Wikipedia, "Carmen D'Avino"
(https://en.wikipedia.org/wiki/Carmen_D%27Avino): the nomination, and that it opened the first night of the first
New York Film Festival at Lincoln Center.

As built: the real instrument (the pan, its steel drawn once, `steel.wgsl`) is the set, lit by a bulb and never
redrawn; the paint is laid on it again for every drawing (`coat.rs`), twelve drawings a second (each shot twice)
and twenty-four in a round, each mark's edge laid again by hand and so never twice the same; each note takes its
colour when it sounds, its dent a dab and another stripe of the awning (its colour and white in turn), and the
colours grow (dabs worked outward), move (stripes turning round their dents, specks creeping off over the steel and
onto the floor) and are painted over after about a minute. The camera (`camera.wgsl`) photographs each drawing on
colour stock: the gate's weave between shots, the bulb's breath, new grain each frame, a warm dense print.
**Invented:** the paints' colours (a wheel round the fifths, so the face in fifths paints as one turning wheel);
the stripes' shape (round, not a piano's rectangles); the stock (not established); the specks; the round's falling
drops, its grey drips and the rim's stripes as its score. D'Avino painted objects in a room; there is no record he
painted a pan.

## The sound

**Attested for the style:** none found. *Pianissimo*'s soundtrack is not credited on any page fetched; the BFI's
summary names "a mechanical piano" and, in the room, a record player and tins of paint.

**As built** (`sound.rs`, `music.rs`): the instrument is the real one, modelled, as the brief for these toys asks;
the world round it is in its period. Each pan note is modal synthesis: four tuned modes (1, 2, 3 and 3.98 times the
fundamental), each a pair a fraction of a hertz to two apart (the oval's split, the pan's shimmer), the octave and
twelfth growing in over 4–7 ms out of the fundamental, three untuned upper modes there only when struck hard, and
a rubber tip's thump (contact 1.3–2.5 ms, softer and duller when soft). A tenor note rings about 1.5 s at C4, less
as it climbs. Notes whose tuned partials meet the struck note's ring along weakly (`pan::rings_with`). A held finger
rolls at fourteen strokes a second, sticks in turn. Between notes a stick strikes a dead clank. With the tuner's work
switched off, the modes go to an untuned plate's ratios and nothing rings along (nothing meets).

The band (the iron, a brake drum's six inharmonic modes, open on the off-beats and damped between; the scratcher,
banded noise chopped by its ridges; two strumming pans on the off-beats; the bass pan) is mixed to mono through a
1963 portable tape recorder's colour (nothing under 70 Hz, two poles from 6.5 kHz, a little drive and hiss): drawn,
not attested. Every event is sent as "a sound at time T" in the toy's clock and placed at its sample: a finger's
note at the touch's own time, so it starts in the very next audio block; the band's sixteenths 120 ms ahead.

## Credits

The tradition: the steelband players, tuners and arrangers of Laventille and Port of Spain; Anthony Williams's
layout; Bertie Marshall's and Alan Gervais's harmonic tuning. Nothing of any band's arrangement or any calypso is
used.
