# Sky Lanterns: sources

A working title; the name is the owner's. Pingxi (Shifen, New Taipei, Taiwan) on the night of the Lantern
Festival, shown as an Edo *utsushi-e* magic-lantern show. Every page below was fetched on November 30, 2026
and is quoted from what came back. What the toy invents is said at the end.

## The lanterns' arithmetic (`src/sky.rs`)

**M. J. Schuurman and D. I. Gransden, "Sky Lantern Safety Flight Profile for Risk Assessment", AIAA Balloon
Systems Conference 2017 (AIAA 2017-3289), TU Delft accepted manuscript**
(repository.tudelft.nl, File_b7cf8f82-8735-4a86-acdd-2c99d78d77ee). The model the toy runs is theirs:

- the lift: "𝐿 = (𝜌∞ − 𝜌𝑖 )𝑔𝑉", with the outside air from the ideal gas law and the troposphere's lapse rate
  ("lapse rate of air = 6.5×10-3 K/m"), and "𝐿 − 𝑊 − 𝐷 = 𝑚𝑡𝑜𝑡 𝑎𝑎𝑠𝑐𝑒𝑛𝑡";
- the drag: "To model the drag, a value of 𝑐𝐷 = 0.3 is adopted", on "the radius of a sphere with an
  equivalent volume of the sky lantern";
- the fuel: "approximately 30% of the weight is the fuel cell. However, the sky lantern mass changes due to
  fuel burning";
- how long: "The current experimental research recorded burn times of 100 – 330 s, which can cause flight
  times of 200 – 600 s";
- how high: regulators "consider the achievable height to be on the order of only a few hundred meters";
- holding: "the government does stipulate the sky lantern should be held before launch for at most two
  minutes";
- what can go wrong: "the crown of the sky lantern caught fire and it opened up, releasing smoke and hot air,
  causing the sky lantern's upward force to suddenly drop to zero" (one of their 38).

