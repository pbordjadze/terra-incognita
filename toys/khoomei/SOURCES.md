# Khoomei: sources

Tuvan throat singing on the steppe by Kyzyl, Tuva, Russia (51.72 N, 94.45 E). Every page below was fetched on
December 28–29, 2026; quotations are verbatim. What is drawn or invented rather than measured is said under
each heading.

## The real thing

**How one voice makes two notes.** Bergevin et al., "Overtone focusing in biphonic Tuvan
throat singing", *eLife* (2020), article 50476, https://pmc.ncbi.nlm.nih.gov/articles/PMC7064340/ (the PMC copy; the
eLife page refused the fetch). Sound analysis, dynamic MRI and a vocal tract model of Tuvan singers:

- the biphonic sound is the fundamental with "a focused filter state" at a higher pitch, "formed by merging two
  formants"; F3 moves down to merge with F2. The overtones concentrate "in a narrow spectral band around
  1.5–2 kHz" (1–2 kHz in the abstract);
- the effect is "linear filtering rather than ... a nonlinear source"; the model is a source (the vocal folds)
  and a filter (the tract as concatenated tubes from MRI); the alveolar-ridge constriction sets how close F2 and
  F3 come, the uvular constriction where they meet;
- fundamentals "approximately 140 Hz for subject T2, 164 Hz for both T1 and T3"; the merged formants sit on the
  8th or the 12th harmonic in the models; the neighbouring overtones are "15–35 dB" down at ±1 and "35–65 dB" at
  ±2;
- kargyraa "does not exhibit as clearly a focused state as in Sygyt"; the paper cites Lindestad et al. on
  kargyraa's subharmonics.

