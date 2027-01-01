//! On the Earth: its touches (a light raises its toy's card; a gathering of lights is come down toward; a
//! bare touch rings), the card's own touches (a tap opens it, a swipe down puts it away), and the Earth's
//! slow turn while no one touches it.

use toy_kit::{Camera, Ctx, Disc, LonLat, Phase, PointerEvent};

use crate::doors::Hit;
use crate::flight::{ease, fly, Flight};
use crate::{card, State, Terra, Up};

/// A swipe down this far (points) on the card puts it away.
const SWIPE_AWAY: f64 = 60.0;

impl Terra {
    pub(crate) fn atlas_pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.last_touch = e.t;
        self.life.beckon = None;
        let pts = ctx.points();
        // the card's own fingers: a tap opens it, a swipe down puts it away; the Earth never feels them
        let up = self.card.is_some_and(|c| c.gone.is_none());
        if e.phase == Phase::Down
            && up
            && self.downs.is_empty()
            && card::on_card(pts, self.text, [e.x, e.y])
        {
            self.card_finger = Some((e.id, [e.x, e.y], e.t));
            return;
        }
        if self.card_finger_pointer(e) {
            return;
        }
        match e.phase {
            Phase::Down => {
                // (a finger stopping a spin picks a toy, `find.rs`, and never taps)
                let caught = self.catch_down(ctx, &e);
                self.downs.insert(e.id, ([e.x, e.y], e.t, caught));
                // a second finger makes every finger down a gesture's, never a tap: the last to lift
                // would otherwise tap where it went down (a two-finger tap, or the web's wheel)
                if self.downs.len() > 1 {
                    self.downs.values_mut().for_each(|d| d.2 = true);
                }
                self.flight = None;
            }
            Phase::Move => {
                self.catch_move(&e);
                if let Some(d) = self.downs.get_mut(&e.id) {
                    if (e.x - d.0[0]).hypot(e.y - d.0[1]) > 10.0 {
                        d.2 = true;
                    }
                }
            }
            Phase::Cancel => self.catch_move(&e),
            Phase::Up => {}
        }
        self.globe.pointer(e);
        if matches!(e.phase, Phase::Up | Phase::Cancel) {
            if let Some((at, t0, moved)) = self.downs.remove(&e.id) {
                if e.phase == Phase::Up && !moved && e.t - t0 < 0.5 {
                    self.tap(ctx, at, e.t);
                }
            }
        }
    }

    /// The card's own finger: a swipe down puts the card away, a still tap opens it. Whether it was that finger.
    fn card_finger_pointer(&mut self, e: PointerEvent) -> bool {
        let Some((id, at, t0)) = self.card_finger else {
            return false;
        };
        if id != e.id {
            return false;
        }
        if e.phase == Phase::Move && e.y - at[1] > SWIPE_AWAY {
            self.card_finger = None;
            self.put_card_away(e.t);
        } else if e.phase == Phase::Up {
            self.card_finger = None;
            let still = (e.x - at[0]).hypot(e.y - at[1]) < 12.0;
            if still && e.t - t0 < 0.6 && self.card.is_some_and(|c| c.gone.is_none()) {
                self.open_card(e.t);
            }
        } else if e.phase == Phase::Cancel {
            self.card_finger = None;
        }
        true
    }

    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2], t: f64) {
        match self.life.hit(&self.globe, at) {
            Some(Hit::Door(i)) => self.raise_card(ctx, i, t),
            Some(Hit::Neighbours(all)) if all.len() > crate::doors::FAN_AT => {
                // a crowd of one place: fanned out round it, each light its own (`doors/fan.rs`)
                self.put_card_away_after_gap(t);
                self.life.open_fan(all, self.globe.camera.zoom);
                self.strike(2, 0.18, 0.0);
                ctx.haptic();
            }
            Some(Hit::Neighbours(all)) => {
                self.life.close_fan();
                // lights no nearness parts: the first's card, and each touch after it the next one's
                let up = self.card.is_some_and(|c| c.gone.is_none());
                // (from the one held back by `card::RAISE_GAP`, if any, so fast touches still go round)
                let now = self.raised.1.unwrap_or(self.door);
                let next = match all.iter().position(|&i| up && i == now) {
                    Some(k) => all[(k + 1) % all.len()],
                    None => all[0],
                };
                self.raise_card(ctx, next, t);
            }
            Some(Hit::Many(ll)) => {
                // a gathering: the Earth comes down toward it until its lights part (a card up goes away,
                // unless it changed sooner than `card::RAISE_GAP` ago: one that just rose stays rather than
                // flash the screen, and the next touch decides)
                self.put_card_away_after_gap(t);
                self.life.close_fan();
                let from = self.globe.camera;
                let to = Camera {
                    lon: ll.lon,
                    lat: ll.lat,
                    zoom: (from.zoom * 2.6).min(self.globe.hand.max_zoom),
                    roll: from.roll,
                };
                self.fly_to(to, t);
                self.strike(2, 0.18, 0.0);
            }
            None if self.life.pinprick_at(&self.globe, at).is_some() => {
                // a pinprick: the Earth comes down to it until it is a light (`doors/dozen.rs`)
                self.down_to_pinprick(at, t);
            }
            None => {
                // something happens anywhere: a soft ring where the finger was, and the nearest light answers;
                // a card up goes away, a fan closes
                self.put_card_away(t);
                self.life.close_fan();
                if let Some(ll) = self.globe.unproject(at[0], at[1]) {
                    self.life.ring(ll, t);
                    let pan = ((at[0] / ctx.points()[0]) * 2.0 - 1.0) as f32;
                    self.strike(-3, 0.16, pan * 0.5);
                    if let Some(n) = self.life.nearest(&self.globe, at) {
                        self.life.glint(n, t + 0.25);
                    }
                }
            }
        }
    }

    /// The Earth brought down to the pinprick under `at` until it is a light.
    fn down_to_pinprick(&mut self, at: [f64; 2], t: f64) {
        let Some(i) = self.life.pinprick_at(&self.globe, at) else {
            return;
        };
        self.put_card_away(t);
        self.life.close_fan();
        let ([lon, lat], from) = (self.life.at(i), self.globe.camera);
        let to = Camera {
            lon,
            lat,
            zoom: from
                .zoom
                .max(self.life.opens_at(i))
                .min(self.globe.hand.max_zoom),
            roll: from.roll,
        };
        self.fly_to(to, t);
        self.strike(2, 0.18, 0.0);
    }

    /// Light `i` was touched: it stirs and rings, and its card rises (`show_card`), at once or, sooner than
    /// `card::RAISE_GAP` after the last card rose, once that time is up.
    pub(crate) fn raise_card(&mut self, ctx: &mut Ctx, i: usize, t: f64) {
        self.life.stir(i, t);
        self.life.tried(i);
        let pan = ((self.life.spot(&self.globe, i).0[0] / ctx.points()[0]) * 2.0 - 1.0) as f32;
        self.strike(self.life.doors[i].degree, 0.32, pan * 0.6);
        self.strike(self.life.doors[i].degree + 5, 0.12, pan * 0.6);
        ctx.haptic();
        if self.card.is_some_and(|c| c.gone.is_none()) && self.door == i {
            self.raised.1 = None;
            // (its card is up already: no card was found now, so the next is found by its light unless said)
            self.tally.notes.found = toy_kit::play::Found::default();
            return;
        }
        // (cards rise at most every `card::RAISE_GAP`, so lights hopped fast don't flash the screen; a clock
        // gone back counts as the time being up)
        if (0.0..card::RAISE_GAP).contains(&(t - self.raised.0)) {
            self.raised.1 = Some(i);
            return;
        }
        self.show_card(ctx, i, t);
    }

    /// A card held back by `card::RAISE_GAP` rises once the time is up, if the Earth is still in front.
    pub(crate) fn raise_held_card(&mut self, ctx: &mut Ctx, t: f64) {
        let Some(i) = self.raised.1 else { return };
        if !matches!(self.state, State::Atlas) {
            self.raised.1 = None;
        } else if !(0.0..card::RAISE_GAP).contains(&(t - self.raised.0)) {
            self.raised.1 = None;
            if !(self.card.is_some_and(|c| c.gone.is_none()) && self.door == i) {
                self.show_card(ctx, i, t);
            }
        }
    }

    /// Light `i`'s toy is made and its card rises with the toy going in it; the Earth turns so the light sits
    /// above the card.
    fn show_card(&mut self, ctx: &mut Ctx, i: usize, t: f64) {
        self.raised.1 = None;
        // (a toy needing what this GPU lacks, compute or storage on OpenGL ES, is refused here, out loud,
        // rather than opened black)
        let gpu = ctx.gpu.clone();
        let (opened, refused, late) = gpu.checked(|| (self.life.doors[i].open)(ctx, &self.assets));
        // (or the toy said so itself: a limit it needs, found before it left the work to a Later)
        let gpu_refused = refused.is_some()
            || opened
                .as_ref()
                .err()
                .is_some_and(|e| e.downcast_ref::<toy_kit::gpu::CantMake>().is_some());
        let opened = match refused {
            Some(e) => Err(anyhow::anyhow!("this GPU can't make it: {e}")),
            None => opened,
        };
        let mut room = match opened {
            Ok(r) => r,
            Err(e) if toy_kit::not_yet(&e) => {
                // (on the web, the page still fetching the toy's own data: its card rises once it has come,
                // asked again every `card::RAISE_GAP` as a card held back is)
                self.raised = (t, Some(i));
                return;
            }
            Err(e) => {
                toy_kit::log(&format!(
                    "terra: {} did not open: {e:#}",
                    self.life.doors[i].id
                ));
                if gpu_refused {
                    self.refused = Some((self.life.doors[i].name, t));
                }
                let what = if gpu_refused { "gpu" } else { "error" };
                self.tally.notes.trouble(self.life.doors[i].id, what);
                return;
            }
        };
        room.settings(ctx.night, ctx.reduce_motion);
        self.room_sound.play(room.synth());
        // (another card up gives way at once, one toy held at a time: the new toy takes its picture and words
        // where it is, without the card falling and rising again, which flashed the screen: `card::RAISE_GAP`)
        let up = self.card.filter(|c| c.gone.is_none());
        self.room = Some(room);
        self.door = i; // (before its warming: a refusal there names this toy, `refuse_late`)
        self.warming = Default::default();
        self.warming.late_error = late;
        self.tally
            .notes
            .raised(self.life.doors[i].id, toy_kit::wall_clock());
        self.warm_room(t, true);
        let Some(r) = self.room.as_mut() else {
            return; // (refused as it warmed: `refuse_late`)
        };
        r.update(t);
        self.card = Some(up.unwrap_or(Up { t0: t, gone: None }));
        self.raised.0 = t; // (only a card that came: a toy refused uses up no time)
        self.bring_above_card(ctx, i, t);
    }

    /// A toy that could not open, said for a few seconds where the info's caption goes (`Toy::notice`).
    pub(crate) fn refusal(&self) -> Option<String> {
        let (name, t0) = self.refused?;
        (self.t - t0 < 4.0).then(|| format!("{name} can't run on this device."))
    }

    /// Turns the Earth so light `i` sits in the open part of the screen above the card, at the zoom it is at.
    fn bring_above_card(&mut self, ctx: &Ctx, i: usize, t: f64) {
        let pts = ctx.points();
        let (o, want) = card::open(pts, self.text);
        let (p, _) = self.life.spot(&self.globe, i);
        // already well placed (in the open, and facing the reader rather than at the Earth's rim): leave it be
        let d = self.globe.disc();
        let rim = (p[0] - d.cx).hypot(p[1] - d.cy) / d.r.max(1.0);
        if p[0] > o[0] && p[0] < o[2] && p[1] > o[1] && p[1] < o[3] && rim < 0.7 {
            return;
        }
        let at = self.life.at(i);
        let to = aim(d, self.globe.camera.zoom, at, within(d, o, want));
        self.fly_to(to, t);
    }

    pub(crate) fn fly_to(&mut self, to: Camera, t: f64) {
        let from = self.globe.camera;
        let (a, b) = (
            LonLat::new(from.lon, from.lat).to_xyz(),
            LonLat::new(to.lon, to.lat).to_xyz(),
        );
        let w = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
            .clamp(-1.0, 1.0)
            .acos();
        let dur = if self.reduce_motion {
            0.01
        } else {
            0.6 + 0.4 * w + 0.2 * (to.zoom / from.zoom).ln().abs()
        };
        self.flight = Some(Flight {
            from,
            to,
            t0: t,
            dur,
        });
    }

    /// The card's picture grows to the glass: in.
    pub(crate) fn open_card(&mut self, t: f64) {
        if self.room.is_none() || !matches!(self.state, State::Atlas) {
            return;
        }
        // (the card shown is the reader's choice: a light touched just before doesn't take its place)
        self.raised.1 = None;
        self.tally.notes.go_in(toy_kit::wall_clock());
        // (a toy still warming goes in once it is ready: `warm_room`)
        if self.room.as_ref().is_some_and(|r| !r.ready()) {
            self.warming.go_in = true;
            return;
        }
        self.flight = None;
        // the Earth's other fingers are let go, so its hand is not left holding one
        for (id, (at, _, _)) in std::mem::take(&mut self.downs) {
            self.globe.pointer(PointerEvent {
                id,
                phase: Phase::Cancel,
                x: at[0],
                y: at[1],
                t,
            });
        }
        self.card_finger = None;
        self.strike(self.life.doors[self.door].degree + 2, 0.14, 0.0);
        self.state = State::Opening { t0: t };
    }

    /// `put_card_away`, unless the card changed (rose, or a toy took it) sooner than `card::RAISE_GAP` ago.
    /// A card held back and a touch that asked to go in are let go either way.
    fn put_card_away_after_gap(&mut self, t: f64) {
        let up = self.card.is_some_and(|c| c.gone.is_none());
        if up && (0.0..card::RAISE_GAP).contains(&(t - self.raised.0)) {
            self.raised.1 = None;
            self.warming.go_in = false;
        } else {
            self.put_card_away(t);
        }
    }

    /// The card falls away and its toy is let go.
    pub(crate) fn put_card_away(&mut self, t: f64) {
        // (a touch that asked to go in while the toy warmed no longer does, nor a card held back rises)
        self.warming.go_in = false;
        self.raised.1 = None;
        if let Some(c) = self.card.as_mut() {
            if c.gone.is_none() {
                c.gone = Some(t);
                // (a card falling is a change of the screen too: the next rises `card::RAISE_GAP` after it,
                // so a gathering's light and another's touched in turn don't drop and raise a card each time)
                self.raised.0 = t;
            }
        }
    }

    /// Back while the card still grows: it shrinks back from where it got to, the toy never settled in.
    pub(crate) fn turn_back(&mut self, t: f64) {
        let (g, _) = self.growth();
        self.strike(self.life.doors[self.door].degree - 5, 0.18, 0.0);
        let u = card::ease_out_at(1.0 - g);
        // (the touch that asked to go in is over: a later one on the card times its own wait)
        self.tally.notes.turned_back();
        self.state = State::Closing {
            t0: t - u * self.grow_time(false),
        };
    }

    /// Back toward the Earth: the toy shrinks into its card, which stays up over the Earth where the reader was.
    pub(crate) fn leave(&mut self, ctx: &mut Ctx, t: f64) {
        // (a toy come back to on a third day joins the reader's constellation as they come out of it)
        self.life.keep(&self.tally);
        self.strike(self.life.doors[self.door].degree - 5, 0.18, 0.0);
        ctx.haptic();
        // the toy lets go of every finger still on it, and its demo stops (it would play on into the Earth)
        if let Some(r) = self.room.as_mut() {
            for (id, at) in self.inside_fingers.drain() {
                r.pointer(PointerEvent {
                    id,
                    phase: Phase::Cancel,
                    x: at[0],
                    y: at[1],
                    t,
                });
            }
        }
        self.inside_fingers.clear();
        ctx.hide_info();
        self.pinch = None;
        self.earth_finger = None;
        self.card = Some(Up {
            t0: t - card::RISE,
            gone: None,
        });
        self.state = State::Closing { t0: t };
        self.tally.end();
        self.tally.closing(toy_kit::wall_clock());
    }

    /// Each frame on the Earth: a flight under way, the slow turn, and a card going away.
    pub(crate) fn atlas_step(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.catch_step(ctx, t);
        self.life.keep_fan_in_view(&self.globe);
        if let Some(f) = self.flight {
            let u = (t - f.t0) / f.dur;
            self.globe.camera = fly(f.from, f.to, u.min(1.0));
            if u >= 1.0 {
                self.flight = None;
            }
        } else if self.card.is_none() {
            self.drift_step(ctx, t, dt);
        }
        if let Some(Up { gone: Some(t1), .. }) = self.card {
            if t - t1 >= card::RISE {
                self.tally.notes.card_gone(toy_kit::wall_clock());
                self.card = None;
                self.room = None;
                self.room_sound.level(0.0);
                self.room_sound.play(None);
                self.veil.target = None;
            }
        }
        // a tagline at the top while the Earth is left alone: no card, no flight, no finger, a few still seconds;
        // not while the first launch's demo or a passage is about to raise a card (the line would only flash)
        let alone = self.introduced
            && self.auto.is_none_or(|(_, _, step)| step == 3)
            && self.card.is_none()
            && self.flight.is_none()
            && self.downs.is_empty()
            && t - self.last_touch >= crate::words::TAGLINE_AFTER;
        self.tagline.step(alone, toy_kit::wall_clock());
    }

    /// Left alone, the Earth turns slowly under the reader (west to east, as it does), lingering where its
    /// lights face the reader and crossing the empty sea between them more briskly, so a minute's look never
    /// turns them all away (painting-company row 246: untouched, the opening had turned to bare Pacific by 40 s).
    fn drift_step(&mut self, ctx: &Ctx, t: f64, dt: f64) {
        if self.reduce_motion || self.globe.hand.busy() || !self.downs.is_empty() {
            return;
        }
        let k = ease((t - self.last_touch - 4.0) / 3.0);
        let [w, h] = ctx.points();
        let seen: f64 = self
            .life
            .shown(&self.globe)
            .iter()
            .filter(|s| s.facing > 0.35)
            .map(|s| {
                // a light counts the more the nearer the middle of the screen it is
                let dx = (s.at[0] / w - 0.5).abs() * 2.0;
                let dy = (s.at[1] / h - 0.5).abs() * 2.0;
                (1.0 - dx.max(dy)).clamp(0.0, 1.0).sqrt() * s.doors.len() as f64
            })
            .sum();
        let want = 1.6 * (2.6 / (1.0 + 1.3 * seen)).clamp(0.3, 2.6);
        self.drift += (want - self.drift) * (dt / 3.0).min(1.0);
        self.globe.camera.lon -= self.drift * k * dt;
    }
}

