# Strokkur: sources

Strokkur (a working title) is the fountain geyser in the Geysir field, Haukadalur, south-west Iceland, at a
winter dusk, made the way Noburō Ōfuji made his colour-cellophane shadow films. No data is loaded: every
piece is cut in code. Each quotation below was read on the page named, on November 30, 2026.

## The geyser

**Eibl, Karmacharya, Shevchenko, Walter and Hersir, "Video camera and seismic monitoring of water bulge
explosion at Strokkur Geyser, Iceland", *Volcanica* 7(1), 229–245 (2024), doi:10.30909/vol.07.01.229245**
(fetched as the journal's PDF).

- The pool and pipe: "Strokkur hosts a water-filled pool on the surface with a diameter of 7–8 m." "The
  shallow conduit is nearly circular with a diameter of 2 m near the surface, becomes more elliptical at a
  depth of ∼12 m, and narrows further at a depth of ∼20 m." The rim "reaches a maximum width of 3.1 m".
  Built: a pool 7.5 m across (`water::POOL_R`), a mouth 2 m across with a sintered lip.
- The cycle: "During stage (i), an eruption ejects a fountain of water into the air. During stage (ii),
  water refills the conduit. During stage (iii) the bubble accumulates in a reservoir at about 23.7±4.4 m
  depth 13 to 23 m west of the conduit, and during stage (iv) regular bubble collapses occur at shallow
  depth in the conduit". Built: `geyser::Stage` Jet → Refill → Trap → Collapses → Bulge.
- The bulge: "As the bubble rises in the conduit, it pushes up the water surface above the conduit. Most of
  the water surface in the pool remains flat. This bulge initially appears blue (Figure 2B), grows in
  height, and turns white as steam arrives from depths and water evaporates into steam." "When the
  surface of the water bulge finally bursts at one point, it breaks at several other points within a
  fraction of a second". Its length: "the 0.74±0.27 s-long bulge stage". Its size: "We measure the base
  (3.4 m) and height (ℎ) (0.7 m) of the bulge". Its rise: "The bulge rising velocity increases faster than
  exponentially." Built: a dome on a 3–3.4 m base, blue, whitening over its last quarter, lasting
  0.74 ± 0.27 s; larger domes make higher jets ("we conclude that larger bulges lead to larger jet heights").
- The jet: "The water rises from the bulge to the maximum jet height in an average of 2.8 s." "The jet
  reaches an average height of 21.4±10.2 m with a minimum height of 5.5 m and a maximum height of 42.8 m".
  "The water rises with a maximum average velocity of 14.0±7.5 m s−1". Built: heights 5–46 m, most near
  20 (the unit test holds the mean between 12 and 32 m), water thrown up at √(2gH).
- Its rhythm: "single to sextuple eruptions occur, consisting of one to six fountains with an average
  spacing of 16.1 s"; "As the number of fountains increases, the waiting time between eruptions increases
  linearly from 3.7±0.9 to 16.4 min". Built: some doubles and triples.
- History, and the stone and the soap: "The activity of Strokkur began to decline after 1830, when people
  threw stones and turf into the pool to provoke an eruption—these eruptions were described as being only
  20 m high and very muddy". "Short reactivations by adding soap to the system had no long term effect on
  the geysers [Rinehart 1968]." "A 39.4 m-deep well was drilled in Strokkur in July 1963 to clean the pipe
  and the geyser has been active since then".

**Eibl et al., "Eruptive Cycle and Bubble Trap of Strokkur Geyser, Iceland", EGU General Assembly 2021,
EGU21-5089** (abstract page): "We imaged a bubble trap at 23.7+-4.4 m depth, 13 to 23 m west of the
conduit." The cycle's phases as above.

**Karmacharya, Eibl et al., "Water Fountain Speed and Height at Strokkur Geyser, Iceland, derived from Video
Camera Data", EGU22-11325** (presentation PDF): "A water bulge forms before the eruption starts"; "The bulge
reaches a mean height of 0.50 m at a speed of 2.29 m/s"; "The bulge forms in 0.5 to 1.3 seconds";
"Fountains reach up to 40 m height".

**Wikipedia, "Strokkur"**: "It typically erupts every 6–10 minutes. Its usual height is 15–20 metres
(49–66 ft), although it can sometimes erupt up to 40 metres (130 ft) high." **Wikipedia, "Geysir"**: "In
1981, the ditch was cleared again and eruptions could be stimulated, on special occasions, by the addition
of soap." (Of Strokkur's neighbour, the Great Geysir, about 130 m away.)

**Physics (textbook, not fetched):** the boiling point under pressure by the Clausius-Clapeyron relation
with water's latent heat (40.66 kJ/mol), 100 °C at 101.325 kPa (`geyser::boils_at`; about 136 °C 24 m
down). Water is blue because it absorbs red light weakly but over metres; stacked blue-green cellophane
does the same sum, so the pool's sheets deepen toward the pipe.

