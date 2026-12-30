# Q'eswachaka: sources

Every page below was fetched in December 2026 before it was quoted. What the toy invents is said under each
heading. The bridge is a living tradition of four communities: the toy shows its physics and its craft only,
no ritual and none of its sacred art, and the renewal itself happens off screen (a new bridge simply stands
there in June).

## The real thing

**The bridge.** Wikipedia, *Q'eswachaka* (https://en.wikipedia.org/wiki/Q%27eswachaka): over the Apurímac
near Quehue, in Cusco; about 28 m long and 1.2 m wide, made of q'oya
(ichu) grass; renewed each year in the second week of June by the communities of Chaupibanda, Choccayhua,
Huinchiri and Collana Quehue; on UNESCO's Representative List since 2013. It fell in 2021 and again on
17 May 2025, and was made again each time. The span here is 28 m (`bridge.rs`, `SPAN`).

**What it is made of.** UNESCO, *Knowledge, skills and rituals related to the annual renewal of the
Q'eswachaka bridge* (https://ich.unesco.org/en/RL/knowledge-practices-and-rituals-related-to-the-annual-renewal-of-the-qeswachaka-bridge-00594):
the families twist the grass into thin cords, which are braided into six great ropes and tied to ancient stone
bases; the renewal takes three days. Slate, "The Last Incan Grass Bridge" (2011,
https://www.slate.com/articles/life/world_of_wonders/2011/02/the_last_incan_grass_bridge.single.html): four
parallel ropes for the floor, covered with a mat of sticks, and two thick cables as handrails; each rope
braided from about three dozen cords, about six inches thick. So six cables: four floor, two rails, a stick
mat across the floor and ties down from rails to floor (`bridge.rs`, `figures.rs`).

**How strong.** The same Slate article: John Ochsendorf (MIT) found that one cable holds about 4,000 lb of
tension; the bridge's middle sags about ten feet; the grass "wouldn't hold up for more than a couple of years"
out in the weather. A cable here parts at 17,800 N (4,000 lbf, `STRENGTH_N`). Wikipedia's *Inca rope bridge*
(https://en.wikipedia.org/wiki/Inca_rope_bridge) gives renewal every two or three years for the old bridges in
general; Q'eswachaka's is yearly.

**The rope as a cable.** Each cable is 29 nodes a metre apart, solved by position-based dynamics 1,800 times a
second; links only pull, never push. Under its own weight it hangs as a catenary (the test checks its pull
against wL²/8d); a load presses on the nodes under the feet; wind drags on each metre as ½ρC_d v|v| with air
at 0.85 kg/m³ (the gorge is high). A haul shortens or lengthens the rope's rest length at the near anchors.

**What is drawn.**
- Grass rope's stiffness (EA 220 kN, about 8% stretch at its strength) and its weight (4.5 kg/m) are drawn,
  not measured.
- How fast it weakens: 4.5% of its strength a month, so a year-old bridge has about half (drawn, from Slate's
  "a couple of years"). Each month the ropes also settle a few centimetres longer.
- The wind: gusts up the gorge every several seconds, their front travelling at 3 m/s (drawn slower than a
  real front, so its dust is seen coming up the gorge for a few seconds and the grass ahead of it bends first), and a wind that builds through a go (an up-valley wind rising toward afternoon, the day drawn
  into a minute), never past 26 m/s.
- How the carrier keeps his feet (how much roll and jolt he can stand, how a crouch and a grip on the rails
  help) is a game's rule, not a measurement; so is how long he can crouch holding on (about 8 s before his
  arms tire, then up and on by 16 s, held or not), and how much stronger the gusts are once a first crossing
  is made (drawn so that only the first go crosses by itself).
- How a cable shows its pull: thinning, paling as its strands open, thrumming and fraying as it nears what
  it holds. A stretched braid does thin and its fibres do start and pop before it parts; the paling and how
  much each shows are drawn, to be read at a glance.
- The anchors: the real bridge's cables are tied to stone beams in its abutments and hauled tight by teams on
  the bank at its making. Here each group is lashed round a boulder that a finger drags back from the lip to
  haul it in (a game's rule, not the communities' method).
- Each go is a month on from the last, starting in June; after a cable parts the next go is the next June's
  new bridge.

## The look

**Walter Tournier, *Nuestro pequeño paraíso* (Lima, 1983).** Tenso Diagonal no. 14
(https://www.tensodiagonal.org/index.php/tensodiagonal/article/download/392/320): in his exile in Peru
Tournier turned to stop motion in plasticine because drawing meant importing, "conseguir los acetatos y
pinturas para poder dibujar implicaba importar, era un lío bárbaro"; *Nuestro pequeño paraíso* was his first
film fully in three-dimensional figures; the article quotes how he brought cartoon effects, until then
drawing's, into plasticine. Ibermedia, "Walter Tournier, constructor de fantasías"
(https://www.programaibermedia.com/walter-tournier-constructor-de-fantasias/): shot on a 35 mm camera, "Todo
se hacía casi a ciegas"; he saw what he had shot about a month later, at the lab. Gumucio Dagron, ARC 102
(rilzea.cialc.unam.mx): his figures had metal skeletons.

So: every figure and piece of the set is a lump of plasticine (`clay.rs`: rounded capsules with thumb marks
and a sheen; outlines that wander a little, as a hand-rolled lump's do, and anew on a moved piece each time it
is touched; oval thumbprints pressed into the big lumps and the ground, fingertip-sized on a puppet's limbs), the river crumpled cellophane over blue-green clay, the clouds cotton wool, the stones grey clay;
the carrier is a puppet with a big head, squashed a little on each footfall; only twelve drawings a second,
each a new pose, printed on film at 24 (`camera.rs`: the gate's weave, the lamp's flicker, grain, the print's
curve, and shadows of the moved pieces, the only ones a lamp throws each frame). What his own films' sets
looked like beyond that is not copied: the gorge is this toy's.

## The sound

Tournier's 1983 film's own sound was not found. The toy's sound is a 35 mm print's: everything mono through
one optical track (`toy_kit::voice::optical`), its band and grain.
- **The creak**: stick-slip pulses rung through resonances whose pitch goes as the root of each cable's pull
  (a string's law; about 120 Hz at 2 kN is drawn). Hauling tight raises it; slips come faster as the bridge
  moves and while a finger hauls.
- **The gorge**: pink noise band-passed higher as the wind blows harder, over a broad rush; the river far
  below as low-passed noise.
- **Fibres popping** in a cable near its strength, dry ticks faster the nearer it is to parting, and the
  creak quickening with them.
- **A gust coming**: a rush up the gorge from the right, swelling for the five seconds before its front
  arrives.
- **Steps** on the stick mat, a cable's **crack** and whip as it parts, the air past a falling bundle and
  its **splash**.
- **A quena's phrase** when a crossing ends (rising when made, falling when lost), in a pentatonic minor, in
  the instrument's range from G4 (Wikipedia, *Quena*, https://en.wikipedia.org/wiki/Quena: an end-blown
  flute of the Andes, cane or wood, blown across a notch). The phrases are made up, not any song.
