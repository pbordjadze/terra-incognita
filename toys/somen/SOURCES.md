# Sōmen: sources

What the toy follows and what it draws. It loads no data: the flume is a few equations (`src/flume.rs`), the
gorge is painted by code (`src/bg.wgsl`), the cels are painted by code (`src/cels.rs` and the files it names) and
photographed by code (`src/camera.wgsl`). Every quotation below is from the page named, fetched on
December 28–29, 2026.

## The place

- **Chiho no Ie, by Takachiho Gorge, Miyazaki.** Japan Tourism Agency's multilingual commentary database,
  "Nagashi Somen (Flowing Noodles)" (https://www.mlit.go.jp/tagengo-db/en/H30-01360.html): nagashi-sōmen
  "may have originated" in Takachiho; before refrigeration villagers cooled boiled noodles in the spring
  water of Tamadare Falls; Sato Mitsuyoshi made a business of it with long bamboo channels, because the
  health authorities would not allow food that had run over bare rock; his restaurant, Chiho no Ie, opened
  near the gorge in 1955, and still runs four bamboo gutters fed by the falls. The museum card says "since 1955";
  the toy draws one gutter. Other accounts call the origin story a legend; the rules don't claim it is the
  first.
- **The gorge.** Takachiho's tourist association (https://takachiho-kanko.info/en/, in Japanese): the gorge
  was made when pyroclastic flows from Aso's eruptions ran along the Gokase River and cooled quickly into
  "すばらしい懸崖" of columnar jointing; boats are rented on the river; Manai Falls drops 17 m. The tourism
  agency's database, as quoted by a search (Manai Falls): the cliffs "on average … 80 meters high, though some
  areas reach 100 meters". The same database calls the columns lava; the toy says only "columned rock". The painting is drawn, not traced: the
  falls are on the left wall, a rowboat on the river below, the rims wooded.

- **The flume, drawn.** A culm of bamboo split lengthwise, the walls of its nodes knocked out inside so the
  water runs (the nodes still ridge the green skin outside), the pale inside showing, lengths laid one into
  the next, the last one's open end a crescent pouring into the tub, resting in the forks of poles crossed
  and lashed with rope (`src/bamboo.rs`). Drawn from the commentary's "long bamboo channels", not
  measured from Chiho no Ie's.

## The rules it follows

- **Steeper runs faster.** The water's speed in a channel follows Manning's formula, v = R^(2/3) S^(1/2) / n.
  With the same water let in (a spring's steady flow) into a wide channel, the depth adjusts and v grows as
  S^0.3 (q = v h, h ∝ (q n / S^½)^(3/5)). `flume::water_speed` is 4.6 S^0.3 m/s: about 0.8 m/s at 0.15°, 2.3
  at 6°, 2.9 at 13° (the coefficient is drawn, chosen so a flume feels like one). The water is drawn thinner
  as it runs faster. The first switch makes the water run at one speed however the flume lies.
- **Noodles ride the water, a little slower, each strand its own way, so a bundle strings out.** Drawn: each
  strand takes 84–98 % of the water's speed. Sōmen is "less than 1.3 mm in diameter" (Wikipedia, "Sōmen",
  https://en.wikipedia.org/wiki/S%C5%8Dmen); "The noodles are placed in a long flume of bamboo", "The flume
  carries clear, ice-cold water". The third switch makes every strand ride alike.
- **Fast noodles slip through the chopsticks.** Drawn, not measured: a guest snaps every 0.38 s at what is
  within 0.54 m of their chopsticks; each strand there is caught at a rate that falls to nothing at 1.9 m/s
  (`flume::catch_rate`), and the faster it goes the shorter it is in reach. So a flume left as it was held
  (6°, 2.3 m/s) feeds nobody, and a flat one feeds the first guest nearly everything. The second switch lets
  chopsticks catch at any speed.
- **The game, drawn.** The guest with the emptiest bowl rises with it held up for the next bundle; a round
  is five bundles. When a bundle is done, a guest it fed (at least 40 % of its strands reached them) bows
  and their bowl goes onto the player's tray at a guest's feet; one it didn't feed droops. Each snap of
  another guest's chopsticks that takes some of the asker's bundle shows on the asker's face as a loss,
  the moment it is taken. A round left untouched (the
  flume as it was held, the water too fast for any chopsticks) stacks no bowls; the pilot's good hand
  stacks five (`flume::tests`). A finished round's tray is counted at the front of the boards; then each
  player's tray stands at the feet of the guest of their number, in their mark.
  A bundle comes when the last has been eaten or reached the tub (in a real restaurant, the server sends
  them at their own pace).

## The look: Kenzō Masaoka's cels, *Kumo to Chūrippu* (Shochiku Dōga Kenkyūsho, 1943)

- Wikipedia (ja), "くもとちゅうりっぷ" (https://ja.wikipedia.org/wiki/くもとちゅうりっぷ): "当時日本で一般的であった
  切り絵アニメーションではなく、このアニメではすべてセル画を利用して作られている" (made entirely on cels, not the
  cut-paper animation usual in Japan then); the staff washed cels to use them again ("「セル洗い」を繰り返し"); "色の
  諧調を綺麗に出すために、白黒作品ではあるが、セル画に彩色が施されている" (though black and white, the cels were painted
  in colour to bring out the gradations of tone cleanly); "16分の作品に2万枚の動画枚数をかけ、プレスコ方式が用いられ
  ている" (16 minutes, 20,000 drawings, prescored). Masaoka directed, wrote and shot it; backgrounds by 村上博彬 and
  岡本庚.
- Wikipedia, "Kumo to Tulip" (https://en.wikipedia.org/wiki/Kumo_to_Tulip): produced in 1943 under
  Masaoka's direction by Shochiku Doga Kenkyujo, music by Ryutaro Hirota, released April 15, 1943.
  Wikipedia, "Kenzō Masaoka": "the first to use cel animation and recorded sound in anime".
- National Film Archive of Japan, Japanese Animated Film Classics, Kenzo Masaoka
  (https://animation.filmarchives.jp/en/writer19.html): he improved animation's quality "by using cel
  animation", expensive then, and made Japan's first talkie animation (1933).
- **What its frames look like.** Nishikata Film Review, "Kenzo Masaoka's Spider and Tulip (1943)"
  (https://www.nishikata-eiga.com/2009/12/kenzo-masaokas-spider-and-tulip-1943.html, fetched December 30,
  2026): "The ladybug has a kawaii, cherub face common in manga and storybooks of the 1930s"; "Rain is never
  an easy thing to animate convincingly and Masaoka does it masterfully." Its five frame grabs, and one in
  The Junkyard's review (https://junkyard.blog/2021/07/26/the-spider-and-the-tulip/), looked at, not kept:
  the grounds are out of focus, soft as mist, the lights in them spreading into glowing rounds, deep blacks
  beside bright whites; the figures sharp over them, each one shape in a thin dark line, painted in flat
  pale or dark tones with little inside the line (the ladybird's face a pale round with big dark eyes); the
  whites bloom a little into what is near them.
- **As built, the long way.** The background is painted once in colour (`bg.wgsl`: the gorge's basalt
  columns as prisms in three soft tones, hazed far up the gorge, misted at the falls' foot; the bank behind
  the guests dark, with light through its leaves), then set back behind the cels' plane out of the rostrum
  lens's focus, the farther the softer, its lights weighed up so they spread into rounds as a lens's do
  (`soften.wgsl`). Each drawing (12 a second, shot on twos) is a stack of cels inked and painted as the
  studio did: the inker traces every part of a figure first, so a guest is one shape under one thin warm
  line, then the painter lays each part's colour flat on the back with its shadow tone washed inside the
  line, away from the light (`cels.rs`: `Brush::figure`; `people.rs`, `faces.rs`, `bamboo.rs`,
  `trays.rs`). The cels are laid on the background and photographed (`stage.rs`, `camera.wgsl`): colours
  become greys through a panchromatic stock's sensitivity (reds darker, greens lighter: drawn weights, no
  measured curve), the whites halate into what is round them, the print's toe and shoulder, grain new each
  frame, the frame's weave in the gate, the exposure's slight breathing, the lens's soft corners, a speck
  of dust now and then. Invented: the characters, their faces, the trays; nothing is traced from the
  film.

## The sound: prescored, off an optical track

- The film was prescored (プレスコ方式, above) and sung through: the ladybird sung by the children's-song
  singer 杉山美子, the spider by the opera singer 村尾護郎, Ryūtarō Hirota's score played by the Shochiku
  orchestra (松竹交響楽団), recorded by 東亜発声 (Wikipedia ja, above).
- **As built** (`sound.rs`): no singing; a flute plays a tune drawn in the yonanuki major (the five notes
  C D E G A of Meiji and Taishō school songs) over pizzicato bass, and its tempo follows the water's speed,
  so the music runs as the flume does (the drawings timed to the music, turned round: here the music is
  timed to the play). Struck voices for the rest: woodblock for each snap of chopsticks, celesta for each
  mouthful, a xylophone's run up for a bundle that reached its guest, a harp's run down and a splash for a
  drop, a bassoon's low note for the tub, a bamboo knock for a touch, a celesta note for each bowl shown on a
  finished tray. The water murmurs (filtered noise) and bubbles, faster as it runs faster. All through a
  1940s optical track's band (the highs gone above about 5 kHz, the grain's hiss, no deep bass). The tune is
  the toy's own.
