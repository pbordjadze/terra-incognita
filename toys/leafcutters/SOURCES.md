# Leafcutters: sources

What the toy rests on, what it invents, and where each comes from. No data file is bundled: every
piece of paper is cut in code at launch (`src/cut.rs`, `src/pattern.rs`, `src/puppet.rs`,
`src/scenery.rs`, `src/leaf.rs`), and the ants follow the rules in `src/colony.rs` and `src/flies.rs`.
The quotes below are from pages fetched while building it; where a page was refused, it says so.

## The place

- **La Selva Biological Station**, Sarapiquí, Costa Rica (the toy's door is at 10.43° N, 84.01° W).
  Hitchhiking was watched there: "We observed hitchhikers of *Atta cephalotes* in 14 nests at the La
  Selva Biological Station in Costa Rica" (Linksvayer, McCall, Jensen, Marshall, Miner & McKone 2002,
  "The Function of Hitchhiking Behavior in the Leaf-cutting Ant *Atta cephalotes*", *Biotropica* 34(1):
  93–100; the abstract as a search returned it).
- **Fallen branches as trail**: Farji-Brener's 2007 *Biotropica* study at La Selva found branches "in all
  the nests, and in the majority of the trunk trails examined (13/16)" (search summary). That is why the
  trail here runs up two fallen branches before it climbs the sapling.

## The ants

- **Castes**: minims, mediae and majors, drawn at three sizes (`puppet.rs`). The sizes are stage sizes,
  not measured head widths.
- **Hitchhikers**: "the 'hitchhiking' of small minim workers on leaf fragments carried by larger
  workers" was tested on *Atta colombica* on Barro Colorado Island, Panama, by Feener & Moss (1990,
  "Defense against parasites by hitchhikers in leaf-cutting ants: a quantitative assessment",
  *Behavioral Ecology and Sociobiology* 26: 17–29), with "strong support for the ant protection
  hypothesis". At La Selva, Linksvayer et al.: "Because the nests we observed were largely nocturnal,
  more than 90 percent of the hitchhiking occurred at night", while "phorid parasitoids are usually
  diurnal"; they conclude "parasitoid defense is an important function of hitchhiking but also that
  there are probably other functions when parasitoids are absent". The toy keeps minims riding all
  night, with fewer flies after dark. Riders are cut from a paler gold paper than the carriers so they
  show on the green; real minims are the same colour as their sisters.
- **The minim's guard**: a photo note by Richard Seaman (keyapa.com, *Atta cephalotes*: Hitchhiker) says
  minims defend "by rearing up and threatening intruders with their mandibles and raised forelegs"
  (paraphrased by the fetch tool, which would not quote the page whole). A rider rears when a fly dives.
- **Phorids**: "The phorids land on a preferred host ant and lay their eggs in specific regions of the
  head or abdomen"; one species' flies "jump onto the leaf fragment whilst it is being transported"; for
  *Apocephalus attophilus*, "it inserts the ovipositor into the ant's mouthparts, apparently in the basal
  region of the mandibles" ("Differential parasitism by four species of phorid flies when attacking three worker castes of
  the leaf-cutting ant *Atta laevigata*", fieldwork in Palmas, Tocantins, Brazil; PMC8099092). Those flies were studied on a different *Atta*; the toy's three flies and how a struck ant
  flails are drawn, not measured.
