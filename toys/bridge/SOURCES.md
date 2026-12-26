# The Wobbly Bridge: sources

The Millennium Bridge over the Thames in London, between Bankside and the City (51.509 N, 0.099 W), on its
opening day, 10 June 2000. Every page below was fetched on December 3, 2026; quotations are verbatim. What is
drawn or invented rather than measured is said under each heading.

## The real thing

**The bridge and its opening.** "Millennium Bridge, London", Wikipedia
(https://en.wikipedia.org/wiki/Millennium_Bridge,_London):

- "The bridge opened on 10 June 2000, one month late." "the bridge was crossed by 90,000 people, with up to
  2,000 on the bridge at a time." It was closed "on 12 June for modifications" and "reopened on 22 February
  2002".
- "the maximum sway was around 70 millimetres (2.8 in)."
- "consists of three main sections of 81 m (266 ft), 144 m (472 ft), 108 m (354 ft) (north to south)"; "the
  aluminium deck is 4 m (13 ft) wide"; "The eight suspension cables are tensioned to pull with a force of 2,000
  tons against the piers"; "the supporting cables below the deck level, giving a very shallow profile."
- The fix: "retrofitting 37 viscous fluid dampers to dissipate energy": "17 chevron dampers", "4 vertical to
  ground dampers", "16 pier dampers"; "52 tuned mass dampers add inertia to control vertical movement."
- The view: St Paul's "south façade is presented from across the river, framed by the bridge supports."

**What happened that day.** D. E. Newland, "Vibration of the London Millennium Bridge: Cause and Cure",
International Journal of Acoustics and Vibration 8 (1), 2003, 9–14 (first page:
https://iiav.org/ijav/content/volumes/8_2003_710551272264886/vol_1/385_firstpage_196081286806609.pdf):

- "For the opening ceremony, a crowd of over 1000 people had assembled on the south half of the bridge with a
  band in front. When they started to walk across, with the band playing, there was immediately an
  unexpectedly pronounced lateral movement of the bridge deck. This movement became sufficiently large for
  people to stop walking to retain their balance and sometimes to hold onto the handrails for support."
- "the south span had been moving through an amplitude of about 50 mm at 0.8 Hz and the centre span about
  75 mm at 1 Hz, approximately."
- "the 1 Hz mode of the centre span, which was strongly excited, was the span's second lateral mode, which had
  practically no torsional movement."
- "it had not been expected that pedestrians would so easily fall into step or that the lateral force per
  person would be as great as apparently proved to be the case."
- "the bridge's suspension cables sag only 2.3 metres"; "There was a significant wind blowing on the opening
  days (force 3-4), and the bridge had been decorated with large flags".

**The model.** S. H. Strogatz, D. M. Abrams, A. McRobie, B. Eckhardt and E. Ott, "Crowd synchrony on the
Millennium Bridge", Nature 438, 43–44 (2005), https://www.nature.com/articles/438043a (paywalled); its
Supplementary Information, hosted at Northwestern
(https://sites.northwestern.edu/mmcs/files/2023/02/Strogatz-Abrams-McRobie-Eckhardt-Ott-Crowd-synchrony-on-the-Millennium-Bridge-Nature-2005-Supplementary-Info.pdf):

- The equations: "M d²X/dt² + B dX/dt + KX = G Σ sin Θi" and "dΘi/dt = Ωi + CA sin(Ψ − Θi + α)".
- "Parameters: M = 1.13 × 10⁵ kg, B = 1.10 × 10⁴ kg/s, K = 4.73 × 10⁶ kg/s², G = 30 kg m/s², C = 16 m⁻¹s⁻¹,
  α = π/2, Ω0 = 6.47 rad/s corresponding to 1.03Hz, and ς = 0.0075. Normally distributed Ωi, with mean Ω0 and
  standard deviation 0.63 rad/s, corresponding to 0.1 Hz."
- The critical crowd: "Nc = (4ς/π) [K / (G C P(Ω0))]".
- "one corresponds to a motionless bridge with desynchronized walkers on it, and the other corresponds to a
  vibrating bridge with many (but not all) of the pedestrians phase-locked to the bridge's motion."
- "the perfectly resonant pedestrians (whose detunings are exactly zero) exert a force that is precisely in
  phase with the bridge velocity, and therefore pump energy into the wobbles with maximum efficiency."

Cornell's news release on the paper (https://news.cornell.edu/node/281741): the critical number of pedestrians is
"as low as 160"; past it the sway is strong enough to "force everyone into stride".

`crowd.rs` is that model, with the paper's numbers; its Nc works out at about 149 (its test holds it between 140
and 160). The span's walkers come and go at their own walking speed (1.15–1.5 m/s, invented) from the south span
and the north bank. **Added:** the mode's shape, √2·sin(2πs/144 m), since Newland says the 1 Hz sway was the
centre span's second lateral mode (each walker feels and drives the deck by its shape where he stands; the √2
keeps the paper's Nc); walkers who stop and hold the rail when the deck under them sways past 75 mm and walk on
when it is under 35 mm or after a while (Newland's "stop walking ... hold onto the handrails"; the thresholds
are invented); the dampers as 27 times the bare deck's damping, enough to put Nc out of reach (invented: the
sources give the dampers' number and kinds, not their damping). It opens twelve seconds into a crowd that came on together out of step (620 set walking, about 350 of
them on the span by then, the deck left swaying about 10 mm), so the first seconds show the pen's rosette before
the catch, and the next half minute the walkers falling into step and the sway growing (invented, so the toy shows
the moment the crowd catches the bridge). `examples/measure.rs` prints the crowd and the
sway over minutes for tuning. Not modelled: the south span's 0.8 Hz mode, the walkers' vertical footfalls, the
band and the wind.

## The look

**The harmonograph.** Herbert C. Newton (ed.), *Harmonic Vibrations and Vibration Figures* (Newton & Co.,
London, 1909), scanned at https://math.ucr.edu/home/baez/harmonograph/Harmonic_Vibrations.pdf:

- "To the top of one of the pendulums a small brass table is fixed, so that it moves to and fro as the pendulum
  swings. The top of the other pendulum carries a long rod, at the end of which a glass pen is fitted, the
  length of the rod being such that when the pendulums are at rest the tip of the pen rests on the centre of
  the brass table."
- "one moves the pen and the other the paper ... So if both are moved, we get the movements of both pendulums
  recorded."
- "if there is a difference of exactly half the path, a circle"; with friction, "the next circle commences
  inside the first one ... the design is not really a succession of circles, but one long spiral commencing at
  the outside"; "If the two pendulums are swinging in equal time, we may obtain by their combined influence on
  the pen a spiral—the unison figure."
- "The best pen is one made of glass tube drawn out to a point"; "a glass pen should always be placed
  vertically"; "it is advisable to have more than one sort of ink ... The inks should be also of different
  colours"; "The figures may be drawn upon either paper or card, but the latter is more convenient, as its
  stiffness keeps it flat on the table"; the card is "arranged under the springs of the brass table".
- "The earliest form of the Harmonograph was Professor Blackburn's pendulum, which was first shown in 1844.
  This consisted of a heavy weight, hanging by a cord, and forced by its attachments to perform an orbit which
  compounded two rectangular paths. The curves were traced in sand or lampblack by a pointer attached to the
  lower side of the weight."
- "In 1874 Mr. S. C. Tisley and Mr. Spiller, of London, showed the harmonograph in practically its present
  form."

The Science Museum Group's volume of 96 harmonograms
(https://collection.sciencemuseumgroup.org.uk/documents/aa110067131/volume-entitled-harmonograms): "Volume of 96
geometrical patterns"; the harmonograph was first described by S. C. Tisley in 1873 and later made under that
name by Tisley and Spiller.

So the look follows the pen-and-card harmonograph of Tisley and Spiller rather than Blackburn's own pendulum,
which drew in sand or lampblack, not ink (the toy's brief named Blackburn; `Toy::style` credits Tisley and
Spiller). As built (`table.rs`, `compose.wgsl`): the bridge's sway is the table's pendulum, so the card on its
brass table moves sideways with the deck; the pen hangs from a pendulum of its own, swinging at right angles, which
the crowd's push drives; the pen lays ink on the card wherever it is, more where it goes slowly, and the ink is kept
(nothing fades it); when a figure has spiralled in and stopped, has kept one size for eight seconds, or holds 65 figure radii of line (but never while the crowd is part way into step, so the
rosette's change into a loop is drawn on one card; so
neither a steady ring nor the rosette's middle fills solid), the pen is lifted, the
card slid out from under the springs and a new one clipped on: violet for the crowd's figures, blue-black once the dampers are
fitted (two of the book's inks, so a card shows which bridge drew it). The card's axis is the deck's sway, its figure's radius 50 mm at the mode's peak (less on a narrow screen, so the brass table
keeps inside it). **Invented:** the
pen's pendulum is tuned 10% slower than the deck and set swinging as the crowd comes on (a swing given it dies
over about fifteen seconds); the crowd's summed push drives it, and the push that would hold the bare deck's
sway at 50 mm swings it, at the deck's rate, 0.55 of the figure's radius. Out of step the
push is weak and ragged, the pen swings at its own rate, and the figure is a turning rosette (the two
pendulums near unison, as in Newton's figures); in step the crowd pushes hard at the deck's rate and carries
the pen with it, and the rosette gives way to one loop that keeps its place. Each pendulum works through a
lever that gives way toward the end of its travel (invented), so the largest sway stays on the card. **Invented:** the
instrument seen from above on a mahogany table under a lamp; the bridge drawn in iron-gall ink on a sheet
pinned above it (the harmonograph draws only its figure; the sketch is how the reader sees what its pendulums
stand for); the bridge's sway drawn 34 times larger than it was (75 mm doesn't show at this distance), and each
walker's sideways lean with his step three times larger, so the step shows beside it; the middle distance's
walkers thinned, so the figures there stay apart; the
inks' colours.

**The bridge as drawn** (`scene.rs`): seen from above the south span, looking north along the centre span to
St Paul's, in perspective by hand: deck edges, handrails, the cables beside the deck sagging between the piers,
the arms that carry the deck every 8 m, the north pier's Y, ripples on the river, the north bank's blocks and
St Paul's dome, drum, lantern and west towers. The towers follow Wikipedia's *St Paul's Cathedral*
(https://en.wikipedia.org/wiki/St_Paul%27s_Cathedral): they "rise above the cornice from a square block
plinth, which is plain apart from large oculi, that on the south being filled by the clock, while that on the
north is void"; "The paired pilasters at each corner project boldly"; "The entablature above the columns
breaks forward over them"; "The cap, an ogee-shaped dome, supports a gilded finial in the form of a
pineapple"; "A clock was installed in the southwest tower". The arms' spacing, the buildings and the cathedral's proportions
are drawn by eye, not measured.

## The sound

Attested: the harmonograph's makers explained its figures by musical intervals (Newton, above: "DIFFERENCES OF
PERIOD—THE ANALOGY OF MUSICAL CHORDS"; "the unison figure"), and Lissajous showed the same figures with tuning
forks. The Whipple Museum's Koenig forks
(https://www.whipplemuseum.cam.ac.uk/explore-whipple-collections/acoustics/lissajous-tuning-forks-standardisation-musical-sound):
"Each tuning fork has a small mirror mounted at the end of one prong"; "A narrow light beam is reflected from
one mirror to the next and projected onto a screen"; "These frequency ratios correspond to the musical intervals
of the octave and perfect fifth respectively"; the largest fork of their set is inscribed "UT1 128 vs." (128
vibrations to the C).

As built (`sound.rs`): every walker's step strikes a fork pitched at his own sideways rate eight octaves up (a
step a second sounds 256 vibrations, Koenig's C an octave above that fork); out of step the strikes are a
patter of near notes beating against each other, in step they fall together, twice a second, on the bridge's
own note, which a fork of its own sustains as loud as the deck sways. Under them each footfall is a thump on
the aluminium deck with a short metallic ring, the glass pen scratches on the card as fast as it travels, a
wind gusts (Newton: "force 3-4") over the river, and the crowd murmurs. **Invented:** the mapping of steps to
forks and its eight octaves, the fork's timbre (a sine with a quick clang an octave and a half up), every level
and filter.

## What a switch shows

- *Fall into step* off: the walkers keep their own rates; the crowd's push loses its rhythm, the pen falls
  back to its own rate and the loop turns into a rosette again as the sway dies over a minute; the forks
  scatter.
- *Steps push sideways* off: no walker pushes the deck; the sway dies and the pen, no longer driven, swings on
  at its own rate, dying away over about fifteen seconds.
- *No dampers yet* off: the dampers are fitted; if the deck is swaying a fresh card is slid in at once, and on
  it the sway dies within a few swings: the loop spirals in sideways to a line as the pen swings on.
