# Termites: critics' rounds

The maker could not spawn a fresh critic in its session, so round 1 is the maker's own, done harshly from
the stills and films only (start, taps, lose, knock), not the code. Fresh critics come after, from the thread.

## Round 1 (the maker, from the evidence)

- First impression: a lit panel that reads at once as a cut-away mound: sun, chimney, air chevrons turning
  red or cyan, a nest of yellow comb with workers and red-headed soldiers. It is a VFD game, not a drawing
  with a glow over it: the ghost segments, the hex mesh and the filament lines show.
- Weakest: the unlit ghosts of the sun's and moon's arc crowd the sky, and the ghost tally of mushrooms
  reads as a fence along the ground. True to the hardware (every segment is printed whether lit or not), so
  kept, but it is busy at first sight.
- As a game: a played day is a real decision (open the spire's mouth at noon for the stale air, shut it for
  the gusts and the night cold); the loss (comb going red, carried out up the chimney, dark weed stalks) is
  as tender as the win's mushrooms. But the second go, the hot one, was won by doing nothing ten times in
  twelve: different, not harder. And a tap away from a tunnel did nothing at all.
- Fixed this round: a hot season's colony breathes harder, so a sealed mound now goes stale by dusk (idle
  wins 6 of 12 hot days, a player who vents at dusk 9 of 12, the lookahead 12 of 12; the first, kind day is
  unchanged: idle 3 of 12, a sensible plan 12 of 12). A knock anywhere else sets the soldiers drumming a
  moment, in sight and in sound, with a soft haptic.
- Sound: a speaker pin's buzz; the breath is a granular hiss tied to the flow, the soldiers a fast click,
  the veld a few chirps. Loud enough (about -15.5 LUFS), honest to one-bit, but thin.
- Left open: whether a newcomer reads why the comb is suffering before it turns (the cues are the haze, the
  heat and cold marks and the drops, all small); the ghost clutter; the gusty season is the hardest of the
  first four (a watcher wins 2 of 12, the lookahead 12 of 12).
- Ship as is: not yet; a fresh critic should see it first.

## Fresh round 1 (a fresh critic, from the evidence; ship: no)

- First impression: really looks like a VFD game (dotted phosphor, unlit segments showing), the sun on its arc,
  chevrons flipping cyan to red at noon, mushrooms at dawn a lovely surprise.
- Weakest: nothing tells you what state the game is in. The two tunnel marks (cyan ring, red blob) don't say
  which is plugged; the chevrons' colour is unclear; the combs are only yellow or red, so too hot, dry, cold or
  stale can't be told apart; the green dots near the combs mean nothing; when the comb is browned and carried
  out nothing says why.
- Fixes ranked: each failure its own lit segment at the comb; open and plugged tunnel marks clearly opposite
  shapes; give the loss one beat (a pause and a distinct sound before the workers carry the comb out); thin the
  unlit sky segments; the bottom 15% is empty.
- Sound: the noon's ~4 kHz square buzz every few seconds may be shrill on a phone.
- Words: rules ~60 words against ~40; "The rules are above" mid-rules; "skin" and "chimney" not marked on
  screen; "turns over" vague; the question device good; the switch "Colony breathes" unguessable; the science
  label's title the paper's whole long title, and the paper it links is Odontotermes in India, not Namibia.

### What the polish changed

- Each cause has its own mark at every comb (`panel.rs` `causes`): the heat's red shimmer rising over it, the
  chill's blue six-armed frost, the stale air's green mist lying over it, the drying's red cracks in the floor
  under it. A mark blinks slowly as the garden nears its band's edge and is lit and moving past it, so the
  cause shows before the harm (`Mound::near`). The old scattered green dots are gone.
