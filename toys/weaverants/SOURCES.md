# Weaver Ants: sources

Every fact below was read on the page linked beside it (fetched December 28–29, 2026); quotations are the
page's words. What is invented is said so at the end of each part.

## The ants

- **Chains.** Bochynek & Robson 2014, "Physical and Social Constraints on Pulling Chain Formation in the
  Nest-Weaving Ant *Oecophylla smaragdina*", *PLoS ONE* 9(4): e95112
  ([PMC3997362](https://pmc.ncbi.nlm.nih.gov/articles/PMC3997362/)): "Nests are constructed by pulling leaves
  together and gluing them in place with larval silk"; where a gap is too wide for one ant, chains form by
  "additional individuals grasping the gaster of the ant in front of them"; "Additional individuals are more
  likely to join an existing biting individual or pulling group"; "Additional workers subsequently join these
  individuals to form chains"; "Once a sufficient number of individuals are involved in chains at a particular
  site", the leaf moves. Their ants came from the James Cook University campus at Townsville, Queensland.
- **Stronger together.** The Max Planck Society's page on Stewardson, Carlesso, Labonte & Reid, "Superefficient
  teamwork in weaver ants", *Current Biology* 2025
  ([Max Planck Society, "Ants crack the secret to perfect teamwork"](https://www.mpg.de/25235848/ants-crack-the-secret-to-perfect-teamwork)): "As the team grows, each ant pulls more force,
  not less"; "some actively pull while others act like anchors to store that pulling force" (the force
  ratchet). Smithsonian, after *New Scientist*
  ([smithsonianmag.com](https://www.smithsonianmag.com/smart-news/weaver-ants-use-teamwork-to-become-superefficient-building-complex-nests-from-leaves-with-extra-pulling-power-180987186/)):
  "Each ant could pull almost 60 times its body weight on average"; "in a group of 15, an individual could pull
  more than 100 times its body weight"; "a single, long chain of ants performed better than multiple shorter
  ones". The DOI, 10.1016/j.cub.2025.07.038, is on the Max Planck page; the volume and pages
  (35(17): 4270–4275) are from a search result, not a fetched page.
- **The species.** [Wikipedia, *Oecophylla smaragdina*](https://en.wikipedia.org/wiki/Oecophylla_smaragdina):
  "common names include Asian weaver ant, weaver ant, green ant, green tree ant"; "Workers and major workers are
  mostly coloured orange"; "Nests are constructed during the night"; colonies of up to half a million; the range
  runs "to Northern Territory and Queensland in Australia"; "They do not sting, but have a painful bite".
- **Where they live in a rainforest.** A north Queensland rainforest gardener's notes
  ([Bunyip Co., 2012](https://bunyipco.blogspot.com/2012/09/green-tree-ants.html)): "We seldom see GTA's in the
  rainforest because they are ants of the 'edge' or of disturbed or open areas"; "You can usually find them on
  the vegetation of recently cleared areas or under power-lines". So the place card sends you to the forest's
  edges. A photo library's caption of a nest "on the Daintree River" came up in a search; its page was empty
  when fetched, so the toy rests on the range and the edge habit, not on that caption.

**Invented or our reading.** The numbers of the pull: how many ants a gap needs (one per ant length), the
leaf's spring growing as it closes, the team bonus (`team(n) = 2 − 1/n`, after "each ant pulls more force, not
less"), the hold at 60% that stands for the anchors' ratchet, the colony's recruits arriving after four
seconds stuck (after "more likely to join an existing … pulling group"), and seven seconds of spinning. The
larva-carriers walking the seam are drawn from the papers' account of larval silk, not from a film of it. Rain
ending a nest's work is ours; real nests are built at night, which the toy does not show.

## The place

- **The Daintree.** [Wikipedia, Daintree Rainforest](https://en.wikipedia.org/wiki/Daintree_Rainforest): about
  105 km north of Cairns, about 1,200 km²; part of the Wet Tropics of Queensland, World Heritage since 1988; the
  Eastern Kuku Yalanji people were handed ownership of the Daintree National Park on 29 September 2021; "many
  walking tracks". `PLACE` is (145.42° E, 16.17° S).

**Invented.** The forest sketched on the board (trunks, lianas, fan palms) is a generic lowland rainforest, not
a drawing of a particular place.

## The style: Harry Julius, *Cartoons of the Moment* (Sydney, 1915–16)

- **What he made.** [Lambiek Comiclopedia, Harry Julius](https://www.lambiek.net/artists/j/julius_harry.htm):
  "In the period 1915-1916, his 'Cartoons of the Moment' segments appeared on a weekly basis in the First World
  War editions of the Australasian Gazette newsreel"; as a boy he gave "projected lightning sketch
  performances"; on film he was "making his drawing 'live' on chalkboard"; a "pioneer in cut-out animation", he
  patented a cut-out method in Australia in 1918 and used cotton wool for smoke; he worked on *Mutt and Jeff* for
  Raoul Barré in 1916; for his later Cartoon Filmads, clients "had to film in black-and-white and color each
  frame of each print of the film by hand".
- **The film.** [ACMI, Collected Cartoons of the Moment by Harry Julius](https://www.acmi.net.au/works/118318--collected-cartoons-of-the-moment-by-harry-julius-nfsa-compilation/):
  "c. 1915-c. 1916", "Black and White", "Silent"; "He was the first artist in Australia to animate cartoons for
  films"; "Julius's drawn animation regularly includes the appearance of animals representing the major war
  countries".
- From search snippets only (the NFSA's pages refused the fetch): "Paper cut-outs – white figures on a dark
  background", and "the hand of the artist … draws in the details". The look follows them, but the museum card
  says only what the fetched pages do: chalk drawn live for *Cartoons of the Moment*, cut-outs and hand-coloured
  prints at his later studio.

**How the toy follows the process.** Each exposure is made as his were, at 16 a second
(`camera.rs`): the board is dark slate with duster sweeps; the forest and the rain cloud are chalk strokes
drawn in order, a stick moving along them (`chalk.rs`, `paper.wgsl`); the ants and leaves are cards cut by
scissors with a soft shadow under each, jointed and moved a little between exposures (`stand.rs`, `ant.rs`);
the frame is then printed through a positive's curve with grain, weave, dust and a rare scratch
(`print.wgsl`), and coloured by hand: a separate sheet of washes, each with a dried rim and slightly out of
register from frame to frame, multiplied over the print (`dye.rs`, `dye.wgsl`). The silk, the rain, the
players' number tags and the larvae are left uncoloured, as a colourist's brush goes round them.

**Invented or our reading.** Colouring by hand is from his Filmads' practice, not attested for *Cartoons of the
Moment*, which was black and white. The orange of the ants, the leaf greens, and the white card tags with inked
numbers are ours.

## The sound

- **What played with such films.** [National Library of Australia, State Theatre Collection](https://www.library.gov.au/research/guides-and-resources/guides-selected-collections/state-theatre-collection):
  Union Theatres and Australasian Films (the *Gazette*'s makers), at Film House, Pitt Street, kept "a library
  of piano and orchestral music to accompany silent films", lent to their cinemas from about 1915 to 1930:
  overtures, serenades, marches, medleys, waltzes, fox trots, barcarolles.

**How the toy follows it.** On the big screen, a picture-palace pianist plays live from what happens
(`music.rs`): an oom-pah-pah waltz in G, eight chords that climb as the seam closes; a run each time the leaf
gives; the agitato (a diminished seventh's tremolo) while a chain slips; a cadence when the seam shuts, another
when the silk is done; the colony on a bowed cello. The theatre's effects are a rain machine (dried peas on a
drum) and a thunder sheet (`sound.rs`). On each phone, its ant is one desk of the band: violins for odd
numbers, violas for even, bowed harder as you pull. Alone, the screen plays the upper desks too.

**Invented.** The music itself (no score from the collection is quoted or copied), the instruments' models
(struck partials, a bowed saw through body resonances) and the effects' recipes.