/// `want` moved toward the Earth's centre until it is well inside its disc (a light near the rim is seen
/// edge on), and kept inside the open part `o`.
pub(crate) fn within(d: Disc, o: [f64; 4], want: [f64; 2]) -> [f64; 2] {
    // into the open part first (a guarded clamp: on a small window the part can be thin), then toward the
    // centre, so the spot is never past the reach however the open part lies
    let inside = |v: f64, lo: f64, hi: f64| {
        if lo < hi {
            v.clamp(lo, hi)
        } else {
            (lo + hi) / 2.0
        }
    };
    let x = inside(want[0], o[0] + 20.0, o[2] - 20.0);
    let y = inside(want[1], o[1] + 20.0, o[3] - 20.0);
    // well inside the disc; where the open part lies wholly past that (a small phone at a large text size),
    // as far as its nearest edge, up to where a light is still seen fairly (0.85 of the radius)
    let nearest = [
        d.cx.clamp(o[0] + 20.0, (o[2] - 20.0).max(o[0] + 20.0)),
        d.cy.clamp(o[1] + 20.0, (o[3] - 20.0).max(o[1] + 20.0)),
    ];
    let reach = (nearest[0] - d.cx)
        .hypot(nearest[1] - d.cy)
        .clamp(0.72 * d.r, 0.85 * d.r);
    let (dx, dy) = (x - d.cx, y - d.cy);
    let k = (reach / dx.hypot(dy).max(1e-9)).min(1.0);
    [d.cx + dx * k, d.cy + dy * k]
}

