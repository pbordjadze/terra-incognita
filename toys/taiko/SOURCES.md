# Taiko: sources

Kumi-daiko (ensemble taiko) at Ogi, on the south of Sado Island, Niigata, Japan (37.82 N, 138.28 E), where
Kodo live. Every page below was fetched on December 28–29, 2026; quotations are verbatim (some through a
fetching tool that quotes in short pieces). What is drawn or invented rather than attested is said under each
heading.

## The real thing

**Kodo and Ogi.** Wikipedia, "Kodō (taiko group)" (https://en.wikipedia.org/wiki/Kod%C5%8D_(taiko_group)):
"Kodō was formed in 1981 and made their debut at the Berliner Philharmonie in the same year"; "Kodō is
sometimes considered to be simply renamed from the taiko group Ondekoza organized in 1971"; "The Village is
situated in Ogi on the southern part of Sado Island"; "other traditional Japanese musical instruments such as
fue and shamisen make an appearance on stage". Kodo's own page (https://www.kodo.or.jp/en/about/, in
Japanese): the name takes its sound from the heartbeat ("心臓の鼓動から音（おん）をとった名前"); with Sado City
it has held the Earth Celebration since 1988 ("1988年より佐渡市と共に国際芸術祭「アース・セレブレーション（地球の祝祭）」を開催");
it runs the Sado Taiko Experience Exchange Hall, Tatakokan ("佐渡太鼓体験交流館（たたこう館）の運営"). The Earth
Celebration's page (https://www.earthcelebration.jp/) gives Ogi, Sado City ("新潟県佐渡市小木") and August
(2026: August 21–23). Tatakokan (https://tatakokan.jp/): at "新潟県佐渡市小木金田新田150-3", where visitors
"叩いて、聴いて、見て、さわって" the drums; closed for the winter from December 5, 2026 to March 2, 2027.

**Don, ka and the ji.** Wikipedia, "Jiuchi" (https://en.wikipedia.org/wiki/Jiuchi): "Jiuchi (地打ち), commonly
referred to as "ji," is the base beat or underlying rhythm in traditional Japanese music"; "played most often
on a smaller rope-tied drum (the "shime-daiko")"; the simplest ji is "a simple, even rhythm, sung using kuchi
shoka as "do ko do ko."" Wikipedia, "Kuchi shōga" (search summary, https://en.wikipedia.org/wiki/Kuchi_sh%C5%8Dga):
don, the deep sound from the head's centre; ka, a sharp tap on the rim. The toy's ji is that straight ji, an
eighth-note stroke each, accented on the beat ("do") and lighter off it ("ko").

**The lesson.** Invented, from the general practice of teaching taiko by call and response: the sensei plays a
bar, the student plays it back. No source here describes Kodo's own teaching. The phrase starting on the
first and third beats, growing a stroke at a time (the beats first, then between them, a rim stroke now and
then), the pace (92 to 150 beats a minute, 3 more for each clean answer), the windows (±125 ms, tightening to
±60), the three lives and the closing roll are the toy's. "Oroshi" (a roll that quickens) is the closing's
name in taiko; its shape here is ours. Nothing of Kodo's repertoire is played: every phrase is made up as the
go goes.

**The drums' modes.** Thomas D. Rossing, "Acoustics of percussion instruments: Recent progress", Acoustical
Science and Technology 22(3), 2001 (https://www.jstage.jst.go.jp/article/ast/22/3/22_3_177/_article, its PDF
read): "Japanese drums fall into two main classes: braced heads and nailed heads"; "The o-daiko is a large
nailed drum consisting of two cowhide membranes stretched tightly across the ends of a wooden cylinder 50–100
cm in diameter and about 1 m in length"; "Obata and Tesima found modes of vibration in the o-daiko to be
somewhat similar to those in the bass drum. Pairs of (0,1) modes were found to have frequencies that ranged
from about 168 Hz and 193 Hz, under conditions of high humidity, to 202 Hz and 227 Hz at low humidity. In the
higher mode of each pair, the two membranes move in opposite directions. The next mode at 333 Hz was
identified as the (1,1) mode, and the (2,1) mode was found at 468 Hz." Also: "a shallow turi-daiko 29 cm in
diameter ... A single (0,1) mode was observed to have a frequency of 195 Hz."
H. Suzuki, N. Yamaguchi and H. Izumi, "Theoretical and experimental studies on the resonance frequencies of a
stretched circular plate ...", Acoustical Science and Technology 30(5), 2009
(https://www.jstage.jst.go.jp/article/ast/30/5/30_5_348/_article): on a 48 cm nagado-daiko, the head's
stiffness hardly changes the spacing of the lowest modes (abstract), so the modes above (2,1) are spaced as an
ideal membrane's.

`drums.rs` is that: the (0,1) pair, (1,1) and (2,1) at the measured dry values, the six modes above at an
ideal membrane's ratios over the (2,1) (its Bessel zeros j_mn); each mode excited by its shape where the stroke
lands (J_m(j_mn r)), by a half-sine contact a few milliseconds long (shorter for a harder stroke, so harder is
brighter) and by how well the mode radiates (the breathing m = 0 modes most). Our reading, not measured: Kodo's
big drum taken as larger than Rossing's range, every mode lower by 0.62; the decay times (0.3–1.5 s); the
pitch falling a few percent after a hard stroke (tension modulation, as drums do; its size ours); the rim's
wood (four modes, 640–2870 Hz); the shime's modes (no measurement found: a tight small head, its (0,1) pair
392 and 446 Hz, ringing short). The humidity switch uses Obata and Tesima's humid/dry ratio (168/202).

## The look

**Katsushika Hokusai, Odori hitori geiko (Dance Instruction Manual), Edo, 1815.** Into Japan Waraku,
"Hokusai's ... copybooks" (https://intojapanwaraku.com/rock/art-rock/1627/): 『踊独稽古』, 1815, a visual tutorial
of a kabuki dance choreographed by Fujima Shinzaburō, the steps drawn in sequence from start to finish, read
right to left, for learning alone; the writer says the layout "seems like the prototype of animation"; the
copybooks were woodblock prints made from Hokusai's drawings and published in quantity. The Freer Gallery's
record (https://asia.si.edu/, search summary only: the page refused the fetch) gives "woodblock printed; ink on
paper", Hokusai as artist, Fujima Shinzaburō as editor, Tsuruya Kinsuke as publisher (with a question mark).
Wikipedia, "Hokusai Manga" (https://en.wikipedia.org/wiki/Hokusai_Manga), the sketchbooks Hokusai began in
1814: "Block-printed in three colours (black, gray and pale flesh)". Wikipedia, "Woodblock printing in Japan"
(https://en.wikipedia.org/wiki/Woodblock_printing_in_Japan): "The text or image is first drawn onto thin
washi (Japanese paper), called gampi" and glued face-down onto "a block of smooth cherry"; "Wood is then
chiseled away, based on the drawing outlines"; "A separate block was carved to apply only the part of the
image designated for a single color"; "two registration marks carved into the blocks called 'kento'"; "a flat
hand-held tool called a baren is used to press the paper against the woodblock"; "water-based inks".

As built: every picture is cut anew into three blocks (`print.rs`, `scene.rs`; one channel each of a layer):
the key block's black lines, a grey tint and a pale flesh tint, the Manga's three colours. The key block is
cut as a carver follows a brush drawing: each line swells and thins along its length, wavers a little and
is fuller where the brush came down and lifted; a ring is a brush's circle, heavier where it began and
closed (the wobble fixed by where the line lies, so a still line is cut the same each impression). The
press (`print.wgsl`) pulls them on washi: the knife's crisp, slightly ragged edge (no soft edges anywhere),
the sumi pooled at a line's edges and thinner inside a broad black, each tint laid a point or two out of
register against the key block (a new slip each impression, one fixed slip under Reduce Motion), the cherry
block's grain and the pigment's speckle in the flats, the baren's uneven pressure, the paper's long fibres.
The drums' hides are printed in the flesh block, the ō-daiko's keyaki rim in the grey. The book's steps
carry numbers and words beside the figures; here each cell is numbered (一 to 八) and the kuchi shōga a
drummer sings is cut under it (ドン, カ), and ドン on the big drum's head and カ on its rim say where each is
struck. Each figure strikes its own way (the hands alternate; a don leans in with the other arm flung up,
a ka stands up with the other arm low). Each bar is a fresh impression (its own registration
and seed). The phrase is drawn as the 1815 book draws a dance: a row of small figures, one a step, read from the
right; the sensei's call prints each in the key block as it sounds, the answer leaves them in grey until you
play them back. Invented: the drums seen from their players, the bachi, the rings and force lines (in the
manner of Hokusai's motion lines, not copied from a page), Ogi's harbour with its tub boat, a black pine and seigaiha waves in
the margin, the red seals for each clean answer (a seal is stamped by hand, not printed from a block: drawn
over the impression), and the ink blots for answers gone wrong. Whether Odori hitori geiko itself was printed in
colour is not established here; the colours follow the Manga of the same years.

**The tub boats.** Ogi's tarai-bune (tub boats rowed by one person standing) are well known; no page about
them was fetched, so the boat is drawn from general knowledge and is the least attested thing here.

## The sound

The toy's sound is the instrument itself, modelled (`drums.rs`, above): the ō-daiko and the shime-daiko as
their membranes' modes, the rims as wood, the bachi's click as filtered noise, played into a small open-air
room for Ogi's stage among the pines (four combs and two all-passes, Schroeder's way, and one echo off the
hill at 118 ms; sizes ours). The style's period (Edo, 1815) gave no other voice: the book is silent, and the
drums are the period's own instruments; nothing else is played. Attested: the measured modes above. Drawn: the
decays, the rim, the shime, the room, the mix (a gentle peak follower then tanh, so nothing clips).

A finger's stroke starts in the next audio block; the toy's own strokes (the ji, the call) are sent about
120 ms ahead with their time and start on their sample (`drums::Clock`), so picture and sound agree under
frame jitter. A stroke where none was asked during your answer is pressed dead (the bachi left on the head:
every mode damped eightfold), the real mistake; the toy's ji falls silent under a friend's hands. The most
strokes ringing at once is fourteen; each new one tucks the old a little under it.

## Licences

Everything is made in code; nothing is recorded, sampled or copied. No image, sound or text of Kodo's, the
Freer's or any book is bundled.