- A loss is named by the cause that did the most harm (`Loss::Heat | Dry | Chill | Stale`, `Mound::cause`). It
  has its beat: the panel holds still 1.8 s (the air's chevrons stop, the workers freeze, the breath falls
  quiet) with the cause's mark flashing and a long falling slide on the pin, a silence, then the workers carry
  the browned comb out (or the weed's stalks rise) to the falling tune.
- A win is its own picture: the combs shine twice, the dawn's sun stands at once on the horizon with the night
  gone, a mushroom fruits on the mound with each note of a slower rising tune, and the day's mushroom joins
  the row on the ground.
- Tunnel marks: open is a hollow cyan ring (the hole); plugged is the same disc filled, barred across in red.
- The sky's ghosts thinned: nine suns instead of thirteen, five moons instead of seven, two rows of wind
  instead of three, and the sky's unlit phosphor drawn fainter than the rest.
- The nest is larger and lower (it now reaches the panel's foot), its combs, marks, workers and soldiers laid
  out again in it.
- The noon cicada and the night crickets are an octave and more lower (about 1.7 and 2.2 kHz) and softer.
- Words: rules 54 words in three lines, the question with "The rules are above." at its end, no "skin",
  "chimney" or "turns over"; demo "Tap a hole"; switches "The sun warms the sides", "The thick middle warms
  slowly", "Termites breathe out stale air"; the science label is now the Namibian work's ("Solar-powered
  ventilation", King, Ocko and Mahadevan, linked to its SICB abstract). arXiv 1703.08067 was checked: it is the
  PNAS paper on Odontotermes obesus, as the builder found.
- The start film is now a whole go: the mouths dug open at dawn, the nest chills, the frost lights, the
  weed takes the combs, the held moment, the stalks, and the next day.

## Fresh round 2 (a fresh critic, from the evidence; ship: no)

- Fixed from round 1: each cause its own mark, open and plugged shapes, the loss's beat, the bottom filled,
  the noon buzz.
- Weakest: in the film's loss the frost, the browned cracks and the green all light at once, so "why I lost"
  is three signals; the stale air's green reads as weed, not air.
- Fixes ranked: light only the winning cause on the held loss frame; the stale mark as air (haze, drifting
  dots); the plug a pellet or bar in the hole, not a lit disc (it read as a planet or a UFO); tie the
  chevrons to the comb (a colour shift or a pulse as they arrive); thin the sky's ghosts once more.
- Words: rules 51 words against 40; "The rules are above" still mid-line beside a second question; the rules
  never name the four dangers the marks show; check the style credit's game's name (the critic knew it as
  "Crazy Climber").
- Sound: a broadband hiss under everything may tire. Playtest: two of four first touches drew no answer,
  little moves in the first 3 s, nothing reads as a tunnel, the chevrons flip on their own.

### What the polish changed

- The held moment: the combs go dark and only the cause's mark is lit, steadily (no flash), the one thing
  lit at the combs; the browned or furred comb comes back only after it, with the carrying out or the stalks.
- The stale air is a haze of fine green dots over each comb in three frames, drifting up as fast as air moves
  through the nest and hanging where none does; the old wavy mist is gone.
- A plugged tunnel is four red pellets of wet soil packed in the hole, the hole's ring left dark round them.
- The chimney's air goes on below the foot tunnel into the nest in two more chevrons, lit in the nest's own
  warmth (red as the garden nears too hot, cyan else), so the air is seen reaching the combs; the shown
  direction turns only once the flow has plainly turned (±0.15), so a lull no longer flips it back and forth.
- The sky: seven suns, four moons, six stars, three clouds, one row of wind, its unlit phosphor fainter still.
- The program's opening: a band of lit segments passes down the whole panel in 1.4 s as the toy opens.
- Every touch answers at once: a tunnel is toggled on the finger's down; anywhere else is a knock (the
  soldiers drum, a low dull tock on the pin, a soft haptic), kept up while held; and the front glass catches
  the lamp in a ring running out from the finger, a little lighter under a held thumb.
- Sound: the breath comes in slow puffs, quicker and fuller with the flow, nearly quiet between; the speaker
  2.7 dB lower, so the start plan is -16.0 LUFS (peak -8.8 dBFS).
- Words: rules 40 words in three lines, one question, at the end with "The rules are above."; they name heat,
  cold, drought and stale air. The style name stays "FL Crazy Climbing", the Japanese title MAME's driver
  gives (hh_ucom4.cpp: "Japan: FL Crazy Climbing, published by Bandai / USA: Crazy Climber"); the look's label
  now says it was sold abroad as Crazy Climber.