/// The camera (at `zoom`, unrolled) that shows the place `at` ([lon, lat]) at `want` (points) on `disc`: from
/// the place at the centre, stepped toward it through the globe's own projection, so a light far off the
/// centre (beside a card on a phone on its side) and far north or south lands where it is asked, as near as
/// the Earth's disc allows.
pub(crate) fn aim(disc: Disc, zoom: f64, at: [f64; 2], want: [f64; 2]) -> Camera {
    let place = LonLat::new(at[0], at[1]);
    let mut to = Camera::new(at[0], at[1], zoom);
    let seen = |c: &Camera| disc.project(c, place).0;
    for _ in 0..30 {
        let p = seen(&to);
        let (ex, ey) = (want[0] - p[0], want[1] - p[1]);
        if ex.hypot(ey) < 0.5 {
            break;
        }
        // Newton's step on how the light moves with the camera's longitude and latitude (a degree each)
        let step = |dlon: f64, dlat: f64| {
            let q = seen(&Camera::new(
                to.lon + dlon,
                (to.lat + dlat).clamp(-89.0, 89.0),
                zoom,
            ));
            [q[0] - p[0], q[1] - p[1]]
        };
        let (a, b) = (step(1.0, 0.0), step(0.0, 1.0));
        let det = a[0] * b[1] - b[0] * a[1];
        if det.abs() < 1e-9 {
            break;
        }
        let dlon = (ex * b[1] - b[0] * ey) / det;
        let dlat = (a[0] * ey - ex * a[1]) / det;
        to.lon += dlon.clamp(-15.0, 15.0);
        to.lat = (to.lat + dlat.clamp(-15.0, 15.0)).clamp(-89.0, 89.0);
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doors::doors;
    use toy_kit::gpu::View;

    #[test]
    fn every_light_is_brought_into_the_open_beside_or_above_its_card() {
        for pts in [
            [667.0, 375.0],
            [932.0, 430.0],
            [896.0, 414.0],
            [390.0, 844.0],
            [375.0, 667.0],
            [1280.0, 720.0],
            [400.0, 400.0],
        ] {
            for text in [1.0, 1.7] {
                for zoom in [1.0, crate::opening_zoom(pts)] {
                    let disc = View::layout(
                        pts[0] as u32,
                        pts[1] as u32,
                        1.0,
                        Camera::new(0.0, 0.0, zoom),
                    );
                    let (o, want) = card::open(pts, text);
                    let want = within(disc, o, want);
                    for d in doors() {
                        let cam = aim(disc, zoom, d.at, want);
                        let (p, facing) = disc.project(&cam, LonLat::new(d.at[0], d.at[1]));
                        let what =
                            format!("{} on {pts:?} at text {text}, zoom {zoom}: {p:?}", d.id);
                        assert!(facing > 0.3, "{what}: facing {facing}");
                        // (inside the polar circles, or wherever the camera is already looking from the
                        // pole, a light comes only so far from it, as the camera can't look past it: on a
                        // small screen with a tall card, the Antarctic's or Kerguelen's can stay under the card)
                        // (and a window too small for a card with Earth above it is only kept from
                        // panicking and from turning the light away)
                        if d.at[1].abs() > 66.0 || cam.lat.abs() > 88.9 || pts == [400.0, 400.0] {
                            continue;
                        }
                        // in the open, or (where the open part lies past what the Earth can show fairly:
                        // a small phone at the largest text, pinched out) just short of it, clear of the card
                        let c = card::shape(pts, text).card;
                        let (x, y) = (p[0], p[1]);
                        let open = x > o[0] && x < o[2] && y > o[1] && y < o[3];
                        // (16 points clear: Waitomo's light, at 38° S, comes to 18 above the card at zoom 1 with
                        // the largest text, as far up as the whole Earth in view lets it)
                        let clear = (y > o[1] && y < c[1] - 16.0) || (x > o[0] && x < c[0] - 16.0);
                        assert!(open || clear, "{what}, open {o:?}, card {c:?}");
                    }
                }
            }
        }
    }
}
