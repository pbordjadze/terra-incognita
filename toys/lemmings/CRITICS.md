# Lemmings: critics

## Round 1 (December 3, 2026): fresh critic, from the stills and the start film. Ship: no

**What the critic saw.**
- Frame 0 already showed the whole page, so the row-by-row arrival never shows.
- The header, the double-height title and the fastext row read as real Ceefax. It is honest teletext with
  a CRT glow, not a filter, but not beautiful at once: the white snowfield is about 40% of the screen and
  blank.
- Weakest: you can't tell what the creatures are. Lemmings are "yellow pixels in lines". Stoats are
  invisible. The owl reads in only one frame, and its drop is a thin black line with no owl at either end.

**Bugs the critic flagged.**
- A May page still titled "WINTER", with the header's page number jumping from 605 to 154 during a drag.
- Decade labels up to 2020 under a 1984–85 page.
- PEAK and ICED clipped behind the phone's button in the bottom-right corner.
- An unreadable grey dotted mass at the lower right.

**What the critic asked for.**
- Designed sprites, each creature readable at a glance:
  - a lemming with body, ears and tail, in two running frames;
  - a white owl you see drop;
  - a long, low stoat, visibly moving.
- Use the snowfield to give them room and scale.
- Let the page arrive row by row when it opens.

**What changed.**
- **A row per storey.** The runs are now counted in storeys of the page's own rows, three blocks each, with
  the ground on a row's edge. Each run is a full character row tall, and a creature fills the row. That gives
  them scale, and it keeps each creature's colour within one row's codes.
- **Runs through the whole pack.** Galleries now run all through the snowpack (about 80% of its depth).
  Slanted shafts join them, and the runs' roofs are ragged with hanging crystals. The upper snowfield is now
  mostly runs, not blank white. The grey dotted mass, the depth hoar, is gone; only its fringe hangs from the
  roof of the space at the ground.
- **Designed sprites** (`sprites.rs`):
  - lemming: 7×3, with back, ear, eye, tail stub, and legs in two running frames, facing its way;
  - pup: 4×2;
  - stoat: 11×3, bounding in two frames, white in winter and red in summer;
  - owl: 7×5 perched, with eyes where the sky shows through; 11×4 wings up and wings down; 11×5 stooping
    with talons; spread on the snow at the bottom of a plunge;
  - skua: 11×3;
  - grass nests.
  - Each creature under the snow sits in a black space as wide as itself: the run opened around it.
- **Lemmings keep apart.** An unhurried lemming won't step within a body's length of the next. The crowd is
  capped at 36.
- **The owl's drop.** It now cruises higher, stoops more slowly, and stays down 1.8 s. It leaves a hole in
  the snow where it went in.
- **Opening.** The set searches for 1.4 s, the header rolling from 580 towards 605 over a black page. Then
  the page comes in a row at a time, at the 1976 specification's 100 rows a second, about 0.7 s on a phone.
  The plans' events now start after it.
- **Fixes:**
  - the title names the season: WINTER yyyy-yy, SPRING, SUMMER or AUTUMN yyyy;
  - the header no longer rolls during a drag;
  - the decade labels stop at the page's year;
  - the numbers row is packed left so PEAK and ICED end by column 33, clear of the corner;
  - the summer far fells are green with snow patches, not a flat white band.

**Left open.**
- Lemmings bunched at a shaft's foot still clash into a yellow clump. It is the medium's colour rule.
- Two resident owls perch on the same rock and overlap.
- "Fewer, larger rows" can't be done without cropping the page's 40 columns: the cell's width is set by the
  screen's width. The scale came from storeys instead.
- Not judged: the sound, the gesture's feel, the boom and crash over time.