**The styles and the melodies.** Wikipedia, "Tuvan throat singing"
(https://en.wikipedia.org/wiki/Tuvan_throat_singing): "Ordinarily, melodies are created by isolating the 6th,
7th, 8th, 9th, 10th, 12th and 13th partial"; "The fundamental pitch is typically around E and G below middle
C"; sygyt has "strong, flute-like or rather piercing harmonics"; kargyraa "has a deep, almost growling sound"
and "uses both the vocal and the vestibular folds", producing "an undertone exactly half the frequency of the
fundamental"; "Khoomei is traditionally a softer sounding style."

`tract.rs` is that model at the level of its formants: a Rosenberg glottal pulse through a cascade of five
Klatt resonators, F2 and F3 drawn together (to 36 Hz apart, 34 Hz wide) as the mouth sharpens, so the
harmonic nearest their meeting rings out; its test checks the neighbours fall 15–45 dB. The drone is E3,
164.8 Hz (the paper's two singers; Wikipedia's E). Kargyraa is the false folds damping every other cycle
(each second pulse 55% weaker and 3% later), which puts the undertone at half the drone and its odd
harmonics between the drone's. Ours, not measured: the formants' exact values away from the focus, the
glottal pulse's open and closing phases for each style, the kargyraa vowel's formants (an "u" at 300 Hz
opening to an "a" at 800), the jitter (0.3%).

**The singers' phrases** (`singer.rs`) are made on the harmonics Wikipedia names (6, 7, 8, 9, 10, 12, 13 for
sygyt; 5–10 for khoomei; the undertone's 5–10 for kargyraa). They are our own phrases, not transcriptions of
any song, and no song's words are sung: the toy has the instrument, not a repertoire. The breath between
phrases, the drone sagging as a breath ends, and the second singer's kargyraa drone under the fourth phrase
are invented.

**Never out of tune.** A finger moves the focus, not the pitch: the mouth can only make one of the drone's own
harmonics louder, which is why the melody can never leave the overtone series. Held still, the focus
settles on the nearest harmonic in about a tenth of a second, as a singer's mouth finds it; moving, it slides
through them. Off with the folds (a whisper), there are no harmonics to settle on, and the focus follows the
finger anywhere.

**The place.** Wikipedia, "Kyzyl" (https://en.wikipedia.org/wiki/Kyzyl): where "the Great Yenisey (Bii-Xem)
meets the Little Yenisey (Kaa-Xem) river to form the Yenisey proper"; the Khoomei festival "is held every two
years" and its programme "traditionally includes competitions among throat singing performers". 51°43′N
94°27′E. The view is invented: a summer steppe outside the town, low hills, a white ribbon of river, a yurt
(ög) and a grazing horse; two singers on a felt rug in robes with sashes and peaked hats. No ceremony, ritual
or religious site is shown.

**The tradition.** Throat singing is a living tradition of the Tuvan people. The museum card's sound label is
the field recordings by Eduard Alekseev, Zoya Kirgiz and Ted Levin, *Tuva: Voices from the Center of Asia*
(Smithsonian Folkways, 1990), "the first commercial recording of Tuvan music released in the West" (Wikipedia,
"Theodore Levin (ethnomusicologist)", https://en.wikipedia.org/wiki/Theodore_Levin_(ethnomusicologist); the
Folkways page refused automated fetches, so the card links there). Wikipedia names the ensembles Huun-Huur-Tu
("formed in 1992") and Alash ("formed at the Kyzyl Arts College in 1999").

## The look

Nikolai Voinov's paper sound (Moscow Film Factory's cartoon studio, 1931–34), with the IVOS group.

- Institut für Medienarchäologie, "Nikolai Voinov" (Andrey Smirnov's text,
  https://archiv.ima.or.at/en/nikolai-voinov/): Voinov (1900–58) "began his career as an animator in 1927"; in
  1930 he worked on the first drawn ornamental soundtracks at Avraamov's Multzvuk laboratory; in 1931 he began
  his own research at the Cartoon Studio of the Moscow Film Factory into "Paper Sound", sound waves synthesised
  from paper cutouts whose sizes and shapes were calculated, made with his tool, the Nivotone.
- Cyclowiki, "Нивотон" (https://cyclowiki.org/wiki/Нивотон): he cut paper profiles of sound waves, put them
  into the soundtrack and photographed them frame by frame on an animation stand; he made blanks from 87
  drawings, "соответственно всем тонам фортепиано" (one for each tone of the piano); lower tones are larger,
  more widely spaced figures; "Все заготовки сделаны одной величины (30*40 см); высота зубцов — 4 см" (all
  blanks one size, 30×40 cm; the teeth 4 cm high); the loudest sound fills the track's width, and "Для очень
  тихого звука зубец должен занимать в заготовке 5 мм" (for a very quiet sound the tooth takes 5 mm of the
  blank); tempo by the frames a beat (48 a quarter note slow, 12–16 fast). With Ivanov and Sazonov (IVOS) he
  made *Барыня* (1931), *Прелюд Рахманинова* (1932), *Танец Вороны* (1933) and others; his laboratory was closed
  in 1936.
- A Song of the Atom, "Painting sound and music 2" (https://songoftheatom.substack.com/p/painting-sound-and-music-2),
  quoting the *New York Times* of 11 August 1935: Voinov's combs "photographed singly and in combination onto the
  film soundtrack"; he "had begun to form a library of designs (or templates)".

As built (`stand.wgsl`): each harmonic the singers make is one of Voinov's blanks, a white paper comb laid on a
grey sky card, its teeth cut to the wave and as tall as that harmonic is loud (full height 4 cm of the blank,
never less than his 5 mm while it is heard at all); lower harmonics have broader, wider-spaced teeth, as his
lower tones did. The combs slide a little under the camera each frame, as a blank was moved for each frame. The
steppe, the yurt, the horse and the singers are cut from card and black paper on the same stand, lit by two
lamps that leave a hotspot and small shadows under lifted pieces, every edge a scissor's wander. It is shot
frame by frame at 24 a second on black-and-white 35 mm: the gate's weave, the grain, a faint flicker (small,
for the flashes gate), a speck of dust now and then. A touch starts a new frame at once rather than wait for
the next twenty-fourth.

Invented: the scene itself. No surviving IVOS picture was found to say how Voinov's cartoons looked (the
sources describe the sound, not the pictures), so the cut-paper scene is ours, made with the same means as his
combs. Showing the combs as the picture, rather than only on the track, is ours too.

## The sound

The singers are the real instrument, modelled (`tract.rs`, `sound.rs`): a band-limited Rosenberg glottal
pulse (polyBLEP at the closure) with breath noise through five Klatt resonators that glide with the mouth;
kargyraa's alternating pulses; a whisper when the throat's hum is switched off ("The throat hums"). The world's sound is the steppe's
wind, pink noise through a slowly wandering band.

The period voice is the sound film of Voinov's years: everything is mono and is printed as a variable-area
track and read back (`track.rs`). The signal becomes the clear width of the track, the loudest filling it and
no more (as Voinov's loudest teeth filled the track); a 25 µm slit over film running at 456 mm/s (24 frames of
19 mm) averages it; the print loses the band above about 6.5 kHz; the grain in the clear area hisses more the
wider it opens; the four sprocket holes a frame hum at 96 Hz; dust crackles about once in two seconds; the
amplifier blocks the track's standing light below 40 Hz. Ours, not measured: the slit width, the band's top,
the grain and hum levels. The track drawn down the left edge of the picture is the very track the sound is
read from: each frame shows its own twenty-fourth of a second, started at a closure of the first singer's
folds so a held note stands still on the film.

Attested: the variable-area sound film and Voinov's paper teeth (above). Drawn: everything about how this
particular track sounds.
