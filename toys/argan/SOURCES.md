# Argan: sources

Goats in an argan tree (Argania spinosa) in the woodland inland of Essaouira, Morocco (about 31.47 N, 9.62 W).
Every page below was fetched on December 3, 2026; quotations are verbatim. What is drawn or invented rather
than taken from a source is said under each heading.

## The real thing

**Why goats climb, and the stones they spit.** Ecological Society of America, "Tree-climbing goats disperse
seeds by spitting" (EcoTone blog, May 24, 2017,
https://esa.org/esablog/2017/05/24/tree-climbing-goats-disperse-seeds-by-spitting/), on M. Delibes,
I. Castañeda and J. M. Fedriani (Estación Biológica de Doñana), "Tree-climbing goats disperse seeds during
rumination", *Frontiers in Ecology and the Environment* 15(4): 222–223, 2017 (doi:10.1002/fee.1488; the
journal's page refused our fetch, so the paper itself is not quoted here):

- goats "climb to the precarious tippy tops of native argan trees to find fresh forage", most in autumn, when
  they spend "three quarters of their foraging time" treetop grazing;
- "For goats, the fruits are a tasty treat worth climbing up to 30 feet into the branches to obtain"; the nut
  sits in "a pulpy fruit that looks a bit like a giant green olive";
- the goats spit out the clean nuts while ruminating, "delivering clean seeds to new ground";
- "Local herders occasionally prune the bushy, thorny trees for easier climbing and even help goat kids learn
  to climb."

Press summaries of the paper (not fetched in full) give 71% of spat seeds still viable; the toy's 60% chance
that a landed stone comes up is our round number, and its seedlings come up in seconds, not seasons.

