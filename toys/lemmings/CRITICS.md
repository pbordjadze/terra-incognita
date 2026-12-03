# Lemmings: critics

## Round 2 (December 3, 2026): fresh critic, from the stills and the start film. Ship: no

**What the critic praised.**
- A big step up. The header searches P582→P605, then the page draws in from the top.
- The tunnels zigzag down with lemmings in them, and the eye follows.
- The season and page number are right.
- PEAK and ICED are readable, though ICED sits tight against the corner button.
- ICED tells a story: the cyan crust, LEMMINGS 5.
- A press cuts a shaft.

**Weakest (not polish).**
- The creatures still can't be told apart:
  - lemmings read as "yellow stuff in tunnels";
  - the owls are white chevrons that read as seagulls;
  - a lone yellow square in the sky could be the owl or the sun;
  - the stoat is a small white lattice, findable only at full size;
  - an owl dropping on a lemming never reads as an event.
- The strip under the ground is still an unreadable dotted mass.
- The 1970–80 graph is tiny, with nothing linking it to the year shown.

**Facts the critic checked.** Finse in early May is usually still under snow, but the stills showed green
spring tundra with flowers.

**What the critic asked for.**
- A distinct glyph per creature, readable at phone size:
  - a Norway lemming's black head and shoulders on a golden back;
  - the owl as a big round white face with yellow eyes;
  - a long, low stoat with a black tail tip.
- The owl's drop as an event: it falls row by row, lands with a white splash, and takes a lemming.
- A marker on the graph for the year shown.
- The real season.
- A shorter black search.

**What changed.**
- **Lemmings.** A one-colour figure two rows tall. The golden body has its black head and shoulders drawn
  as a hollow outlined in gold, with a yellow eye in it, and legs in two running frames. Every cell it
  covers is yellow on black, so the encoder draws it exactly.
  - I tried blue runs first, to let a solid black head show. Blue, yellow and black can't share the
    cells, and the encoder turned each lemming into a black-and-yellow domino. So the runs stayed black
    and the head became a hollow.
  - At most 24 are drawn, and each sits in the dark of its run, or in summer at its burrow mouth.
- **Snowy owl.**
  - A big round white face with two yellow eyes, a full cell each.
  - Perched, it stands on a body. Flying, it has wings out, up and down. Stooping, its talons are down.
  - It moves a cell across and a row down at a time, so it falls row by row, at 4 rows a second.
  - It lands in a burst of cyan snow in a dark hollow its plunge made. A called owl goes for the lemming
    it hears nearest the finger and usually takes it, then rises with the golden lemming in its talons and
    eats it on the rock.
- **The sky.** The sun is gone, so the only yellow up there is the owl's eyes. The skuas, summer only,
  are now black.
- **Stoat.** 20×4: long, low and white, bounding in two frames, drawn over the lemmings. Its black tail tip
  is a break before the tail's end; on black, a black tip can only be shown as a gap.
- **The ground.** One green row, then black. The dotted red strip is gone, and the snow has the space.
- **The graph.** Six rows tall on a phone. Under its yellow bar, the shown winter's year sits in yellow
  after an arrow (↑1984), with the decades so far in green. PEAK and ICED flash beside the graph, well away
  from the corner.
- **The season.** Snow stays deep through May, melts through June and is gone in early July. These dates
  are drawn to fit yr.no's monthly means for Finsevatn (quoted in `SOURCES.md`). The years plan now has a
  slow drag through May, June and July, so its summer still isn't smeared across seasons.
- **Opening.** The search lasts 0.8 s, then the page comes in.
- **The start film** now has one finger in the sky at 4 s, so the owl's drop and catch are in the clip.

**Left open.**
- At a peak the lemmings crowd and overlap at the runs' feet.
- In summer the far fells' snow patches and the lake are busy.
- A rising owl's white face is lost against the white ice cap until it clears it.
- Still not judged: the sound and the boom and crash over a long drag.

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
