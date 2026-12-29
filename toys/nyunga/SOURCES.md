# Nyunga Nyunga: sources

The nyunga nyunga mbira of Manicaland, Zimbabwe, placed at Mutare (18.97 S, 32.67 E), Dumisani Maraire's home
town. Every page below was fetched on December 28–29, 2026; quotations are verbatim. What is ours rather than
sourced is said under each heading. Only the instrument and its secular teaching repertoire are used: no
ceremony, no sacred piece, no mbira dzavadzimu repertoire.

## The real thing

**The instrument and where it is from.** Wikipedia, "Mbira" (https://en.wikipedia.org/wiki/Mbira): "The nyunga
nyunga which normally has 15 keys, originated from Manicaland"; it traditionally provided entertainment at social
gatherings; Jeke (Jack) Tapera introduced it in the 1960s to Kwanongoma College (now the United College of Music,
Bulawayo), where two keys were added to make fifteen. On the parts: "the kushaura, the caller, leads the
performed piece as the kutsinhira, the responder, 'interlocks' a subsequent part." On the buzzers: "Bottle caps,
shells, or other objects ('machachara') are often affixed to the soundboard to create a buzzing sound." On the
gourd: an mbira "is frequently placed in a deze (calabash resonator) to amplify its sound" (said there of the
mbira dzavadzimu; the nyunga nyunga in a deze is our staging).

sympathetic-resonances.org, "15-key Karimba 'Nyunga Nyunga'" (https://sympathetic-resonances.org/help/nyunga_nyunga):
"the 15-key, 6-tone scale karimba, developed at Kwanongoma College of African Music in Bulawayo in the 1960s.
Following the lead of Dumisani Maraire it later came to be called nyunga nyunga mbira." "Its layout is an
extension of Jege Tapera's karimba which originates from Tete province of Mozambique, with two keys added in the
upper manuals." Its playing areas: "LU: Left thumb upper manual / LL: Left thumb lower manual / RI: Right index
finger upper manual / RT: Right thumb lower manual"; the highest key is "in the center, either played with the
left thumb or right index finger"; in Maraire's notation "keys are simply numbered 1-15 from left to right,
according to their position on the soundboard."

Wikipedia, "Dumisani Maraire" (https://en.wikipedia.org/wiki/Dumisani_Maraire): "Maraire was born in Mutare,
Rhodesia (now Zimbabwe)"; "He specialized in the form of mbira called nyunga nyunga"; the "famous 1–15 number
notation used on the nyunga nyunga mbira".

**The keys, note by note.** Richard Muranda, *A comparison of software-based staff notation and indigenous
memorization methods in teaching the nyunga nyunga mbira*, MMus mini-thesis, University of Pretoria, 2010
(https://repository.up.ac.za/handle/2263/23993), Figure 2.3a, the layout:

    Upper Manual        E   D   C   F'  C   D   E
                        2   4   6   8   10  12  14
    Lower Manual    A   G   F   A,  F,  C,  D,  E,
                    1   3   5   7   9   11  13  15

"F serving as the doh or tonal centre and a six note scale ... (F doh, G re, A mi, C so, D la, and E ti)". "The
index finger takes the top half of the upper manual of the nyunga nyunga mbira. The left thumb plays the left half
of the instrument; both the top and bottom manuals. The right thumb is designated to pluck the bottom keys from
the lowest key F to the far right bottom end." "the mbira learner is encouraged to keep strong long finger nails
... to help with the plucking of the mild steel keys." "Nyunga nyunga mbira music is built around the concept of
call and response with two sections." mbira.org's listing of a Stanley Mujuru instrument
(https://mbira.org/product/karimba-f-pitch-by-stanley-mujuru/): "15-key nyunganyunga, also known as karimba.
Lowest note is F", with "two eagle bottle-top buzzers".

Ours: the octave (F3 for the lowest key, 174.6 Hz), the tuning as equal temperament with each key a few cents off
by hand (`music.rs`; real tunings vary from maker to maker), the keys' lengths and widths as drawn.

**The piece.** Muranda's Figure 2.4, "The number notation grid for the Kukayiwa basic chords" (Kukayiwa, after
A. D. Maraire): right thumb 11 15 13 13 11 15 11 11 over left thumb 5 1 1 1 5 1 3 3, and Example 2.1: "the
separation indicates that the right thumb plucks first then the left." On the interlock, Wikipedia, "Kushaura"
(https://en.wikipedia.org/wiki/Kushaura): "with the kutsinhira usually being a beat behind, within a cycle of 12
beats", the parts "conceptualized as a repetition of a sequence of four cycles in a western 12/8 meter".

Ours: the arrangement (two split chords a twelve-pulse phrase, four phrases a cycle of 48 pulses at 0.15 s), the
kushaura's high line on the upper manual and the kutsinhira's own notes (`music.rs`, `HIGH`, `ANSWER`), and the
kutsinhira leaning on each chord's other note. The hands' part as played here is a teaching texture of ours on
Kukayiwa's chords, not a transcription of Kukayiwa.

## The look

*The Legend of the Sky Kingdom*, Roger Hawkins, Sunrise Productions, Harare, 2003. Wikipedia
(https://en.wikipedia.org/wiki/The_Legend_of_the_Sky_Kingdom): "Produced in Harare, Zimbabwe, the film was the
first full-length animated feature film to come out of Africa"; "The film was animated using stop motion animation
and was made by a team of fifteen people between 1999 and 2002"; "The found-object aesthetic of the film has been
described by the filmmakers as "junkmation""; "The team sorted and selected junk items from a vacant lot next to
their office."; "The filmmakers also spent two years custom-building a motion camera out of bicycle parts". Sunrise
Productions (https://sunriseproductions.tv/films/legend-sky-kingdom/): "created using stop-motion animation with
puppets built entirely from recycled materials", "The camera rig itself was improvised from bicycle parts."

As built (`set.wgsl`): every surface a found thing (a floor of tins cut open, hammered flat and riveted, each its
own faded print and rust; a calabash with a burnt band; crown corks with their 21 flutes; a paraffin lamp made
from a tin with a cellophane flame; puppet hands of rolled, printed tin over wire with a rubber band at the
knuckle and a tin nail), lit by the one lamp in the middle of the set, photographed twelve exposures a second
(three with Reduce Motion), and between exposures every loose thing a hair out of place, the flame a new cut, the
light a little different, as a hand on a set leaves it. A ringing key is caught somewhere in its swing at each
exposure, as a stop-motion camera would catch it. A touch is photographed at once (a fresh exposure), so the
answer is never a frame late. Ours: the set itself (the film's sets are not described in what we could fetch),
its colours, the lamp; nothing of the film's characters or designs is copied.

## The sound

The instrument modelled, nothing recorded (`lamella.rs`, `sound.rs`):

- **Each key** is a steel lamella clamped at the bridge and free at the tip: it rings in the bending modes of a
  clamped-free bar, 1, 6.267, 17.547 and 34.386 times its fundamental (the textbook Euler–Bernoulli cantilever,
  Rayleigh's *Theory of Sound*; the ratios are standard, our values), each key's upper modes a percent or so off as
  a hand forging it leaves them. A thumb's pluck stops what still rang and lets the key go from the tip; plucked
  harder (nearer the tip, the longer lever) the upper modes come up; the nail's flick is 3 ms of bright noise. Low
  keys ring for some 2.6 s, high ones nearer 1 s (ours).
- **The board** (three broad wooden resonances near 380, 1150 and 2700 Hz, ours, not measured) and **the gourd**
  (a Helmholtz resonance near 150 Hz, a little under the lowest key, ours): the gourd's air makes the low keys
  bloom; with the gourd switched off the board radiates thinly.
- **The bottle tops** are each a mass on a loose wire that rides the board and flies when the board falls away
  faster than the wire pulls it back, then lands with a tick in its own steel's modes (near 3, 4.9 and 7.3 kHz,
  ours): struck about once a cycle by a loud note, that is the buzz. Two on the board's plate, four on the gourd's
  rim.
- **A small room** (Schroeder's four combs and two all-passes).

The period voice: the film's own sound (its songs, with Henry Olonga among the singers, per Wikipedia) is not
used; the world here is the instrument itself, in the film's year's means, digital synthesis.

## Timing

A touch plays in the audio block after its frame (`sound.rs`: a pluck carries the touch's own time and anything
already due plays at the block's start). The parts' pulses are sent 60 ms ahead with their sim time and played at
their exact sample against the sim's clock, smoothed over frame jitter (`Voice::take`).
