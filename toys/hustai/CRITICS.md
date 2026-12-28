# Hustai: critics

Fresh critics judge the toy from its film and stills only (painting-company `process/critic.md`), each given
the brief, the evidence and the verdicts before it. The builder could not start critic agents of its own: the
batch's thread runs them and their verdicts are logged here.

## Round 0 (the builder's own look, before the critics)

- Film and stills of `start`, `wolf`, `tap` and `switches`, read frame by frame.
- Fixed before handing over: the depth of field blurred the wolves out of the picture (eased); the wolves circled
  off the sides of a tall screen (their round is now drawn out along the depth); with the ring switched off the
  mares ran off the set (they keep together near home); a finger's wolf walked through the mares (it is pushed
  out of them now); the grazing herd bunched tight after a raid (it spreads wider).

## Round 1 (a fresh critic, from the film and stills): not yet

- What read: the tabletop set at once, and the mares' ring round the foals without any words.
- What didn't: the figures read as smooth, flat-shaded block toys, a 3D scene with a miniature filter, not clay;
  the stallion's charge crossed the blurred bottom edge and read as a stray horse; the wolves were small and
  pale, and a finger's wolf seen from straight above read as a grey stick; the dusk wasn't one (no low sun, no
  long shadows); the hills were a park with lollipop birches, not rolling steppe; the calls stopped after 13 s
  and no hoof or charge was heard.
- Fixed: the takhi re-sculpted stout (round barrel and hanging belly, short thick neck and legs, a heavy head,
  a stiff upright mane combed with a tool), the wolves deep-chested with a ruff; every surface lumpy in its
  shape (pressed-on lumps, thumb dents, tool scrapes), each figure lopsided in its own way and a little
  different every exposure. The stallion runs only at wolves he can be seen reaching, and the lens follows him
  while he does. Wolves larger and darker, the sun along their backs; a finger's wolf is kept far enough from
  the lens to be seen from the side. One low warm sun raking from the left and behind, long shadows of body,
  head and legs, the set darker toward its edges and a deeper lens falloff. Three painted hill flats one
  behind another, the birches clumped in a fold of the nearest, the wolves coming out of them; tufts of grass
  and stones over the ground. Hooves pitched to carry on a phone's speaker with a clod's click, a strike and a
  yelp when the stallion reaches a wolf, yips as wolves dart in, the mares' nickers to their foals throughout.
- Draw cost: the set is still exposed once a pose (12 a second, at half the screen's pixels each way), never per
  frame. The chaos run (3 seeds, 30 s) passes its phone budget (8 ms frames; the update is under 0.1 ms 1 in
  100; GPU memory flat at 14.9 MB); it does not time the exposure. On this machine's software GPU, 24 exposures
  at an iPhone's size took 24.5 s against 20–23.5 s for round 0's figures, with the same frame writing in both:
  the sculpting costs a few tenths more, not a multiple. No phone was measured.

## Round 2 (a fresh critic): not yet

- What read: the dusk light, now the best of it; the takhi read right.
- What didn't: you couldn't really see the fight (the clash happened small and soft near the horizon while the
  sharp ring stood still); a tap barely changed the herd; the clay still read as smooth vinyl with creases;
  the hill flats' seams read as felt, and the cypress-like trees and greenish sun as Tuscany; the bottom 40%
  was empty. Also: takhi legs a touch long and heads light, a wolf standing up like a bear, wolves too dark
  near the lens; hooves thin clicks, half the sound's energy below 200 Hz.
- Fixed: when the stallion breaks out the camera pushes in on its stand toward the clash and the focus racks
  to it, then draws back (holding on the strike a moment first, so the clash isn't left at the screen's edge); the depth of field is deeper; the wolves circle and feint nearer the ring. A tap
  startles the herd: the ring closes at once, the foals tuck in, the stallion rears and wheels round to face
  it. The clay is lumpier in its silhouette, with lumps pressed on and thumb dents big enough to read at a
  phone's size, the dents darker. Low rounded hills without cut edges, three small round-crowned birch clumps,
  an orange sun. Big tussocks and rocks in the foreground. Takhi legs shorter, heads heavier; wolves lower and
  longer, lighter. Hooves are hollow thuds at 300–800 Hz; the whole track is rolled off below about 190 Hz.

## Round 3 (a fresh critic, the last round): not yet

- What read: a warm dusk tabletop, at once a miniature set, and the action easy to follow.
- What didn't: the figures were smooth vinyl toys with painted stripes, not clay (soft even shading, dents like
  airbrushed dark patches, no fingerprints, nothing stuck on, no change between exposures); dark bands across
  backs and legs read like harness straps; the charge's push-in ended with a blurred horse filling the bottom of
  the screen; the wolves grey-violet and smooth up close, like a dog toy; the bottom 30% empty when the camera
  was drawn back. No morin khuur could be picked out, though the museum said it plays the gallop; "Tap to send
  the pack" was unclear.
- Fixed: the clay's surface is modelled into the light (a height the shading reads, so it costs no steps of the
  march): a matte grit, pads of clay pressed on with a hard edge where the thumb stopped and domed where it
  pressed, each a shade off the clay under it; thumb smears along the body; thumbprints' ridges in a few places;
  a tool's scores in a patch or two; crumbs stuck on; the creases between handfuls darker, the light falling
  hard across the form with hardly a sheen. All of it, and the silhouette's lumps, shift a little every exposure
  (stilled under Reduce Motion). The dents are no longer painted dark and the body's seams are blended, so only
  the dorsal stripe and the dark legs are left of the bands. The wolves are a warmer grey, lit by the ground's
  warm light more than the sky's blue, their coats combed in with a tool's teeth and their ruffs pinched up in
  tufts. The camera stands nearer and looks farther, so the herd sits lower on the screen; pushed in, it frames
  the clash low and comes no nearer than seven tenths of the way, so no horse passes under the lens, and the
  depth of field is gentler; it holds the strike 0.9 s and draws back about twice as fast. The khuur is bowed
  brighter and through three of the box's resonances, louder in the mix: in the start plan the share of the
  track's 200 Hz–4 kHz energy on the two strings' overtones went from 0.44 to 0.74 (0.30 is chance), the whole
  at -15.1 LUFS. "Tap to send the pack" is now "tap and more wolves come out of the woods".
- The maker closes the loop here: three critic rounds.
