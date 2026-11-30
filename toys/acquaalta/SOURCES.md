# Acqua Alta: sources

What is measured, what is modelled, what is drawn, and from where; and what is invented. Quotations are
from the pages as fetched (November 2026); where only a search engine's summary was read, it says so.

## The water (measured, then carried to the Piazza)

- **The sea**: ISPRA's tide gauge at the Lido inlet of Venice's lagoon (IOC code VE19, 45.418° N,
  12.4265° E), every five minutes through November 2019, as EMODnet Physics serves it
  (`ERD_EP_SLEV_NRT_5m` on its ERDDAP, licence CC BY-SA 4.0). `tools/toys/acquaalta/tide.py` fetches it,
  fits the astronomical tide out of it (M2 23.8, S2 15.1, N2 4.0, K2 7.4, K1 16.4, O1 5.1, M4 0.1 cm; mean
  55.5 cm) and writes `data/tide.bin`: Nov 12, 12:00 to Nov 18, 12:00 CET. Its peak on the night is 182 cm,
  at 20:55 UTC (21:55 CET).
- **Why not Punta della Salute**: the Comune's own series (dati.venezia.it, the Centro Maree's archive)
  turned this machine away (a bot wall), and ISPRA's Venice site marks its data IODL 2.0 but serves the
  downloads behind a captcha and a login; neither was got round. The Lido gauge is the open record nearest
  the city.
- **The lagoon** (modelled, fitted): the city's level follows the sea as `1.19 × sea − 8 cm`, sixty minutes
  behind it, fitted so that the three later peaks of that week come out at what Punta della Salute
  recorded. ISPRA, CPSM and CNR-ISMAR, *Le maree eccezionali di novembre 2019*
  (isprambiente.gov.it, the report PDF): November 12, "187 cm" (also given as 189) at 22:50, the water
  rising 33 cm in under an hour from 22:00; then 145 cm on the 13th, 156 on the 15th, 152 on the 17th. The
  report names the night's causes as a spring astronomical tide, a high mean sea, the sirocco, and a local
  depression whose winds averaged about 100 km/h with gusts to 110; the Veritas workers it quotes saw the
  stacked passerelle that had "cominciato a volare da ogni parte".
- **That night's storm** (scripted): the local storm's setup, 26 cm at its height, centred on 22:40 and
  about half an hour wide, laid over the fitted lagoon so the night's peak lands near the measured one
  (the toy's comes to about 182 cm). Invented in its shape; its height and time are the report's.
- **The finger's sirocco** (modelled): a held finger adds up to 55 cm of setup (as the wind's strength to
  the power 1.3), following the wind about eight minutes of story time behind, so a hold raises the Piazza
  visibly within seconds. The size is in keeping with the report's sirocco contributions; the curve is ours.
- **Levels** are centimetres on the Zero Mareografico di Punta della Salute (1897), as Venice reads its tide
  (Comune di Venezia, *Venezia: altimetria*, 2009).

## The Piazza (measured where it could be; the rest drawn)

