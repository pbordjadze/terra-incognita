# Bianzhong: sources

Every source below was fetched while the toy was built (December 28, 2026); quotes are from the fetched
pages. What is invented is said at the end of each section.

## The bells

- Wikipedia, *Bianzhong of Marquis Yi of Zeng*
  (https://en.wikipedia.org/wiki/Bianzhong_of_Marquis_Yi_of_Zeng): "The instrument contains a total of 64
  bianzhong, which are hung at three levels and are divided into eight groups"; "The tonal range of
  Zenghouyi Bells is from C2 to D7"; the largest bell is 153.4 cm tall and weighs 203.6 kg, the smallest
  20.4 cm and 2.4 kg; unearthed in 1978 at Leigudun, Suizhou, Hubei; "made in 433 B.C."; in the middle of
  the range the set plays all twelve half tones.
- Hubei Provincial Museum on Google Arts & Culture, *The Chimes of Zeng Hou Yi* (part 2)
  (https://artsandculture.google.com/asset/the-chimes-of-zeng-hou-yi-part2/EAFVszrA5t9mRA): "The frame is
  supported by six bronze warriors and is decorated with embossment and lacquer paintings"; two players in
  front strike the low yong bells with long wooden sticks, three behind strike the alto and high yong and
  niu bells with T-shaped wooden hammers; five musicians; "3755 characters of inscriptions with inlaid
  gold"; "a Bo bell which was gifted by Xiong Zhang, the king of Chu"; each bell two tones "three scales
  apart".
- Thomas D. Rossing, Acoustical Society of America, 138th meeting
  (https://acoustics.org/pressroom/httpdocs/138th/rossing1.htm): the bells "sound two distinctly different
  musical tones, depending upon where they are struck"; "The measured intervals for the 65 bells show some
  clustering around 300 cents (minor third) and 400 cents (major third)", over "about 210 cents to 490
  cents"; "the ancient founders could tune only by ear."
- Rossing, ASA 147th meeting (https://acoustics.org/pressroom/httpdocs/147th/Rossing_AsianBells2.htm):
  "each mode becomes a doublet, which are labeled with a subscript a or b". (The same page dates the find
  to 1987; every other source says 1978.)
- R. W. Bagley, British Academy (found by search, not fetched): the bells give "a five-octave pentatonic
  scale on C". Used only for the choice below, which the Arts & Culture page's "today's C major" also
  supports.

**Invented or chosen:** the toy hangs ten bells, not 65: six of the middle tier (faces C4 D4 E4 G4 A4 C5)
and four of the bottom (C3 D3 G3 A3). The faces are the pentatonic on C; each side is a third above, major
or minor as chosen here so every side tone falls in C's seven notes (E4 F4 G4 B4 C5 E5; E3 F3 B3 C4). The
real bells' sides are thirds of both kinds (Rossing), but which is which on which bell is not from a table
of the originals. The bells' sizes go as their notes, more gently than bronze does. The phrases the painted
players call are made by the toy (a bass note on the downbeat, a melody walking the pentatonic); no
recorded or ritual repertoire.

## How a bell rings

- Bor-Tsuen Wang, Bo-Jun Li, Po-Chang Huang, Hsin-I Chiu, Gu-Hua Lin, *Discussions on Percussion Sound
  Characteristics of Chime-bells of Marquis Yi of Zeng* (29th National Conference on Sound and Vibration,
  Keelung, 2022; https://val.npust.edu.tw/wp-content/uploads/2023/08/371-曾侯乙編鐘之聲音特性探討.pdf):
  the replica at the National Museum of Natural Science, Taichung, recorded struck at the centre (正鼓音)
  and the side (側鼓音). Table 2, niuzhong a-4: struck at the face, 1099 Hz leads with 1376, 2852, 2884,
  2955, 3100, 4532, 4624, 4968 and 5174 Hz; struck at the side, 1376 Hz leads with 1099, 2853, 2894, 2955,
  3099, 4396, 4452, 4622 and 4968 Hz. "正鼓音之衰減率明顯小於側鼓音" (the face tone's decay rate is clearly
  smaller than the side tone's). The measured pairs: long-mei yongzhong G3/B3, A3/C♯4, C4/E♭4, D4/F4,
  E4/G4; large yongzhong D2/F2.
- Bor-Tsuen Wang et al., *Vibroacoustic analysis on chime bell for modal properties and sound spectrum*
  (ICSV29, 2023; https://val.npust.edu.tw/wp-content/uploads/2023/08/385-Vibroacoustic-Analysis-on-Chime-Bell-for-Modal-Properties-and-Sound-Spectrum.pdf):
  "The face-tone excitation can induce the odd modes … while the side-tone excitation produces those peak
  sound responses related to the even modes"; mode (2,1) "is not excited for face-tone excitation, because
  the excitation location is right on the nodal line"; the Mei, "a series of small convex dots around the
  top surface of bell, that is not only for decoration but may also damp out higher frequency modes".

**As built (`bells.rs`, `sound.rs`):** every bell rings the measured bell's twelve modes, its two lowest
moved to its own A- and B-tones and the rest scaled with them, each at the level the replica's spectra give
for a face strike and a side strike, blended by where the mallet lands (the centre's and the side's sweet
spots a quarter of the half-width wide; between them a little of both, and more of the mallet's knock).
Invented: the ring times (5.5 s for G3's A-tone, shorter up the range, the B-tone 0.65 of the A-tone's, the
upper modes shorter by their frequency, much shorter with the bosses on), the mallet's softness (a roll-off
above 2.6 to 4.8 kHz by force), the knock's band, and the as-cast detuning of the "Filed in tune" switch
(up to a third of a semitone).

## The look

- Hubei Provincial Museum on Google Arts & Culture, the mandarin-duck lacquer box
  (https://artsandculture.google.com/asset/彩漆木雕鸳鸯形盒/wwGPU_ytZtLd-w): 20.1 × 12.5 × 16.5 cm, found in
  the west chamber of Leigudun Tomb 1, Suizhou, excavated 1978, about 433 BCE; the body black lacquer, the
  neck and belly red with small yellow circles, jagged red and yellow lines on the wings and tail; on each
  side of the belly two paintings in rope-shaped frames of people playing drums and bells while dancing,
  "a convincing way by which chime bells were played".
- China Daily (https://govt.chinadaily.com.cn/s/202507/29/WS68888216498edec913cdf6e8/mandarin-duck-shaped-lacquer-box-from-over-2-000-years-ago.html):
  "On its sides, you can find lively paintings of mythical beasts striking bells, drums, and dancing."
- M. Wu, Y. Zhang, B. Zhang, L. Li, *Study of colored lacquerwares from Zenghou Yi Tomb in Early Warring
  States*, New Journal of Chemistry 45 (2021) 9434–9442 (the publisher's page refused the fetch; its
  abstract as indexed by search): the inner coffin's and a zither's lacquer is multilayered, with eggs and
  oil added; red is cinnabar mixed with lacquer, black is carbon black mixed with lacquer, yellow is
  pararealgar mixed with gelatin.

**As built (`picture.rs`, `bell_paint.rs`, `gloss.wgsl`):** three colours only, cinnabar red (and a darker
load of it), pararealgar yellow, on the black ground; every shape laid as brush strokes (the bells' bodies
in rows of overlapping strokes, each a slightly different load), outlines and patterns as single strokes
that swell and thin. The ground is carbon-black lacquer with the wooden core's grain faint under it; the
paint stands proud of the ground and catches a window's light on its upper edges, and the polished surface
mirrors a soft sheen. Invented: the moving picture (the box is still); the sound drawn as Chu cloud
scrolls curling out of a struck point; the yellow rings marking the side strike points (our own hint).

## The sound

The bells, modelled (above): resonators at the measured modes, rung by a wooden mallet's soft contact and
knock. The drum that keeps the time is the tomb's jiangu, a membrane's first six modes (the Bessel zeros'
ratios 1, 1.59, 2.14, 2.30, 2.65, 2.92) at 74 Hz. The room is the museum's stone hall, a four-line feedback
delay network ringing 1.9 s. The period voice is the instrument's own: no recording, no other period.
Invented: the drum's pitch and the hall's size.

## The people and the tradition

The bells were the court music of a Zeng marquis under Chu's sway; the toy plays only the instrument and
phrases of its own, no ritual, no ceremony, nothing of the burial. The Hubei Provincial Museum keeps the
originals and plays replicas for visitors in its hall.