- **The cut and the call**: when cutting, "ants produce high-frequency vibrations with a specialized organ
  located on the gaster", "synchronized with movements of the mandibles" (Tautz, Roces & Hölldobler 1995,
  "Use of a sound-based vibratome by leaf-cutting ants", *Science* 267: 84–87; the abstract as a search
  returned it). That the squeak calls nestmates to the leaf is Roces & Hölldobler 1996 ("Use of
  stridulation in foraging leaf-cutting ants: mechanical support during cutting or short-range
  recruitment signal?", seen as a title only, not fetched). The odds a leaf calls others (`colony.rs`)
  are invented.
- **The cut's shape**: each ant cuts a piece by pivoting at the leaf's edge, so pieces come away as
  crescents taken from the margin; the bite is real paper removed from the leaf's tile (`leaf.rs`).
- **Trail scent**: "methyl 4-methylpyrrole-2-carboxylate" is the trail pheromone Tumlinson et al. (1971,
  *Nature*) identified in *Atta texana*, "the first isolation and identification of an ant trail
  pheromone" (search summary). That *A. cephalotes* answers to the same compound is assumed. How fast the
  scent fades (`FADE`, 150 s) and how lost ants cast about are invented. The pheromone is invisible; drawing it as a
  dotted thread of pale paper along the trail, so a wiped gap shows, is the toy's own device.
- **Load and speed**: Burd (2000) found "added load mass reduces walking speed in a roughly linear way";
  Lewis, Martin & Czaczkes (2008) found laden *A. cephalotes* slowest uphill (search summaries). Here a
  laden ant walks at two-thirds the empty one's pace.

## The style

- **The film**: *Pigsy Eats Watermelon* (猪八戒吃西瓜, Shanghai Animation Film Studio, 1958). Wikipedia: "Wan
  Guchan innovated a new paper-cut technique and this film was the first to utilize the method"; running
  time 20 minutes; music by Wu Yingju.
- **How it was made** (Baidu's English entry, *Zhu Bajie Eats Watermelon*): "Wan Guchan formed a paper-cut
  film experiment team in 1957"; "The experiment team built their own photography platform and employed
  stop-motion photography"; "The first test shoot failed because the characters lacked fixed positions,
  resulting in shaky movements"; "The team pre-marked the range, speed, force, and trajectory of the
  characters' movements"; "Wan Guchan and Xie Yougen experimented with various materials including
  plywood, aluminum sheets, cardboard" and "copper sheets, and different types of paper"; "primarily
  using decorative Color to pursue a rich national style". Sohu (跨星纪动画): the Pigsy figure alone went
  through "100多个" versions in "马粪纸、牛皮、驴皮、铜皮" (strawboard, cowhide, donkey hide, copper sheet);
  "就连摄影台也是摄制组自己用木头做的" (even the camera stand was built of wood by the crew); the form
  grew from "皮影戏和民间剪纸" (shadow puppets and folk paper-cutting).
- **The stand's layers** (acas.world, "Spatial Realism and Its Refusal", 2026): "placing jointed paper
  puppets flat on an animation stand amid separately produced scenic layers"; "foreground layers
  typically carved and pasted onto glass"; rear sheets "spray-painted"; "jointed paper puppets
  manipulated separately in an intermediate layer"; and "Unlike pliable paper, cardboard's rigidity
  imposes specific constraints". Jin Xi: "The characters can only move laterally across a single flat
  plane". That is the toy's stage: a sprayed back sheet, cut scenery on a set layer, the puppets in the
  middle, a glass layer of cut leaves in front, every layer casting its shadow on the one behind.
- **Joints** (Animation Obsessive, "Magic Paper", quoting Pu Yong): medical rubber tape cut "into small
  granules using scissors", placed "between two sheets of paper", so "Right in the middle, the paper will
  be able to move". The toy's joints are drawn as small pins.
- **As built**: every figure is cut once from a sheet, with scissor snips (straight cuts, a little
  wobble), sawtooth edges and crescent motifs (the folk 月牙纹), holes cut through (镂空), its colour
  flat with a fibre texture and a lifted shadow. The puppets are only re-laid twelve times a second, and
  each time a little off, as by hand; the print adds grain and flicker.
- **What is invented**: the frame rate (shooting on twos, twelve a second, is assumed, not sourced); the
  palette (lightened jades, vermilion and cream, chosen, not sampled from the film); the brief's
  "front-lit with translucent colour" is not supported by anything fetched (the figures were cardboard,
  hide or metal, and no page describes the lighting), so the paper here is opaque and lit from the front.
  Ants, flies and a rainforest are not in the film.

## The sound

- *Zhu Bajie Eats Watermelon*, Baidu: "The film's score adopts the style of traditional Chinese opera" and
  "The various sound effects in the short film are also produced using traditional Chinese opera
  percussion instruments". The toy does the same: every event is a percussion stroke.
- The instruments: the bangu "creates a sharp dry sound essential to the aesthetics of Chinese opera" and
  "The bangu player is the director or conductor of the orchestra"; with the paiban clappers "the two
  instruments are referred to collectively as guban" (Wikipedia, Bangu). The small gong's pitch "rises
  suddenly, providing a distinctive contrast to the descending pitch that is characteristic of the daluo"
  (Grinnell's instrument catalogue, as a search returned it; the page itself refused the fetch).
- **As built** (`sound.rs`, all synthesized): a woodblock for each mandible stroke, kept on an eighth-note
  beat; the clapper for each bite; the small gong, pitch rising, when a leaf lands; the cymbal crash when a
  finger wipes the trail and a drum roll while ants are lost; a rising gong when the trail is found
  again; a short suona phrase when a leaf is gone; the bangu, dry or open, when a fly is driven off or
  strikes; the flies' whine; the feet's ticks. All of it through a mono optical-track band (about 90 Hz
  to 6 kHz) with hiss and crackle. The tempo, the pitches and the mapping of events to instruments are
  invented.

## Compressed and slowed

- **Time**: a day runs eight minutes (`DAY_S`), from 13:00, through dusk to a moonlit night.
- **Speed**: ants walk 46 points a second empty and 31 laden, slower than life (a forager covers several
  body lengths a second), so the cutting and the riders can be watched.
- **Plant**: the sapling the ants cut and the forest around it are generic; no species is named.

## Museum card

`fn museum` in `src/lib.rs`. Every link fetched November 30, 2026, and resolving (200).

- **Look**: https://chinesefilmclassics.org/pigsy-eats-a-watermelon-1958/ (the page ?p=6245 redirects
  there) — "Pigsy Eats a Watermelon 豬八戒吃西瓜 (1958)", the film itself, 21 minutes with sound, "Chinese
  paper cutting and stop-motion animation", with "English subtitles translated by Christopher Rea". Host:
  Chinese Film Classics, a University of British Columbia project (Christopher Rea). The label's "first"
  and the team's own stand are Wikipedia's and Baidu's (› The style).
- **Sound**: https://compmusic.upf.edu/examples-percussion-bo — "Percussion in Beijing Opera: Examples",
  CompMusic, the Music Technology Group of Universitat Pompeu Fabra, Barcelona: "audio examples for the
  different percussion instruments used in Beijing Opera"; "The four main percussion instrument classes
  used in Beijing Opera are: Bangu (Ban+danpigu): clapper-drum, Naobo (Qibo+Danao): Cymbals, Daluo: Big
  gong, Xiaoluo: Small gong"; "Bangu or the clapper-drum is the main percussion instrument in Beijing
  Opera"; with a percussion pattern of all four. Host: a university. That the film's sound effects are
  "produced using traditional Chinese opera percussion instruments" is Baidu's (› The sound). Grinnell's
  jingju ensemble page (omeka-s.grinnell.edu) refused the fetch (403).
- **Real**: https://www.mcgill.ca/oss/article/did-you-know/did-you-know-leafcutter-ants-are-farmers-who-grow-fungi
  — McGill University's Office for Science and Society, "Leafcutter Ants are Farmers Who Grow Fungi":
  "leafcutter ants don’t eat the leaves that they harvest"; "They cultivate their fungal gardens by
  providing them with freshly cut leaves"; "Smaller adults often hitchhike on leaves being carried back to
  the nest to opportunistically feed on the sap, as well as protect the carrier from flies". Host: a
  university. (Before: the Commons video,
  https://commons.wikimedia.org/wiki/File:%22Autoroute%22_Atta_cephalotes.webm, filmed at Arenal, not La
  Selva. Smithsonian pages, stri.si.edu and biogenomics.si.edu, answered 403.)
- **Place**: https://www.visitcostarica.com/blog/la-selva-biological-station — Visit Costa Rica, the
  country's official tourism site: "Located 3 km to the south of the main town of Sarapiquí, Puerto Viejo";
  "borders Braulio Carrillo National Park"; "its bird tour, which begins around 5:45 a.m. and the night
  tour"; "The station also has accommodations and a restaurant"; the property "transferred to the
  Organization for Tropical Studies (OET)" in 1968. Host: the Costa Rica Tourism Board. OTS's own site
  (tropicalstudies.org) is, as it says, "a temporary version" with no La Selva page.

## Refused or not found

antwiki.org (403), Britannica's *Jingxi* (403), the BBC world music jingju chapter (403), the Paper's
article on the Wan brothers (403), zhihu (403), china.org.cn's *Paper-cut Animated Films* (503), Baidu's
Chinese 剪纸片 entry (empty). No source fetched gives laden *A. cephalotes* speeds in cm/s, the lighting
of the 1958 stand, or the frame rate it was shot at.