- **Its height**: Comune di Venezia, CPSM, *Venezia: altimetria* (2009, PDF on comune.venezia.it): "Il
  livello di +80 cm viene raggiunto mediamente 54 volte all'anno e allaga solo lo 0,1 % dei percorsi
  pubblici. Tra questi vi è piazza San Marco che si trova a una quota molto bassa, in alcuni punti appena
  +70 cm (punto più basso di Venezia: +63 cm davanti all'ingresso della Basilica)." The toy's ground is
  69 cm at the Basilica's front, rising about a quarter centimetre a metre toward the viewer, with a dip
  before the doors and a camber; the slope and camber are invented to that.
- **Water up through the drains first**: the same report's low points and the Wikipedia article *Acqua
  alta* (en, fetched) on the Piazza flooding first; the drains' rows (every 8 m across, six rows) and how
  fast they pass the lagoon are invented.
- **The boards (passerelle)**: *Acqua alta* (en.wikipedia, fetched): the raised walkways are laid on the
  lowest routes, set to keep people dry up to about 120 cm. The altimetria report: the routes keep walking
  possible to "+120 cm". The toy's decks stand at 120 cm and float off above about 126. When the crews lay
  them is not given by any source fetched; here the last of them are being laid as the toy opens.
- **The place itself**: the Basilica's five domes, its upper arches and lunettes, the four horses, the
  Campanile and its Loggetta, the Procuratie, the Torre dell'Orologio and the lamps are drawn from general
  knowledge of the Piazza's look, simplified for a lantern glass; proportions are not surveyed.

## The sirens

- **What they say**: the alert as Venice gives it since its refinement in December 2007 (In Venezia Today's
  page on acqua alta, and a search engine's summary of the Comune's pages; neither the Comune's own page
  was fetched): a long tone at a forecast of 110 cm, two rising tones at 120, three at 130, four at 140 and
  over, sounded from the bell towers some three hours ahead. The toy sounds one tone for each full 10 cm of
  its forecast over 100 (110 gives one), from the attention call, and again if the forecast climbs.
- **How they were designed**: Avanzini, Rocchesso, Belussi, Dal Palù and Dovier, *Designing an urban-scale
  auditory alert system* (IEEE Computer, 2004; from the ICAD 2003 paper, the PDF on users.dimi.uniud.it):
  the attention signal recalls the old sirens, "increasing perceived pitch and opening of the spectrum";
  the level tones on carriers around 440 Hz. The toy's tones are 440, 495, 556 and 660 Hz (invented: a
  rising scale from the paper's carrier), sounded as an 1890s hand-cranked disc siren would (its pitch the
  disc's holes times its turning), not the electronic signal of today, and echoed off the arcades.
- **When**: the first siren went up on the Campanile of San Marco in the early 1970s (the Comune, by a
  search summary); the toy's, like its piano, is anachronistic to 1892 on purpose: it is the theatre's
  effects-man's siren.

## The gauge in the foreground (invented)

- A lamp-post's base of three steps of Istrian stone, 20 cm a step, stands near the viewer on the right, so
  the water's height reads in one still: the steps go under one by one. The Piazza's lamps do stand on stone
  bases; these steps, their heights and the post's place are ours.

## The drains

- Open (the default), the lagoon comes up through them as it rises and the Piazza drains back through them
  as it falls. Shut (the switch), no water comes up through them, and once the lagoon is below the quay
  (100 cm) the water on the stones is pumped out through them. The rates are invented.

## The gates (MOSE)

- The barriers close the lagoon's three inlets when a tide of 110 cm or more is forecast (taken from the
  batch's brief; no source fetched for this toy states the threshold). The switch is "The inlets hold the sea back", on by default: the
  lagoon's narrow inlets slow the tide, so the city follows the sea an hour late and its peak is cut. Off,
  the city follows the open sea within minutes (the lag falls to four), and the water climbs over the boards
  within seconds. The lag of four minutes is invented.

## The Théâtre Optique (the style)

- **The figures**: fr.wikipedia, *Théâtre optique* (fetched): the pictures were made "sur des carrés de
  gélatine protégés de l'humidité par un recouvrement de gomme-laque"; "Il dessine d'un côté à l'encre de
  Chine les personnages, puis les colorie sur la face opposée"; "Son épouse appose de la peinture noire à
  l'extérieur du tracé des personnages." en.wikipedia, *Théâtre Optique* (fetched): the pictures, hand
  painted in aniline inks on gelatine squares about 6 × 6 cm, framed in a cardboard band with fabric sides,
  "Central perforations in the cardboard between the pictures" engaging the wheel; a drum of mirrors (36)
  in the middle reflected each picture.
  So `band.rs`: each square of the band is clear gelatine, faintly amber with its shellac; outlines in ink
  first, colour laid as transparent aniline washes that pool at their edges and streak with the brush (on
  the "other side": the wash never covers the line); then everything outside the figures painted out in
  black by hand, never quite to the line, leaking a little light where it is thin.
- **The scenery**: en.wikipedia: the background was projected separately by a magic lantern from a painted
  glass plate, onto a translucent screen from behind. So `data/slide.png` is painted by
  `tools/toys/acquaalta/slide.py` as a lantern glass: transparent glazes of Prussian blue, ultramarine,
  burnt sienna, gamboge and lake over clear glass, scraped clear for the moon and the lamps, outlined in
  ink; the shader throws it with its own lamp and the band's squares with another, the two lights adding
  on the screen. Where the band holds a figure, the décor's light is dimmed under it (a convenience of
  ours: in the hall the lights would simply add, and the décor would show through the figures).
