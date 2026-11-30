# Bubblers: sources

What is real and what is drawn. The sources were found by web search on Nov 13, 2026 and are cited as
those results gave them. Bubblers loads no data: the beach and its crabs are drawn and run by code.

## Real

- **The crabs.** Sand-bubbler crabs (*Dotilla* and *Scopimera*) live on tropical sandy beaches across the
  Indo-Pacific and feed at low tide, sifting the surface sand for food and leaving the rest behind as
  small balls, in paths radiating from the burrow; the rising tide washes them away. Summarised from
  https://www.amusingplanet.com/2015/12/natures-sand-artist-sand-bubbler-crab.html and
  https://a-z-animals.com/articles/why-sand-bubbler-crabs-are-the-oceans-most-prolific-illustrators/.
- **The patterns as collective work.** "Visual art inspired by the collective feeding behavior of
  sand-bubbler crabs", https://arxiv.org/pdf/1709.00410: the radial paths of balls from each burrow and
  the way neighbouring crabs' patterns meet.
- **The place.** Phuket's west-coast beaches, in the crabs' range. The search found no study of the crabs
  at Phuket itself; the place is chosen, the crabs' habits are general.

## Drawn

Every rule's numbers: the feeding pace, a ball every second or so, how far a spoke reaches, choosing the
least sifted sand for the next spoke, the fear passed from crab to crab and its distances, the tide's
timing (minutes, not hours). The crabs' look, the sand, the ripples and the water.

## The look

Drawn in the style of Ishu Patel's *Bead Game* (National Film Board of Canada, 1977).

- "thousands of beads are arranged and manipulated, assuming shapes of creatures both mythical and real";
  "They continually devour, merge, and absorb one another in explosions of color" (NFB, nfb.ca/film/bead_game).
- "brightly colored beads take on the shape of classic adversaries" (Laughing Squid, *Bead Game*, 1977).
- Patel "created the procedures for moving thousands of tiny beads under an ever-zooming-outward camera"
  (Wikipedia, *Ishu Patel*); "with the camera continuously zooming out to accommodate the escalation"
  (Wikipedia, *Bead Game*). The toy already opened close on one crab and pulled back over the beach.
- So everything is made of beads (`beads.rs`, `sand.wgsl`): each ball a crab rolls is a bead of darker,
  wet sand, the balls of one run one tone, so a starburst is spokes of dark beads on the pale beach; a crab
  is a pink figure of beads, a little larger than life against its balls, its eyes two jet ones; a burrow
  is a ring of sand beads; the sand itself is beads packed close, paler on the ripples' crests, thin and
  darker where the crabs have sifted, none where a finger has drawn; the tide a sheet of turquoise and
  white beads. The film's own beads are bright; here colour is kept for the crab and the sea, so the
  beach reads as sand.

**Drawn, not sourced:** the dark ground, the bead colours and their glass (their shade, hole and light), the
beads' size and packing, which tone a run takes, the crab drawn larger than its balls.

## The sound: the film's tabla, played by the crabs

- *Bead Game*'s music is by J.P. Ghosh (NFB, nfb.ca/film/bead_game/); the NFB's blog names the instrument:
  "Set to a funky tabla soundtrack courtesy of “Guru” Jnan Prakash Ghosh"
  (blog.nfb.ca/blog/2016/01/28/watch-5-free-ishu-patel-animation-short-films/). "The animation ties perfectly
  with the beat of the music" (Wikipedia, *Bead Game*, secondary).
- The tala (Wikipedia, *Teentaal*): "Teentaal has sixteen (16) beats in four equal divisions (Vibhag)"; its
  theka "DHA DHIN DHIN DHA | DHA DHIN DHIN DHA | DHA TIN TIN TA | TA DHIN DHIN DHA |"; "The first beat out of
  16 beats is called sam"; "the 9th beat is called khali ('empty')", and "for the khali section, Naa – a right hand bol – is used to
  indicate that the division is open".
- The strokes (Wikipedia, *Tabla*, "Basic strokes"): on the right drum "Na", "Tin", "Ti", "Te"; on the left
  "Ghe" (resonant) and "Ka, Ke, or Kat" (flat, non-resonant); "Dha: combination of Na and (Ga or Ghe)",
  "Dhin: combination of Tin and (Ga or Ghe)"; "Ti Re Ki Ta" in succession; the flam "Ghran: Ge immediately
  followed by Na". "The musician uses the heel pressure of their hand to change the pitch and tone color of
  each drum during a performance." The syahi's way of loading the head "allows these drums to produce
  harmonic overtones".
- Here (`src/sound.rs`): teentaal goes round at a steady madhya pace (a beat in 0.6 s), and the beach plays
  as much of its theka as it is busy: a few balls set down and the beats, more and the off-beats, a whole
  beach at work and runs of "ti re ki ta"; the khali's beats without the left drum; a still beach only a soft
  ghe on sam. A footstep is a DHA at once with the heel pushing the left drum's pitch up; the crabs bolting,
  a run of "ti re ki ta"; the tide coming in, the ghran flam, which starts the cycle again on sam. The drums
  are modal (the right drum's modes in whole-number ratios, the left drum's low voice and a closed slap),
  through an optical track's slit and grain.
- **Drawn, not sourced:** the tuning (the right drum on C♯4, the left near G2), every mode's level and decay,
  the pace, how busy the beach must be for each layer, the heel's push (about a fourth up), the
  optical track. Ghosh's own playing on the film was not heard.
