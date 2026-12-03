# The Home of the Blizzard: sources

Cape Denison, Commonwealth Bay, East Antarctica (67.01 S, 142.66 E), where the Australasian Antarctic
Expedition (1911–14, led by Douglas Mawson) built its main hut and wintered in 1912 and 1913. Every page
below was fetched on December 3, 2026; quotations are verbatim. What is drawn or invented rather than
measured is said under each heading.

## The real thing

**The wind's speed.** Thomas R. Parish, "The katabatic winds of Cape Denison and Port Martin", *Polar
Record* 20 (129), 525–532, 1981
(https://www.cambridge.org/core/journals/polar-record/article/katabatic-winds-of-cape-denison-and-port-martin/C1555111AB29A7987ED757DBC1DEC78A):
"The mean wind speed at Cape Denison was 19.3 ms−1 [43.2 mph] which far surpassed all previous surface wind
records." The expedition "encountered incredibly strong, persistent katabatic winds at Cape Denison and along
the coastal stretches of Terre Adélie and George V land."

**The cape and its wind.** Australian Antarctic Division, Mawson's Huts, "Cape Denison landscape"
(https://mawsonshuts.antarctica.gov.au/national-heritage/the-physical-remains/cape-denison-landscape/): the
cape is a "rugged, 1.5 km wide tongue of ice, snow, rock and moraine" projecting from "the steeply rising ice
cap of continental Antarctica", with "four rocky ridges, running south-south-east to north-north-west, and
three valleys"; "The largest, most westerly valley contains the four AAE huts", with Boat Harbour "at the
seaward end of this valley". The wind, "always from the south", "carries huge amounts of drift snow and ice
before it, often creating blizzards" and "whips the sea into a chop, topped with fierce spume only metres from
the shore"; "A remarkable feature of the wind is its extraordinary steadiness" (C. T. Madigan, the
expedition's meteorologist, quoted there).

**Why it blows, and how it stops.** Wondermondo, "Katabatic winds at Commonwealth Bay"
(https://www.wondermondo.com/katabatic-winds-at-commonwealth-bay/), a secondary source, used for the
mechanism only: cold air over the ice sheet is denser and drains downhill under gravity; the slope steepens
toward the coast; the bay's shape squeezes the flow onto the cape; storms can begin suddenly after calm, rage
for hours and stop abruptly; the wind weakens quickly over the sea. It quotes Madigan (1913): "unable to see an
arm's length owing to the blinding snow drift". Its figures (80 km/h mean, 66 m/s gusts) are not used: Parish's
19.3 m/s is.

`wind.rs` is that, as a toy: a line of cells down the fall line, fed by the plateau at about 16 m/s, which the
bay's funnel raises to about 24 m/s on the cape (its test holds the cape's mean between 19 and 28). A change
runs down the slope at the air's speed (at least 5 board units a second). **Invented:** the rhythm of calms (a
blow of 26–42 s, a calm of 5–7.5 s; the real ones come hours apart), the drive's small wander, the funnel's
shape, and the finger's dam (a real katabatic wind is not dammed by a hand; it stands for any barrier that
holds the cold air back: what piles up behind it pours when it goes, up to 30 m/s more, about the expedition's
strongest hourly winds). The lifting threshold for drift (7 m/s) is a round figure for "a strong wind", not a
measurement.