- **The motion**: the band was cranked by hand, Reynaud running it forward and back to repeat cycles; a
  show such as *Pauvre Pierrot* (some 500 pictures) lasted 12 to 15 minutes. No source fetched gives a
  rate of pictures a second; 12 a second is an assumption (half that with Reduce Motion). The drum's pass
  from one mirror to the next is a short cross-fade and a dip of the light; each square sits a hair off
  register (its perforations), and the lamps flicker.
- **The water** is drawn in a cycle of six drawings, as a band repeated its drawings; its reflections are
  the décor mirrored in horizontal strokes, its ripples ruled in ink or scraped clear. It is drawn at its
  true surface, raised above the stones by its depth, so it climbs the boards' legs and the steps. A wader
  is drawn only down to the waterline (below it the water is already painted), with a ring ruled in ink
  where the legs cut it, and each figure's reflection hangs from the surface, never from below it.
- **The hall**: the Musée Grévin, Paris, from 28 October 1892 to March 1900, more than 12,800 shows to more
  than 500,000 visitors (en.wikipedia).

## The sound (the hall's)

- **The piano**: Gaston Paulin wrote music for the shows, the first written for animated pictures
  (en.wikipedia; victorian-cinema.net's *Émile Reynaud*: "Paulin had written the music especially for the
  shows"). His scores were not found. The score here is ours, composed for the toy: a barcarolle in G
  (six-eight, the rocking bass), turning to the minor as the water rises and to a melodrama's tremolo on a
  diminished seventh while the sirocco blows, and stopping for the sirens. The piano is synthesised
  (two strings a note, a stiff string's sharp partials, a felt hammer, a damper).
- **The band's own effects**: en.wikipedia: "Some synchronized sound effects were automated at key moments
  marked with silver tabs on the flexible band to activate an electromagnet", which "triggered a buzzer,
  small drums or other acoustic devices." Here: a drum stroke when a board is set down, a roll when the
  gates go up or the pigeons rise, and a water warbler (a bird whistle half full of water) while the drains
  boil; which effects, and when, are invented.
- **The wind machine**: the theatre's aeoliphone, a slatted wooden drum turned against a sheet of canvas,
  cranked by the finger: eight slats a turn, each dragging the canvas in a stroke (a resonant band, the
  canvas's note, rising with the speed), the axle knocking once a turn; it spins up at once and runs down
  slowly. Invented for the toy as a period stage effect (not attested for the Théâtre Optique).
- **The pianist under the storm**: the sirens stop him, unless a finger holds the sirocco, which brings him
  back in at once on the melodrama's tremolo. Ours.
- **The clicking**: the band's perforations over the drum's teeth, at the band's rate. Invented.
- **The room**: a small hall's reverberation. Invented.

## Invented, in one list

The lagoon's fit (gain, offset, lag) and the scripted storm's shape; the open sea's four-minute lag; the
finger's setup; the Piazza's slope, camber and drains, and the drains' pumping; the stone steps in the
foreground; when the boards are laid and that they float off; the people, their clothes, their lanes and how
many come at each level; the pigeons; the siren's pitches and its disc-siren voice; the score; the wind
machine; the effects' cues; 12 pictures a second; the décor dimmed under the figures; every colour.

## The museum card (for `fn museum`, once the kit has it)

Both fetched and checked November 30, 2026.

- **Real**: Al Jazeera, "In Pictures: Venice flooded by record-high tide" (13 November 2019),
  https://www.aljazeera.com/gallery/2019/11/13/in-pictures-venice-flooded-by-record-high-tide : photographs
  of the flooded Piazza San Marco that night; "The exceptionally intense "acqua alta", or high water, peaked
  at 1.87 metres (six feet) late on Tuesday".
- **Look**: the Science Museum Group's copy of Jules Chéret's 1892 poster for the show,
  https://collection.sciencemuseumgroup.org.uk/objects/co18589/poster-for-pantomimes-lumineuses : "A
  lithographic poster for the Pantomimes Lumineuses Théâtre Optique of Emile Reynaud, by Jules Cheret in
  1892. The Pantomimes Lumineuses were long transparent bands containing pictures painted by Reynaud, which
  were projected using his device called the Théâtre Optique."
