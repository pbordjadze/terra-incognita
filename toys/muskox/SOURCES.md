# The Muskoxen: sources

Every page below was fetched on December 30, 2026 before it was quoted. What the toy invents is said under each
heading.

## The real thing

**The ring.** U.S. National Park Service, Gates of the Arctic, *Muskox: Circle Defense*
(https://www.nps.gov/gaar/learn/nature/muskox-circle-defense.htm): "When they see danger approaching, muskoxen run
together and they all try to face the threat." "If there is one predator—a lone wolf for example—the defense
strategy is to form a line." "If a wolf pack surrounds the group, the muskoxen will form a tight circle, all facing
outward". "Calves will hug next to their mothers, or huddle inside the circle." "Occasionally, one muskox will
charge the enemy, but will quickly rejoin the others." These are the toy's rules (`herd.rs`): ten adults in a ring
facing out, four calves inside, each turning its horns to the wolf nearest it, a bull now and then charging and
coming straight back; the three switches are those three rules.

**Where wolves hunt them.** Store norske leksikon, *moskus* (https://snl.no/moskus): "Om flokken angripes av for
eksempel ulv, noe som skjer i arktisk Canada, … stiller dyrene seg i beskyttende ring med kalvene innenfor." No
page found names wolves hunting the herd on Dovrefjell, where wolves are rare; **the wolves on Dovrefjell are an
invention**, and the rules say the ring is made "where wolves hunt them, as in Arctic Canada". The brief's row
("Dovrefjell … muskoxen close into a ring … when wolves come") read as though they did there.

**Dovrefjell's herd.** Miljødirektoratet, *Moskus* (https://www.miljodirektoratet.no/ansvarsomrader/arter-naturtyper/fremmede-arter/moskus/):
"Dyrene telles hver vinter, og bestanden er over 200 dyr." "Ved siste telling i 2026 var bestanden på minst 220
individer." "Dagens moskusbestand holder til på Dovrefjell, og er et resultat av utsetting av moskus i årene
1947-1953." "Det er avsatt et kjerneområde på 340 kvadratkilometer i Oppdal, Dovre og Lesja". "Dersom man holder
avstand og går rolig unna, er moskusen sjeldent et problem." SNL (above): "I årene 1947–1953 ble 21 kalver
overført fra Grønland og satt ut på Dovrefjell."

**Invented:** the game's arithmetic (the pack's nerve, what a balk or a hit costs it, a round's length); a wolf
that "balks" at horns turned to it and gets in past a back turned or a bull's empty place (the pages say only
that the ring faces out); the pack's feint; the herd stepping along the ring to cover a charging bull's place.

## The style: Ivo Caprino's first puppet films (Norway, 1948–50)

Store norske leksikon, *Ivo Caprino* (https://snl.no/Ivo_Caprino): "I 1948 debuterte Caprino som
animasjonskunstner med dukkefilmen Tim og Tøffe." "Til å begynne med brukte Caprino realfilmopptak, hvor dukkene
beveges mekanisk foran kamera i sanntid. Senere ble denne teknikken kombinert med dukker animert ved hjelp av stop
motion." "Klaviaturmetoden bestod av et klaviatur, hvor tangentene var forbundet med tolv ulike strenger.
Dukkeføreren spilte på klaviaturet omtrent som på et trekkspill, og bevegelsen spredte seg via strengene." The
puppets were modelled by his mother, Ingeborg Gude. (SNL dates *En dukkedrøm* to 1951; Wikipedia, below, to 1950.)

Wikipedia, *Ivo Caprino* (https://en.wikipedia.org/wiki/Ivo_Caprino): in 1949 he patented "a mechanical keyboard
connected to the puppets, allowing him to move even minor parts like the eyes"; Gude's puppets "often had luscious
proportions". Wikipedia, *A Doll's Dream* (https://en.wikipedia.org/wiki/A_Doll%27s_Dream): "a 1950 Norwegian
animation short film directed by Ivo Caprino"; "It was the first 35mm colour film made in Norway"; a music shop's
instruments come alive in a dream.

How the toy is made the long way, as that process was (`puppet.rs`, `felt.rs`, `felt.wgsl`, `set.wgsl`,
`camera.wgsl`, `tracks.rs`):
- **Puppets moved in front of the running camera, not frame by frame.** Every figure is built and posed live
  each frame from the herd's state; the camera then exposes it 24 times a second (the world as it stood at each
  frame's moment, `lib.rs`).
- **Puppets modelled round and covered**: each muskox is a set of round parts (body, hump, saddle, head, the
  pale muzzle, the horn boss and swept horns, stockinged legs), each shaded as fur with a ragged hanging edge of
  guard hair, as horn, or as felt; the wolves pale and long-legged; calves small and hornless.
- **The strings**: the threads from each bull's back up out of the picture, catching the lamp, as the keyboard's
  strings ran to the puppets.
- **A miniature set under studio lamps**: a floor of cotton-wool snow, lumped, trodden where the herd has stood
  and printed by every paw and hoof (`tracks.rs`), salt-glitter catching the key lamp, a pool of light on the
  ring falling off into the studio's dark; at the back a painted cloth of the fjell, brushed, on canvas, with a
  cove where floor meets cloth.
- **35 mm colour**: a soft lens, warm halation round the brightest light, lifted blacks, grain new each frame,
  the gate's weave, the lamps' flicker.

**Invented:** the look of any one Caprino film is not copied (no frame of his was used or seen in the build); the
studio's lamps and the cloth's colours are the builder's; that his colour stock looked like this print is a guess.
A friend's collar is knitted wool with an eight-petalled rose: an invention of the toy's, not of Caprino's.

## The sound: a Hardanger fiddle, and an accordion for a friend

Wikipedia, *Hardanger fiddle* (https://en.wikipedia.org/wiki/Hardanger_fiddle): "The earliest known example of
the hardingfele is from 1651, made by Ole Jonsen Jaastad"; "with eight or nine strings (rather than four as on a
standard violin)"; "Four of the strings are strung and played like a violin"; "The player usually bows on two of
the upper strings at a time, and sometimes three"; "Most hardanger tunes are played in a common tuning (A-D-A-E)",
the understrings then B-D-E-F♯-A. The toy's fiddle (`fiddle.rs`) is four bowed strings through a wooden body's
three resonances and five understrings in that tuning, ringing in sympathy with what is played; the ring's tension
is the open D and A held as a drone, often bowed in pairs. The accordion: SNL's "omtrent som på et trekkspill"
(the keyboard played like an accordion) is why a friend's doings are an accordion's chords.

**Invented:** *A Doll's Dream*'s own score has not been found or heard; the fiddle and accordion are the place's
and the method's instruments, chosen for that, not the film's. The springar phrase when the pack gives up is the
builder's tune in a springar's lilt, not a traditional one. The foley (snow, a bellow, a calf's bleat, the
projector's hiss) is made by the toy.
