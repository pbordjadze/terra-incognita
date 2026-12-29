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
