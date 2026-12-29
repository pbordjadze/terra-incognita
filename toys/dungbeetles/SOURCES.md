# Dung Beetles: sources

A duel for two on one phone (working title; the name is the owner's). Night on the veld near Vryburg, North
West, South Africa: two dung beetles roll their balls away from the pile toward their players' edges,
steering by the Milky Way. Everything is made by code; nothing is bundled or fetched.

## The real thing

- **The Milky Way compass.** Dacke, Baird, Byrne, Scholtz and Warrant, "Dung Beetles Use the Milky Way for
  Orientation", *Current Biology* 23 (2013), doi:10.1016/j.cub.2012.12.034 (record:
  https://lup.lub.lu.se/record/3438257). From the record's abstract: the beetles rolled their balls along
  straight paths under a starlit sky "but lost this ability under overcast conditions"; in the planetarium
  they "orientate equally well" under the full starlit sky and under the Milky Way alone. Species:
  *Scarabaeus satyrus* (phys.org, https://phys.org/news/2013-01-dung-beetles-stars.html).
- **Three times as long under cloud.** NBC News' report of the study
  (https://www.nbcnews.com/science/cosmic-log/dung-beetles-guided-milky-way-flna6c10402098): "It took about
  20 seconds, on average, for the bugs to make their way out of the arena under moonlit conditions" (a
  "10-foot-wide (3-meter-wide) circular arena"), and "it took three times as long on a cloudy night, or when
  the bugs were wearing those cardboard caps". Byrne on Vryburg: "We were sitting out in Vryburg, and the Milky
  Way was this massive light source."
- **Why straight: theft at the pile.** phys.org (above): rolling straight away means "they will not return
  to the dung pile, where they risk having their ball stolen by other beetles". Byrne (NBC): they "just need to
  get away from the bun fight at the poo pile".
- **The dance.** Baird, Byrne, Smolka, Warrant and Dacke, "The Dung Beetle Dance: An Orientation Behaviour?",
  *PLoS ONE* 7 (2012) e30211 (https://pmc.ncbi.nlm.nih.gov/articles/PMC3261170): beetles climb the ball and
  turn on it before rolling; dances at the pile averaged 5.7 s; they dance again when the course is disturbed
  (17 of 21 in a curved tunnel against 2 of 21 in a straight one), on meeting an obstacle (all 22 at a closed
  door), and on losing the ball. The paper notes the competition at the pile and attempts to steal balls.
- **The sky over the veld.** The bright stars of Crux, Centaurus and Musca, the Coalsack and the Carina nebula
  are placed by their galactic longitude and latitude, computed from their J2000 positions (the stars:
  Acrux, Mimosa, Gacrux, δ and ε Crucis, α and β Centauri, γ, δ and ε Centauri, α and β Muscae); magnitudes
  are the usual visual ones.

### What is the toy's, not the beetles'

- Two players and the score. A finger chooses a beetle's bearing; real beetles choose their own. Let go, a
  beetle rolls on for 1.5 s, then stops on its ball and dances, waiting for its player (a real one dances
  when it has lost its course; waiting is ours). In its own half a ball is never steered back toward the pile,
  only as far as across: the beetles' own rule, to get away from the pile, made a rule of the steering.
- Who plays a seat: a finger that lands in a half plays it for the rest of the match. A half no finger has
  played in a match is the veld's, gently: it dances longer and more often, and four dances in five it takes
  a bearing any way from the pile rather than for home, as an unsteered beetle does, so one person alone can
  beat it. Before anyone touches the veld plays both halves straight for home. A match won and left for 20 s
  goes back to the veld's own game. At 45 s the ball nearer its home takes the round. `tests/bots.rs` plays
  bots (idle, mash, flail, a sensible thumb, the veld) through whole matches and holds to these.
- The numbers: the veld's own player raids no one in the round's first 2.2 s; in a match the beetles climb their balls 0.4 s into the count-in and dance until the go (in the veld's own game the first dance is 1.1 s); rolling speed (64 points a second), the compass's drift (0.16 rad/√s under the stars, 1.5
  under full cloud, set so a crossing under cloud takes about three times as long), the drift at which a beetle
  stops to dance again (0.55 rad), and a dance of 0.55 s (the real ones at the pile last 5.7 s on average).
- A dance under the Milky Way sets the bearing right; under cloud it guesses (the study shows the result, a
  wandering path; how the beetle's error grows is ours).
- Wrestling as a race of taps, the loser thrown off and its ball knocked toward the middle: the theft is
  attested, the way it is won is invented. The sky is laid out flat in galactic longitude and latitude, not
  as a lens projects it; the field stars are drawn by chance, thicker toward the plane.
- Each player's edge as home, grass along it; the beetles drawn a quarter larger than their balls allow.

## The look: the Cape's astrographic plates

Drawn as the Royal Observatory at the Cape of Good Hope photographed its zone of the sky for the Carte du
Ciel's Astrographic Catalogue, from the Observatory's own account, *Cape Astrographic Zones* vol. IV
(1915–26), its introduction (https://archive.org/details/capeastrographic04capeuoft, text at
`capeastrographic04capeuoft_djvu.txt`):

- "The main photographic telescope is of 13 inches aperture and 11½ feet focal length, giving pictures very
  approximately on a scale of 1' of arc to a millimetre."
- The plates were "Ilford Special Rapid" with "three exposures of durations 6 m., 3 m., and 20 secs., the
  guiding telescope being displaced by 1 mm. to the North between exposures"; Special Rapid was kept "on
  account of their finer grain". Developed in Eikonogen-Hydroquinone, then Amidol.
- "The reseau consists of a sheet of silvered plate glass … on which two series of fine equi-spaced parallel
  lines have been engraved … so as to remove the silvering along these lines … spaced at intervals of 5 mm."
  A copy "is impressed on each plate": a lamp's light "made to fall on the reseau and through the ruled
  apertures on to the sensitive film", "either immediately before or immediately after exposing the plate".
- The plates were checked that "the reseau had been duly impressed with suitable intensity" and for "defects
  either of film or treatment"; the plate log's remarks include "Thin haze", "Clock driving badly".
- The zone: −40° to −52°, the plates completed in 1896 and all measured by 1926 (ASSA's history,
  https://assa.saao.ac.za/?p=10114); the réseaux used for it ran from 1897 December 7 (vol. IV).
- Triple-exposure plates' images as "roughly an equilateral triangle" and the réseau's lines showing on the
  scanned negatives as stars do: Vicente et al., "Astrometry with Carte du Ciel plates, San Fernando zone"
  (https://arxiv.org/abs/0706.1900).

How it is made here (`plate.rs`, `sky.wgsl`, `develop.wgsl`):

- A fresh plate each round. The sky is exposed on it once: every star three times, at 18, 9 and 1 parts (6
  minutes, 3 minutes, 20 seconds), each image shifted "north" between them; each image a seeing disc with a
  faint skirt, and a halation ring round the brightest (light back off the glass; ours). The Milky Way's glow
  and dust lanes, the Coalsack dark.
- The beetles' world is exposed on the same plate as a second exposure (invented: the Cape's plates hold only
  sky), and the exposure keeps running, so each ball's path builds up as a trail while the beetles, the
  balls and the pile are drawn where they are now. A plate's latent image can't be seen before it is
  developed; here it is shown developed as it goes (invented).
- Developed through a characteristic curve (density against the log of exposure, with a toe and shoulder,
  in Hurter and Driffield's manner; the curve's numbers are ours), the silver's grain (fixed on the plate, not
  moving), a few pinholes, and the réseau's lines as exposure, and seen on a light box: a negative, so what
  got most light is darkest. The cloud kept the sky's light off its part of the plate.
- Drawn larger than the plates' own scale so they read on a phone: the north shift (2.6 points, not 1 mm at
  1' a millimetre) and the réseau's squares (78 points). The beetles and balls are exposed as if lit; under
  starlight a black beetle would barely register.
- The score is ink on the glass, as measurers marked plates: a ring for each round, filled when won.
- The ink is drawn on the glass over the developed negative (`ink.rs`), in two inks, one a player: red for the
  near half, blue for the far (ours; the volume's introduction doesn't say what ink the measurers used).
  Everything a player's: a ring round the ball their beetle rolls (a stolen ball changes ink), their
  beetle's legs inked over and a broad ringed mark on its back, a turning arrow round it while it dances and the bearing its dance took, ruled out
  ahead of the ball; while two wrestle, the ball's ring split between the two inks as the tug goes. A round
  won: the ring fills with a blot that swells and settles, the winning track is inked over from the pile,
  the winner's half ruled round; the match won: a double rule, the half hatched, the rings swelling in turn.
- The cloud as a negative shows it: a heaped cumulus of lobes, starless where it hid the sky, grey where its
  underside caught the town's light (thicker, greyer), its thin edge a little darker (ours), its limb crisp
  and billowed small, as a cumulus's is.
- A bright star is a hard burnt-out disc on the plate with a thin halation ring, not a soft smudge (the
  emulsion's scatter is capped).
- The sky's middle is at galactic longitude 311°, so the Pointers lie near the pile and Crux and the Coalsack
  off to one side (the Coalsack, clear glass on a negative, drawn shallower than it is so it doesn't read
  as a moon).

## The sound

The plates were silent, so the toy is heard as the astrograph was while it took one, with the veld under it
and the beetles over it (`sound.rs`, live from the game, nothing recorded):

- Attested: the telescope was turned with the sky by its driving clock during an exposure ("This coincidence
  is maintained during exposure either by the clock movement or, if necessary, by slight hand corrections …
  a differential gearing operating in the clock movement", vol. IV; "Clock driving badly" in its log).
- Ours: the clock's sound (a governor's hum at about 160 Hz, wavering, kept low, and its train's ticks eight times a
  second, each rung through its brass rather than a bare click), running while a round's exposure runs and stopping when it is won; a seconds pendulum ticking, its
  count-in beats struck on a wooden case; the lens cap off and on as a felt thump.
- The veld: two crickets chirping near 4.6 kHz at their own rates (ours, not a recorded species), and a
  breeze, low and faint under the stars, a little louder as the cloud comes over (kept under 500 Hz).
- A match won: the pendulum's case struck three times.
- The beetles, the bottom's lower and the top's higher: a ball's crumbling scrape (grains cracking as many
  as it turns over, soft: dulled above about 2 kHz), the legs clicking as one dances, a chitin clack for each tap in a wrestle (heard at
  once), a thump as the loser is thrown, a soft fall as a ball goes home.

## Licences and credits

All code here, MIT, as the repository. No data files. The texts quoted are cited for their facts.