### What is invented or changed

- **Time.** The jet runs in real time (up in about 2–3 s); the bulge is drawn slowed, about 1.4 s
  (measured 0.74±0.27 s), so it is seen. The waiting is cut from minutes to about 17 s (refill 3.5 s, trap
  2.5 s, then a bubble collapse every 1.1–1.9 s), so the toy keeps the cycle's order and rhythm but not its
  length. It opens on the dome already lifting, the burst about a second in, and a second fountain after
  it (Strokkur's doubles are real; that the first is a double is chosen).
- **The pipe as numbers.** 24 one-metre cells of temperature, mixing up and down; each collapse puts
  about 1.5 °C into the water round 6 m down; the fountain's height comes from how much heat the top 16 m
  held past the surface's boiling point. The shapes of these are chosen to give the measured cycle, not
  measured themselves.
- **Soap.** Soap was really used (above), at the Great Geysir and briefly at Strokkur. How it works here:
  soap froths the top of the pipe and froth weighs much less than water, so the water below is pressed as
  if up to 3 m of water were gone (it boils cooler), and the froth sets the next bubble going. This is the
  usual explanation of the soap trick, written down here without a fetched source for it; how strong it
  is (3 m, fading over 20 s) is chosen.
- **The dome** is drawn 3.6 times as high and a little wider than measured, and rises less steeply than
  the measured "faster than exponentially", so a phone's glass shows it.
- **Without "Deeper water boils hotter"** the pipe can store no heat past the surface's boiling point, so
  it boils as it heats: the pool churns, steams and now and then spits a few metres, like a boiling spring.
  The spits are drawn, not measured.
- **Warm air (the switch).** With "Cold air clouds the steam" off, no cloud is laid and the spray stays
  clear drops. In truth warm dry air shrinks the plume rather than removing it.
- **The runoff.** The orange-brown channels from the pool toward the rope are its warm runoff, coloured
  by heat-loving bacterial mats, as the Geysir field's runoff is; where they run is drawn, not surveyed.
- **The spray.** Nearly half of it flashes to steam at the top of its flight; how much is chosen so the
  falling water reads as water.
- **The place.** Looking north from the slope south of the pool toward Laugarfjall's dome; the low ridge
  east, the far springs' wisps and the people at the rope are drawn, not surveyed.

## The style: Noburō Ōfuji's colour cellophane (Kujira, 1952; Yūreisen, 1956)

**National Film Archive of Japan, "Japanese Animated Film Classics", Ōfuji Memorial Hall, chapter 3,
"戦後期“色彩セロファン影絵“発明"** (animation.filmarchives.jp/oofuji2_02.html), quoting Ōfuji himself,
"影繪映画三十年" (*Geijutsu Shinchō*, July 1956):
「まず始めに考えたのはガラス絵である。しかしガラスは切ったり張ったりは出来ない、そこで次に色彩セルロイドに目をつけた、
が、これは費用がかかり過ぎる。（…）デパート等での買物に色彩セロハンに包まれてくるのをみた、これだ、と私は思った。
セロハンなら値段も安いし、切ったり張ったりも自由である。」 ("First I thought of painting on glass. But glass
can't be cut and pasted; next I looked at coloured celluloid, but it cost too much … then I saw purchases at
a department store come wrapped in coloured cellophane, and thought: this is it. Cellophane is cheap and can
be cut and pasted freely.") The same chapter: the German shadow films that struck him when young
(『カリフの鶴』, 『アクメッド王子の冒険』) led him to add colour to the shadow film, and after study he chose
coloured cellophane.

**Ghibli Museum, "大藤信郎アニメーションの海外映画祭への発信及び現地評価に関する調査研究" (research report,
H25)** (PDF), transcribing Ōfuji's own technical sheet sent to Cannes for *Kujira*:
「この映画は，すばらしい配色で彩色したステンドグラスのインスピレーションに基づいていました。しかしながら，ガラスを切って施すことは
出来ないので，私は色，つや，透明さといった点に関して彩色されたステンドグラスに最も近いカラーセロファンを使うことを考えました。
そして，過度の透明さを避けて，半透明の効果を確かにして使うためにパラフィン紙をいくつかの同じ類のもので重ねてカットしました。
このカラーランタン映画の手法に関して，（…）私は 1 秒間に 24 コマを用意しました，そしてそれを各々1 つずつフィルムに録っていったのです。」
("This film was inspired by stained glass … I used colour cellophane, the closest to stained glass in
colour, gloss and transparency. To avoid too much transparency and make sure of a translucent effect, I
layered paraffin paper with several of the same and cut them together. … I prepared 24 frames for each
second and recorded them on film one by one.") The festival's own sheet: Ōfuji made the film 「セロファン紙を
透かし照らしながら 1 コマずつ（1 秒間に 24 コマ）撮影した」 (shooting the cellophane lit through, frame by
frame, 24 a second). The same report quotes a 1957 French account of *Yūreisen*: 「下から照明を照らされ重ね
られた薄いガラス板の上で」 (on stacked thin glass plates lit from below), and Ōfuji's 1956 account of his
earlier *chiyogami* films: the cut pieces 「奥行きを感じさせるため，重ねられた数枚のガラス板の間に挟みます」
(sandwiched between several stacked glass plates to give depth). The credits on the sheet: 音楽 塚原哲夫
(music, Tsukahara Tetsuo), サクラカラーフィルム (Sakura Color film).

**Japan Association of Audio-visual Producers, "大藤信郎『くじら』『幽霊船』デジタル復元について"**
(eibunren.or.jp/?page_id=3544), on restoring the films: 「海の波は，何枚もセロファンを重ね，微妙な波のグラデーションを
醸し出しており，クリアな色でもなく，当時の発色は渋い雰囲気があった。」 ("The sea's waves layer many sheets of
cellophane to make a subtle gradation; the colours were not clear ones, the film's colour of the time had a
muted, astringent feel.") And: 「撮影当時の光のばらつきをどこまでとるかは，一つの検討課題であった。」 ("How much of the
unevenness of the light at the time of shooting to take out was one question we had to weigh.")

**Il Cinema Ritrovato, "Yureisen"** (ilcinemaritrovato.it/en/film/yureisen/): "With Whale, Ofuji remade his
own 1927 film … He used shadow puppets and colour cellophane to create a film which was screened at Cannes
in 1953". "These two postwar shorts, filmed respectively in the domestic Fujicolor and Konicolor processes".
**"Noburo Ofuji's Whale (1952)"** (a review reposted at nextanimemanga.blogspot.com/2011/12/): "he remade the film in the
early 1950s using not only shadow puppets (silhouettes) but also cutouts of transparent coloured cellophane
… The cutouts were assembled on a multi-plane animation table. The backlighting of the animation table used
in combination with the transparent cellophane allowed Ofuji to create highly complex layering of forms."
"the ghostly layering of transparent waves and clouds". Of the soundtrack: "opens with foreboding music",
"the creak of a mast", "geisha entertain the men with music and dancing", "a series of loud cracks", "the
crescendoing orchestra of the soundtrack".

### As built (`table.rs`, `table.wgsl`, `cut.rs`)

- **The table:** a lamp under glass. Every piece multiplies what light it lets through into the table
  (stacked cellophane multiplies: two blues a deeper blue, blue on amber green), so colour comes only from
  layering, as on Ōfuji's table. The lamp is uneven and flickers a little frame to frame (the light's
  unevenness the restorers weighed).
- **Three materials:** coloured cellophane (clear colour, a fine crinkle, a few straight creases, a dark
  line at each cut edge where the cut bends the light); paraffin paper (milky: it scatters the light from
  all round under it, so steam, spray and suds glow; Ōfuji layered it with his cellophane for
  translucence). The fountain is cellophane first (pale blue, a deeper core, violet on its shadow side) with
  paraffin only where it breaks into spray; its drops are chips of thin paraffin, since a hundred chips of
  cellophane stacked would darken it to slate; black card (the shadow puppets: people, the rope, its posts), on the plate nearest the
  lens, so a little soft, and stopping even the paraffin's glow.
- **Cutting:** every outline is a run of short straight scissor cuts. Sheets under the pool have the pool
  cut out of them, so its water is blue on bare light.
- **Animation:** 24 frames a second of the reader's time. A piece that moves keeps its cut and is moved
  (steam drifts, puppets' joints turn); a shape that grows is replaced by a new cut (each steam puff every
  third of a second, the dome and the fountain every frame), as cut-out animation must.
- **The camera:** the 1952 colour stock: a soft shoulder, colour muted ("渋い"), warm shadows, grain fresh
  each frame, the gate's weave, halation round the brightest light, darker corners.
- **Invented:** the palette (a winter dusk; Ōfuji's films are sea and night), the exact crinkle and crease
  patterns, the scatter model of paraffin, and the stock's curve (no measured response of Sakura Color was
  found).

### The sound (`sound.rs`, `instruments.rs`)

A Japanese short of 1952 carried one optical track, mono. Built: the mix band-limited to roughly 90 Hz –
5.5 kHz, softly saturated, with hiss, an occasional crackle, a faint 96 Hz (24 frames × 4 perforations)
and a slow wow. On it, in place of the orchestra and effects the Kujira soundtrack is described with:
a big drum (odaiko) struck soft for each bubble collapsing in the pipe (deeper collapse, lower drum), its
wooden rim for the trap's knocks far down, a drum roll quickening and the noh flute's shriek (hishigi)
climbing while the pool bulges, the clappers' double crack (hyōshigi) and a gong (dora) at the burst, a
water roar while the fountain stands, a studio wind machine (canvas over a turning slatted drum) for the
steam, bubbles plopping, and, when a finger throws soap, a shamisen plucked at once (its buzzing bridge,
the sawari, built in), its note from where the finger is, in the miyako-bushi scale. A held finger slows
the projector, and everything drops in pitch. All drums, gong and clappers are their modes (struck-body
synthesis); the shamisen a plucked string. **Invented:** which instrument answers which event; Kujira's
actual score (Tsukahara Tetsuo's) was not heard.

## Corrections to the brief

- The brief's first style (Witold Giersz) was reassigned to another batch; this toy's style is Ōfuji's.
- Strokkur "every 5–10 min": the Volcanica paper gives 3.7 ± 0.9 min after single eruptions, up to 16 min
  after sextuples; Wikipedia's "every 6–10 minutes" is the common figure.
- "A flash at depth empties the column": closer to the measurements, steam from a bubble trap about 24 m
  down rises into the pipe and collapses in its cooler water, heating it; the eruption starts when a bubble
  reaches the surface uncollapsed, pushes up the bulge, and the water above flashes as it is unpressed.

## The museum card (ready for `fn museum`, once the kit has `info::Exhibit`)

Both links fetched on November 30, 2026 and checked to be what they say, on the original's own hosts:

- **Look:** *Kujira* (1952) and *Yūreisen* (1956), Noburō Ōfuji, Tokyo: "Coloured cellophane cut and layered
  on a glass table lit from below, shot a frame at a time." See it: the National Film Archive of Japan's
  Ōfuji Memorial Room, its colour-cellophane shadow-film room (stills, press sheets, scripts):
  https://animation.filmarchives.jp/oofuji2_02.html (the films themselves are not streamed there).
- **Real:** "Video camera and seismic monitoring of water bulge explosion at Strokkur Geyser, Iceland",
  Eibl, Karmacharya, Shevchenko, Walter and Hersir, *Volcanica*, 2024: "A bubble that reaches the surface
  uncollapsed lifts the pool into a blue dome, and the water above it flashes to steam." Read it:
  https://www.jvolcanica.org/ojs/index.php/volcanica/article/view/234 (where doi:10.30909/vol.07.01.229245
  resolves).