**Staged goats.** National Geographic, "The real story behind Morocco's tree-climbing goats"
(https://www.nationalgeographic.com/animals/article/moroccos-tree-climbing-goats): "Goats sometimes do clamber
up argan trees of their own accord to snack on their pulpy fruit"; "Some farmers in Morocco have been placing
goats in trees for years to attract tourists"; "Nine separate herds ... can be seen adorning trees along the
roughly hundred-mile road from ancient Marrakech to Essaouira"; "It takes from seven to 15 years for argans to
reach maturity and produce fruit." The toy's goats climb by themselves, for the fruit; the place label says
so plainly.

**The place.** UNESCO, Arganeraie Biosphere Reserve (https://www.unesco.org/en/mab/arganeraie): "Year of
nomination: 1998"; "The area is known for its endemic species, the argan (Argania spinosa)"; "Argan oil has
multiple uses in cooking, medicines and cosmetics."

**Invented for the toy.** The tree's shape (`tree.rs`: a low fork and five spreading limbs, from photographs'
general habit, not a measured tree); the herd of seven with one kid; a goat full after six to eleven fruit (each its own); how long it
lies (8–12 s) and how often it spits (every 2–3 s); the fruit ripening a few a second, and a finger ripening a
handful at once (real fruit takes months); a shake bringing ripe fruit down; grass coming up within seconds
when the "bare ground" rule is off. The day's skies run in two minutes. Goats stand only out on the branches
against the sky, and never two where their shadows would run together; full, they lie on the bare earth in
front of the tree (lower on the screen is nearer).

## The look: Henri Rivière's shadow theatre at the Chat Noir

No early Moroccan animation has a documented technique: the University of Exeter's Moroccan cinema project
(https://moroccancinema.exeter.ac.uk/en/2017/06/animated-networks-in-morocco/) on Paula Callus's chapter
(*Animation in the Middle East*, 2017): "animation in Morocco does not exist within the same narrative" as the
country's cinema, with "a notable lack of academic documentation around this form"; its April 2018 posts name
Hamid Semlali's *L'oiseau de l'Atlas* (2002) as "a rare example of a local animation" and give no technique. We
looked for the Maghreb's first, Mohamed Aram's *La fête de l'arbre* (Algiers, 1963): Culture Custodian
(https://culturecustodian.com/ten-pioneering-african-animation-films/) says only that "Aram taught himself the
techniques of animation, trained his team, and built his own equipment" and that it "is made in black and
white", too little to follow the long way. So the style is a moving-picture technique from before film whose
process is documented: Rivière's.

Wikipedia, "Henri Rivière (painter)" (https://en.wikipedia.org/wiki/Henri_Rivi%C3%A8re_(painter)):
- "In 1886 Rivière created a form of shadow theatre at the Chat Noir under the name 'ombres chinoises'. He used
  back-lit zinc cut-out figures which appeared as silhouettes."
- After Phillip Dennis Cate and Mary Shaw, he "placed silhouettes of figures, animals, elements of landscapes,
  and so forth ... within a wooden framework at three distances from the screen"; "the closest created an
  absolutely black silhouette", "the next two created gradations of black to gray"; "Silhouettes could be moved
  across the screen on runners within the frame."
- "using enamelling and lighting to create extremely delicate effects of light and colour"; "From 1886 to 1896,
  Rivière created 43 shadow plays"; his most successful were *La Tentation de saint Antoine* (1887) and *La
  Marche à l'étoile* (1890).

Barbican, "Into the Night: Paris" (https://barbican.org.uk/s/intothenight-paris): "the productions were
animated by silhouettes of zinc figures"; "Light from an open flame was projected from backstage onto the
figures" "interlaid with hand-painted glass sheets, conjuring complex atmospheric effects"; an 1896 account of
"his polychrome ombres chinoises": "the deep warm blue of the heavens seemed to quiver with luminous spheres";
"Using sophisticated machinery and up to twelve technicians".

**As built.** Every figure is a zinc plate: a polygon filled flat, no inner detail, its outline the drawing
(`zinc.rs`). Goats are articulated as shadow figures were, a plate for body and neck, one for the head with its
horns and ears, two for each leg, pinned at hip and knee (`figure.rs`), and moved on their branches as on
runners. The plates ride three runners (`scene.rs`): nearest the screen and black, the trunk, limbs, thorny
twigs, goats and ground's edge; the crown's leaves a plate of their own, cut about the branches and riding with
them, shown dark green-black; on the middle runner, grey and softer, a rise of ground; on the far runner, palest and softest, Essaouira's ramparts and the far trees.
The farther a plate, the wider its soft edge, as a flame of some width throws a softer shadow from a plate
nearer to it. The sky and sea, and the bare red earth in front of the tree, are painted glass (`screen.wgsl`): horizontal brush strokes, the paint pooling,
a sun painted thick, and four glasses slid in as the day goes (afternoon, sunset, night with stars quivering,
dawn). The flame flickers and is brightest mid-screen. Invented: the leaves as their own plate, tinted
green (Rivière's sources say landscape elements rode the runners and that coloured light was used, not how a tree
was split or coloured); the earth painted on the glass; the fruit and the goats' eyes as windows of yellow-green gel cut in the zinc (coloured light is
attested, gel windows in figures are our reading); the cloth's faint weave.

## The sound

The Chat Noir's shows were live: the Barbican page, "Between 1887 and 1890, a young Erik Satie was the club's
pianist", and the shadow theatre's "medievalist aesthetics ... made their way into early compositions such as
the Ogives". Nothing fetched says what was played with any given play, so the music is ours, in the manner of
a cabaret pianist of 1890 vamping slow seventh chords in three (`music.rs`), never quoting a piece: G major 7
and D major 7 in the afternoon, E minor and C major 7 at sunset, A minor and F major 7 at night.

`sound.rs`: an upright piano made of struck partials, each note three strings a few cents apart (not tuned this
season), felt-hammer brightness that grows with the blow, the hammer's thump. The goats play it: a leap lands on
a note of the glass's scale, higher the higher in the tree; a bite is a soft staccato high up; a spat stone a
grace note; a finger's ripening a rolled chord; a sprouting stone a high soft note; a shake three low notes
with single leaves pattering, thinning as the tree comes to rest; a fallen fruit a soft thud on the earth. A goat's bleat is a voice from behind the screen (the
plays had voices; our bleat is a buzz through three mouth resonances, trembling about seven times a second, its
pitch sagging). It all goes through a small low room (four combs and two allpasses). Nothing is recorded or
borrowed.