**The men's lean.** Not sourced as a figure: the expedition's photographs (Frank Hurley's) show men leaning
far into the wind. `wind::lean_for` is a balance of moments: tan θ = F / mg, F = ½ρ·CdA·u², with ρ = 1.35
kg/m³ (cold air), CdA = 0.85 m² and 85 kg (a man in windproofs with his gear; both estimates). It gives about
16° at 20 m/s and 48° at 40 m/s. That a man leaning on the wind goes over when it stops dead follows from the
same balance; how fast he can catch himself (0.6 rad/s) is invented.

**The anemometer.** Cup anemometers turn at about a third of the wind's speed; the arm length (15 cm) is a
round guess. The expedition's own instruments are not drawn from a source.

## The look

**Harry Julius, *Cartoons of the Moment*** (Australasian Gazette newsreel, Sydney, 1915–16), Australia's first
cinema cartoons. Fetched:

- Lambiek Comiclopedia, "Harry Julius" (https://www.lambiek.net/artists/j/julius_harry.htm): "They regularly
  used the cut-out animation technique, which Julius managed to patent in Australia in 1918"; "Julius further
  developed it by experimenting with cotton (simulating smoke) and newspaper clippings"; for *Cartoons of the
  Moment*, Julius appeared on screen, chose a topic from the newspaper and drew it on a chalkboard; colour, when
  clients wanted it, was added by hand to every frame of every print.
- ACMI, "Collected Cartoons of the Moment by Harry Julius [NFSA Compilation]"
  (https://www.acmi.net.au/works/118318--collected-cartoons-of-the-moment-by-harry-julius-nfsa-compilation/):
  "He was the first artist in Australia to animate cartoons for films"; c. 1915–c. 1916; black and white;
  silent.
- The Conversation, "From ads to Oscar winners: a century of Australian animation"
  (https://theconversation.com/from-ads-to-oscar-winners-a-century-of-australian-animation-43697): "These were
  short animations that lampooned the news stories of the day", "designed to be shown in cinemas ahead of the
  main features".

The NFSA's own pages on Julius (nfsa.gov.au) could not be fetched (they refuse automated readers); a search
summary of them says the series used paper cut-outs, white figures on a dark ground, photographed frame by
frame. Not quoted here, since not read.

As built: the setting is chalk on a black board, drawn once by a hand that wanders and skips (`chalk.rs`,
`scene.rs`) and left in place, as a chalk background under a rostrum camera is; the camera's shader lays the
board's grain under the chalk (`camera.wgsl`). The bergs are chalked on the board as tabular ones, a flat table with a fluted cliff, a hard
waterline and a reflection broken by the chop; the bay's chop is chalked in
afresh for each exposure, so it boils as a live-drawn line does. The men and the anemometer's cups are grey card
cut-outs (`cards.rs`): torn edges with a grey cut rim, a small shadow on the board, tiny dark pins at the
joints, moved between exposures; the men are dressed as sledgers (hooded windproofs, mitts) and haul a laden
sledge on traces, one behind the other (invented as a picture: no page fetched here describes the expedition's
sledges or harness). A fall is moved in three exposures and the getting up in five, as a cut-out animator moves
a figure in big steps, and the snow puffs up round him. The drift and spume are cotton wool (`drift.rs`):
ragged tufts, each its own shape, lumps bunched with torn fibres round the edge, tumbling as they are moved
on; only the fastest blur into a thin streak.
The film
is shot at 16 exposures a second, every one moved (8 with Reduce Motion), on 35 mm black and white: hand-cranked
exposure flicker, gate weave, grain, white and black dirt, the projector's fall-off.
**Invented:** Julius's topicals were caricature and wartime satire; no source says he drew Antarctica or the
expedition. The 3/4 view, the composition and every
drawing are ours. That he shot at 16 frames a second is an assumption (silent speed), as is the film's look.

## The sound

The newsreel was silent; it was heard in the picture house. **Attested:** the theatre wind machine, a V&A object
of about 1900 (https://collections.vam.ac.uk/item/O74193/sound-machine): "Free-standing wooden sound machine with
stretched canvas sheet covering ridged slatted wooden sounding wheel, turned by an iron handle which cause the
slats to create sound against the canvas covering." **Drawn from that:** `sound.rs` turns a twelve-slat drum at a
rate that follows the wind on the mast (an effects man's arm, a third of a second behind): each slat's drag a
short burst of noise through two canvas resonances that rise as it turns faster, so it rasps slat by slat in a
light wind and roars in a gale; the arm turning it is never quite even, and puts gusts in. Over it, a moan
(a narrow band of the wind's noise) and a howl: a whistle, its note climbing from about 170 Hz with the wind's
speed and swooping with the gusts, breathy with the noise round it, for the wind round the hut's eaves and
stays (invented; no source here describes either). **Invented, in the period's manner:** a pianist in the pit (a low tremolo on A
while a finger holds the cold back, a run down to the low D when it pours, a hushed chord in a calm, a hard chord
when the wind returns), a wood block when a man falls and a slide whistle when one is blown back, as effects men
used; no source here says what accompanied Julius's cartoons in any hall. Everything plays in one small room (a
few short echoes); nothing passes through a sound track, because there was none.

## The place

The huts stand, a Historic Site and Monument under the Antarctic Treaty (Wikipedia, "Cape Denison",
https://en.wikipedia.org/wiki/Cape_Denison, fetched for its coordinates: 67°0′S 142°40′E). The light on Terra's
globe is at Mawson's Huts (142.6589 E, 67.0086 S).