**周鑑恆, 〈閒話天燈〉, 科學教育月刊 392 (National Taiwan Normal University, September 2016)** (the PDF at
sec.ntnu.edu.tw): the same balance for a Taiwanese lantern, "如 果 天 燈 外 的 空 氣 溫 度 Tout =300K ，天 燈 內
空 氣 的 溫 度 Tin =370K" giving inside air of "1.01 公 斤 /立 方 公 尺", "天 燈 內 空 氣 密 度 明 顯 減 少 約 25 %";
lanterns "尺寸高度在一兩公尺"; "天 燈 紙 的 導 熱 係 數 不 高，但 很 薄，會很快的散熱" (the paper is a poor
conductor but thin, so it loses heat quickly: the toy's paper-leak rule).

**Pingxi's own lanterns: 〈天燈違法挨罰4萬！「平溪天燈」重點規定一次看〉, UDN 旅遊, 2025-08-23**
(travel.udn.com/travel/story/7323/8957687): "規格限制：底徑60至70公分、高度130至140公分、重量不得超過300
公克。" and "燃料規定：須使用煤油與黃豆油混合油，或同等安全燃料。" The legal launch ground is "「十分遊客中心至
師功橋」之間，沿著基隆河流域兩百公尺內的區域". The toy's lantern is 1.35 m tall on a 65 cm ring, about 135 g
(paper about 14 g/m², bamboo and wire 24 g, 45 g of fuel: a third, as Delft found), 0.6 m³.

The wind: a search excerpt of The News Lens (thenewslens.com/article/160823, which refused our fetch) gives
Pingxi's average wind as 4 m/s and a standard lantern's travel as about 2 km; the toy's wind aloft is 4 m/s
and its lanterns go 1.7–1.9 km (`cargo run --release -p lanterns --example flight`). Treat both as unverified.

## The show (`src/troupe.rs`, `src/glass.rs`, `src/slides.rs`, `src/valley.rs`, `src/show.rs`)

**Karl D. D. Willis, "A pre-history of handheld projector-based interaction", Personal and Ubiquitous
Computing (2011)** (karlddwillis.com/media/files/PersUbiComp2011.pdf):

- the furo: "In the early 1800s, the magic lantern was adapted in Japan from a metal case to a wooden form
  factor known as a furo"; "The Japanese cedar or Paulowina used to construct the furo made the device
  incredibly light and insulated the heat from the oil lamp inside. This allowed the performer to grasp the
  device directly with their hands and move it in both subtle and exaggerated ways";
- the slides: "Slides were created by painting directly onto glass"; "Slides were typically painted on a
  black background for use as foreground images, meaning the performer could freely move the device without
  drawing attention to the rectangular projection frame"; "Each slide holder had between 3 and 5 slides
  positioned side by side in sequence. The performer switched between slides by physically moving the slides
  back and forward";
- the troupe: "Behind the screen were as many as five projectionists who each manipulated a furo to create
  one part of the overall image"; "The furo could be placed on stands to project static imagery"; "The
  musicians would play the shamisen";
- the techniques: "Scaling the image by moving the device toward and away from the screen"; "Flickering the
  image by waving a hand in front of the lens"; "Fading the image in and out by lowering fabric over the
  lens"; "Occluding parts of the image with black slide patterns to animate movement. This was achieved by
  pushing/pulling the entire black patterned slide or one segment of it."

**結城座, 〈江戸写し絵〉** (youkiza.jp/archives/2608):

- "約27cm×15cm×20cmの桐の木の箱に長さ20cm位まで伸びるレンズを取り付け" (a paulownia box with a lens that
  draws out to about 20 cm);
- "「種板」と呼ばれる木の枠に組み込まれた極薄のガラスに手書された絵を美濃紙のスクリーン等に写し出します"
  (hand-painted ultra-thin glass, thrown on a screen of Mino paper);
- "光源は電気のない時代には油皿に灯芯をまとめて使用したり" (an oil dish with bundled wicks);
- "「風呂」をもった何人かの遣い手がスクリーンの背後を前後左右に動き回り、それによって映像は大きくなったり、
  瞬時に遠ざかったりします";
- Edogawa Ranpo's memory (1937), quoted there: "映写幕の真黒な中へ赤青黄と、丁度ネオン・サインのような
  ドキドキした原色の、おいしそうな色彩を施した幻灯絵の人物が、ヒョコヒョコと現れて" (figures in red, blue
  and yellow, primary colours like neon signs, bobbing out of the pitch-black screen); and of the sound, the
  fire-watchman's "拍子木をカチンカチンと打ち鳴らす" and a ghost rising "太鼓のどろどろにつれて".

**美術展ナビ × 国立劇場, 【芸能資料定期便】第15回 (2025-02-26)** (artexhibition.jp/topics/features/20250226-AEJ2587923/):
"レンズ部分の布蓋を手で開閉することで、映像を瞬時に出したり消したりすることができます" (the cloth lid over
the lens); "約4センチ角の絵入りの薄いガラス"; "1枚の種板に、2枚から5枚ほどの絵が描かれていて、種板をスライド
することで、絵を変え"; "それ以前は、菜種油と燈明皿が用いられました" (rapeseed oil); "写し絵は、語りや鳴物を伴って
演じられました".

## As built

- **Five hand-held furo**, each with one lantern slide of five panes side by side (in the hands slack; in the
  hands full; pulling, lifted with the arms stretched after it; let go; the crown alight; a guttering one
  dims under the cloth), pushed a pane at a time through the gate as the lantern's
  state changes (`troupe.rs`). A sixth slide, white paper with one big 福, is the lantern a finger holds,
  and the crowd's held lanterns step aside for it. The projectionist follows the lantern: walks the furo across, carries it nearer
  the screen as the lantern recedes, racks focus after (the figure goes soft while it changes size), never
  holds it quite still, waves a hand across the lens for the flame's flicker, and lowers the cloth over the
  lens to put it out, and the moon's projectionist lowers the cloth part way while a near lantern crosses
  the moon. Three furo **on stands**: the valley at Shifen, the moon, and a long slide of far
  lanterns pulled slowly up through its gate (its projectionist edges it along with the wind; at the strip's
  end the cloth comes down while it is pushed back).
- **The slides are painted, not drawn** (`glass.rs`): each pane is kept as its transmission. Figures are dye
  washes on clear glass that pool darker at their edges and streak along the brush; outlines and the wishes
  (平安, 大吉, 太平, 天, 吉, 福) are sumi strokes, thick and thin, running dry; everything else is blacked out with
  sumi, which lets a trace through. Painted once by `examples/plates.rs` into `data/` (the troupe's box of
  slides) and loaded as the toy opens.
- **The screen** (`show.rs`, `furo.wgsl`, `screen.wgsl`): every lamp's light through its slide adds on the
  back of the screen (an oil flame's warm colour; a single lens's falloff and colour fringes), at half the
  screen's resolution; the washi spreads it (a wide soft glow) and its kozo fibres and clouds hold some back.
- **The sound** (`sound.rs`): a shamisen (a plucked string whose loop buzzes on the sawari, each stroke with
  the plectrum's slap on the skin) in the miyako-bushi scale, hyoshigi clappers, the big drum and its
  *dorodoro* roll, a flute and the noh flute's shriek, a slide's clack, a cloth's swish; all played by the sim.

## The museum card (`fn museum`, once the kit has it)

Fetched November 30, 2026; nothing of either original is bundled.

- `Exhibit::look`: *Utsushi-e* (写し絵), Edo, from the early 1800s: "Painted glass slides thrown from hand-held
  wooden furo onto a washi screen." See the National Theatre's furo and taneita: 美術展ナビ × 国立劇場,
  【芸能資料定期便】 (https://artexhibition.jp/topics/features/20250226-AEJ2587923/), whose captions say
  "風呂〔投影装置〕（国立劇場蔵）" and "三番叟の種板〔表〕（国立劇場蔵）".
- `Exhibit::real`: the Pingxi Sky Lantern Festival, Shifen, New Taipei, on the Lantern Festival night: "A lantern
  rises once its flame makes the air inside light enough to outweigh paper, bamboo and fuel." See the
  festival on New Taipei City's tourism site (https://newtaipei.travel/en/news/detail/3199): "The "2025 New
  Taipei City Pingxi Sky Lantern Festival" concluded successfully on February 12 at Shifen Square."

## Invented (no source for it)

- The sizes on the screen: a lantern's figure shrinks as distance^-0.7 (a performer's judgement, kinder than a
  lens's 1/distance, so a lantern stays a lantern, not a dot, until it is put out).
- The screen as pasted sheets of Mino paper whose overlaps hold back a little more light (faintly).
- The far lanterns' long pulled slide (the mechanism is Willis's "pushing/pulling"; a strip of far lanterns is
  ours), the half-resolution light, the glow's width, the oil lamp's colour.
- The heat transfer: paper loses 6 W/m² K in still air plus 3 a m/s of air past it; 70% of the flame's heat
  stays in the bag; the fuel's heat is 33 MJ/kg (oil and paper together). Tuned so a lantern needs about 100 °C
  inside, as the NTNU article's 370 K, and pulls about 25 s after lighting.
- The wind: 0.5 m/s in the valley, the ridges 120 m up, 4 m/s above them growing as height^0.25; a slow gust.
- The clock: the toy runs the air five times faster than life (a lantern that pulls in 25 s pulls in 5).
- One lantern in fourteen catches at its crown (Delft saw one in 38).
- The music's particular mapping (which instrument answers what), the scale on D, every synthesis choice.
- The painted valley's composition, the crowd seen from behind, the colours of the lanterns' papers.
