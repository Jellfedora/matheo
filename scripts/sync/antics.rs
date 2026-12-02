/// Mathéo's own antics, put over the physics taken from Ronnie (Ronnie's Mathéo has none): now and
/// then a parachute when he falls from high, dust where he lands and slides, squashed and wobbling
/// as he lands, his eyes wide in the air, leaning back as he slides.
#[derive(Default)]
struct Antics {
    /// Last frame: in the air, and how fast he fell.
    air: bool,
    vy: f32,
    /// This fall's draw for a parachute made (once a fall).
    drawn: bool,
    chute: Option<Chute>,
    /// Dust puffs: where, since when, drifting which way.
    puffs: Vec<(Pos2, Instant, f32)>,
    /// The last puff while sliding.
    slid: Option<Instant>,
    /// Landed: when, how hard (0 to 1).
    landed: Option<(Instant, f32)>,
    seed: u64,
    /// Breathing out: the little clouds of air from his mouth (where, since when, drifting which
    /// way), the last one when.
    blown: Vec<(Pos2, Instant, f32)>,
    blew: Option<Instant>,
}

#[derive(Clone, Copy)]
enum Chute {
    /// Opening since then, his falling speed then.
    Open(Instant, f32),
    /// Landed (or caught): falling beside him since then, from where, to which side.
    Folding(Instant, Pos2, f32),
}

/// Falling from that high (points above the floor): a parachute one time in `CHUTE_ODDS`.
const CHUTE_HIGH: f32 = 260.0;
const CHUTE_ODDS: u64 = 3;
/// Under his parachute: how fast he comes down (points a second), how long it takes to open, to fold.
const CHUTE_FALL: f32 = 90.0;
const CHUTE_OPENS: f32 = 0.35;
const CHUTE_FOLDS: f32 = 0.9;
/// How long a puff of dust, a landing's wobble last.
const PUFF_LASTS: f32 = 0.55;
const WOBBLE_LASTS: f32 = 0.6;

impl Antics {
    fn roll(&mut self) -> u64 {
        if self.seed == 0 {
            self.seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1;
        }
        // xorshift
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    /// After the physics' step: the parachute opened, held or folded, the dust, the landing; `floor`
    /// where he lands. True while something of it moves.
    fn step(&mut self, plant: &mut Plant, floor: f32, dt: f32) -> bool {
        let Some(at) = plant.at else { return false };
        let moment = Instant::now();
        let held = plant.grab.is_some();
        let air = !held && at.y < floor - 0.5;
        let side = |vx: f32| if vx < 0.0 { -1.0 } else { 1.0 };
        if held {
            // Caught: his parachute drops away, a new fall draws again.
            if let Some(Chute::Open(..)) = self.chute {
                self.chute = Some(Chute::Folding(moment, at, side(plant.vx)));
            }
            self.drawn = false;
        }
        if air && plant.vy > 0.0 && !self.drawn && floor - at.y > CHUTE_HIGH {
            self.drawn = true;
            // Debug builds: `MATHEO_CHUTE=1`, each time.
            let forced = cfg!(debug_assertions) && std::env::var_os("MATHEO_CHUTE").is_some();
            if forced || self.roll().is_multiple_of(CHUTE_ODDS) {
                self.chute = Some(Chute::Open(moment, plant.vy));
            }
        }
        if air && let Some(Chute::Open(since, v0)) = self.chute {
            // Slowed down as it opens, then gently down, swaying, barely drifting.
            let age = since.elapsed().as_secs_f32();
            let open = ease_out(age / CHUTE_OPENS);
            let cap = CHUTE_FALL + (v0.max(CHUTE_FALL) - CHUTE_FALL) * (1.0 - open);
            plant.vy = plant.vy.min(cap);
            plant.vx *= (-1.8 * dt).exp();
            plant.spin = 0.0;
            let tau = std::f32::consts::TAU;
            let mut tilt = plant.tilt.rem_euclid(tau);
            if tilt > std::f32::consts::PI {
                tilt -= tau;
            }
            let sway = 0.16 * (age * 2.4).sin();
            plant.tilt = tilt + (sway - tilt) * (1.0 - (-6.0 * dt).exp());
        }
        // Down on the floor: squashed (wobbling), dust, the parachute folding beside him.
        if self.air && !air && !held {
            let soft = matches!(self.chute, Some(Chute::Open(..)));
            if self.vy > 350.0 || soft {
                self.landed = Some((moment, if soft { 0.35 } else { (self.vy / 2200.0).clamp(0.3, 1.0) }));
            }
            if self.vy > 700.0 || soft {
                let n = if soft { 4 } else { 3 + (self.vy / 900.0).min(3.0) as usize };
                for k in 0..n {
                    let way = if k % 2 == 0 { -1.0 } else { 1.0 };
                    let off = 6.0 + (self.roll() % 12) as f32;
                    let drift = way * (0.6 + (self.roll() % 10) as f32 / 10.0);
                    self.puffs.push((at + Vec2::new(way * off, -2.0), moment, drift));
                }
            }
            if soft {
                let way = if self.roll().is_multiple_of(2) { -1.0 } else { 1.0 };
                self.chute = Some(Chute::Folding(moment, at, way));
            }
            self.drawn = false;
        }
        // Sliding along the floor: dust behind him, leaning back.
        if !air && !held && plant.vx.abs() > 120.0 {
            if self.slid.is_none_or(|t| t.elapsed() >= Duration::from_millis(60)) {
                self.slid = Some(moment);
                let back = -side(plant.vx);
                self.puffs.push((at + Vec2::new(back * 10.0, -2.0), moment, back * 0.5));
            }
            let tau = std::f32::consts::TAU;
            let up = (plant.tilt / tau).round() * tau;
            if (plant.tilt - up).abs() < 0.5 {
                let lean = -(plant.vx / 1800.0).clamp(-0.35, 0.35);
                plant.tilt += (up + lean - plant.tilt) * (1.0 - (-12.0 * dt).exp());
            }
        }
        self.puffs.retain(|p| p.1.elapsed().as_secs_f32() < PUFF_LASTS);
        if self.chute.is_some_and(|c| matches!(c, Chute::Folding(t, ..) if t.elapsed().as_secs_f32() >= CHUTE_FOLDS)) {
            self.chute = None;
        }
        if self.landed.is_some_and(|(t, _)| t.elapsed().as_secs_f32() >= WOBBLE_LASTS) {
            self.landed = None;
        }
        self.air = air;
        self.vy = plant.vy;
        // Breathing out (with you, or showing it): little clouds of air from his mouth.
        let out = match plant.tip {
            Some((Said::Own(Own::Breathe), since)) => breath(since.elapsed().as_secs_f32()).is_some_and(|(_, breathing_in, _, full)| !breathing_in && full > 0.15),
            tip => gesture(tip).is_some_and(|(g, t)| pose(g, t).puff),
        };
        if out && !air && !held && self.blew.is_none_or(|t| t.elapsed() >= Duration::from_millis(BLOW_EVERY)) {
            self.blew = Some(moment);
            let way = if self.roll().is_multiple_of(2) { -1.0 } else { 1.0 };
            let drift = way * (0.3 + (self.roll() % 10) as f32 / 20.0);
            self.blown.push((at - Vec2::new(0.0, 9.0), moment, drift));
        }
        self.blown.retain(|b| b.1.elapsed().as_secs_f32() < BLOWN_LASTS);
        let acting = matches!(plant.tip, Some((Said::Own(Own::Breathe | Own::Back), _))) || plant.tip.is_some_and(|(said, _)| gesture_of(said).is_some());
        acting || self.chute.is_some() || !self.puffs.is_empty() || !self.blown.is_empty() || self.landed.is_some()
    }

    /// His look with the antics: eyes wide in the air (but calm under his parachute), squashed and
    /// wobbling as he lands.
    fn dress(&self, mut look: Look, plant: &Plant) -> Look {
        let speed = Vec2::new(plant.vx, plant.vy).length();
        if self.air && !matches!(self.chute, Some(Chute::Open(..))) && speed > 400.0 && !look.dizzy {
            look.held = true;
        }
        // What he says, acted: breathing with you (taller breathing in, his leaves up), what he
        // advises shown (see `gesture`), hopping, glad, to see you back.
        let upright = look.tilt.abs() < 0.3 && self.landed.is_none();
        if upright && let Some((g, t)) = gesture(plant.tip) {
            let p = pose(g, t);
            look.squash = p.squash;
            // Stretched or squashed onto his foot, not around his middle.
            look.hop += p.lift - 20.0 * p.squash;
            look.tilt += p.lean;
            look.reach = p.reach;
            if p.wave != 0.0 {
                look.wave = p.wave;
            }
            if let Some(gaze) = p.gaze {
                look.gaze = gaze;
            }
            look.glad |= p.closed;
        }
        match plant.tip {
            Some((Said::Own(Own::Breathe), since)) if upright => {
                // Full of air: taller, wider at the top, his leaves up, his eyes closed with pleasure.
                if let Some((_, _, _, full)) = breath(since.elapsed().as_secs_f32()) {
                    let w = -0.2 * full;
                    look.squash = w;
                    look.hop -= 20.0 * w;
                    look.reach = 0.7 * full;
                    look.glad = full > 0.5;
                }
            }
            Some((Said::Own(Own::Back), since)) => {
                look.glad = true;
                let t = since.elapsed().as_secs_f32();
                if upright && t < 1.5 {
                    look.hop += (t * 9.0).sin().abs() * 9.0 * (1.0 - t / 1.5);
                }
            }
            _ => {}
        }
        if let Some((since, hard)) = self.landed {
            let w = wobble(since.elapsed().as_secs_f32(), hard);
            if look.tilt.abs() < 0.3 && w.abs() > look.squash.abs() {
                look.squash = w;
                // Squashed onto his foot, not around his middle.
                look.hop -= 20.0 * w;
            }
        }
        look
    }
}

/// 0 to 1, a little past 1 then back (an opening that overshoots).
fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    let c = 1.70158;
    1.0 + (c + 1.0) * t * t * t + c * t * t
}

/// A landing's squash `age` seconds after, `hard` (0 to 1): flat at once, then stretched, squashed
/// again, less and less.
fn wobble(age: f32, hard: f32) -> f32 {
    if age >= WOBBLE_LASTS {
        return 0.0;
    }
    0.32 * hard * (-age * 7.0).exp() * (age * 22.0).cos()
}

/// What his antics put behind him (his parachute) and in front (the dust), Mathéo standing at
/// `foot` as `paint_matheo_as` draws him with `look`.
fn paint_antics_behind(painter: &egui::Painter, antics: &Antics, foot: Pos2, size: f32, look: Look, origin: Vec2) {
    let u = size / 70.0;
    match antics.chute {
        Some(Chute::Open(since, _)) => paint_chute(painter, foot, u, look, ease_out(since.elapsed().as_secs_f32() / CHUTE_OPENS)),
        Some(Chute::Folding(since, from, way)) => {
            let f = (since.elapsed().as_secs_f32() / CHUTE_FOLDS).min(1.0);
            // Falling to his side, tipping over, flattening, fading.
            let center = from - origin + Vec2::new(way * 46.0 * f, -98.0 + 92.0 * f * f) * u;
            let (sin, cos) = (way * 1.3 * f).sin_cos();
            let (w, h) = (1.0 + 0.25 * f, 1.0 - 0.8 * f);
            let map = |x: f32, y: f32| {
                let v = Vec2::new(x * w, y * h) * u;
                center + Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
            };
            paint_canopy(painter, &map, 1.0, ((1.0 - f.powf(1.5)) * 255.0) as u8, u);
        }
        None => {}
    }
}

fn paint_antics_front(painter: &egui::Painter, antics: &Antics, size: f32, origin: Vec2) {
    let u = size / 70.0;
    for &(at, since, way) in &antics.puffs {
        let f = since.elapsed().as_secs_f32() / PUFF_LASTS;
        let c = at - origin + Vec2::new(way * 16.0 * f, -9.0 * f) * u;
        let alpha = (120.0 * (1.0 - f)) as u8;
        painter.circle_filled(c, (3.0 + 6.0 * f) * u, Color32::from_rgba_unmultiplied(205, 195, 180, alpha));
    }
    // His breath: little clouds rising, swelling, fading.
    for &(at, since, way) in &antics.blown {
        let f = since.elapsed().as_secs_f32() / BLOWN_LASTS;
        let c = at - origin + Vec2::new(way * 22.0 * f + (f * 9.0).sin() * 1.5, -26.0 * f) * u;
        let alpha = (150.0 * (1.0 - f) * (f * 8.0).min(1.0)) as u8;
        painter.circle_filled(c, (1.8 + 4.5 * f) * u, Color32::from_rgba_unmultiplied(225, 238, 255, alpha));
        painter.circle_stroke(c, (1.8 + 4.5 * f) * u, Stroke::new(0.8 * u, Color32::from_rgba_unmultiplied(150, 185, 225, alpha)));
    }
}

/// What he shows of what he advises (Ronnie's Mathéo only says it): moving, sitting up, the eyes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gesture {
    /// A few steps on the spot, waddling.
    Walk,
    /// Marching on the spot, knees up: higher hops.
    Knees,
    /// Up on his toes and down again.
    Toes,
    /// His leaves up to the sky, stretching tall.
    Reach,
    /// Rolling his shoulders, round and round.
    Roll,
    /// His shoulders up to his ears, held, let go.
    Shrug,
    /// His head to one side, then the other.
    Neck,
    /// Slumped, sitting up straight, then up towards the sun.
    SitUp,
    /// Looking far away, to one side then the other, then his eyes closed.
    Far,
    /// Breathing in deeply, then puffing out.
    Breathe,
    /// A leaf shaken, one side then the other.
    Wrists,
    /// His leaves going round like a windmill.
    Windmill,
}

/// The gestures of his moving advice, in `matheo_moves`' order (the same in each language).
const MOVES: [Gesture; 15] = [
    Gesture::Walk,
    Gesture::Reach,
    Gesture::Roll,
    Gesture::Far,
    Gesture::Neck,
    Gesture::SitUp,
    Gesture::Walk,
    Gesture::Breathe,
    Gesture::Wrists,
    Gesture::Toes,
    Gesture::Knees,
    Gesture::Shrug,
    Gesture::Walk,
    Gesture::Windmill,
    Gesture::Walk,
];

/// A gesture shown all along at first (seconds), then a while (`GESTURE_AGAIN`) every
/// `GESTURE_EVERY` as long as his bubble stays.
const GESTURE_FIRST: f32 = 16.0;
const GESTURE_EVERY: f32 = 12.0;
const GESTURE_AGAIN: f32 = 6.0;
/// His breath: a little cloud every that many milliseconds breathing out, each lasting (seconds).
const BLOW_EVERY: u64 = 170;
const BLOWN_LASTS: f32 = 1.3;

/// The gesture going with what his bubble says, if any: his moving advice, sitting up, the eyes.
fn gesture_of(said: Said) -> Option<Gesture> {
    match said {
        // His advice in turns: water (even), moving (odd), as `matheo_tip` picks them.
        Said::Tip(k) if k % 2 == 1 => Some(MOVES[k / 2 % MOVES.len()]),
        Said::Own(Own::Posture) => Some(Gesture::SitUp),
        Said::Own(Own::Eyes) => Some(Gesture::Far),
        _ => None,
    }
}

/// The gesture he shows with his bubble (`tip`), and how far into it (seconds); none between two.
fn gesture(tip: Option<(Said, Instant)>) -> Option<(Gesture, f32)> {
    let (said, since) = tip?;
    let g = gesture_of(said)?;
    let t = since.elapsed().as_secs_f32();
    let at = if t < GESTURE_FIRST { t } else { (t - GESTURE_FIRST) % GESTURE_EVERY };
    (t < GESTURE_FIRST || at < GESTURE_AGAIN).then_some((g, at))
}

/// What a gesture does to him: lifted (points), stretched (below 0) or squashed, leaning (radians),
/// his leaves raised (0 to 1), a leaf waved (which side), where his eyes look, closed, breathing out.
#[derive(Clone, Copy, Default, Debug)]
struct Pose {
    lift: f32,
    squash: f32,
    lean: f32,
    reach: f32,
    wave: f32,
    gaze: Option<Vec2>,
    closed: bool,
    puff: bool,
}

/// From 0 at `a` to 1 at `b` (seconds), smoothly.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Gesture `g`, `t` seconds into it.
fn pose(g: Gesture, t: f32) -> Pose {
    use std::f32::consts::{PI, TAU};
    let rest = Pose::default();
    match g {
        Gesture::Walk | Gesture::Knees => {
            // A step each half: up on one side, then on the other.
            let step = (t * PI * 2.2).sin();
            let (high, lean) = if g == Gesture::Knees { (10.0, 0.05) } else { (4.5, 0.1) };
            Pose { lift: high * step.abs(), squash: -0.05 * step.abs(), lean: lean * step, ..rest }
        }
        Gesture::Toes => {
            let up = (1.0 - (t * TAU / 1.1).cos()) / 2.0;
            Pose { lift: 9.0 * up, squash: -0.1 * up, reach: 0.25 * up, ..rest }
        }
        Gesture::Reach => {
            let c = t % 4.5;
            let v = ramp(c, 0.0, 1.2) * (1.0 - ramp(c, 2.8, 4.0));
            Pose { squash: -0.2 * v, reach: v, closed: v > 0.85, ..rest }
        }
        Gesture::Roll => {
            let a = t * TAU * 0.7;
            Pose { lift: 2.5 * (1.0 + a.sin()), squash: 0.07 * a.cos(), lean: 0.05 * a.cos(), reach: 0.12 * (1.0 + a.sin()), ..rest }
        }
        Gesture::Shrug => {
            let c = t % 5.0;
            let v = ramp(c, 0.0, 0.5) * (1.0 - ramp(c, 3.0, 3.3));
            // Let go: a little bounce, and « ahhh ».
            let bounce = if c > 3.2 { 0.1 * (-(c - 3.2) * 6.0).exp() * ((c - 3.2) * 18.0).cos() } else { 0.0 };
            let shiver = if v > 0.9 { (t * 40.0).sin() * 0.012 } else { 0.0 };
            Pose { lift: 5.0 * v, squash: -0.08 * v + bounce, lean: shiver, reach: 0.45 * v, closed: (3.2..4.6).contains(&c), ..rest }
        }
        Gesture::Neck => {
            let s = (t * TAU / 5.0).sin();
            Pose { lean: 0.3 * s, gaze: Some(Vec2::new(s * 0.6, 0.3)), closed: s.abs() > 0.85, ..rest }
        }
        Gesture::SitUp => {
            let c = t % 6.0;
            let slump = ramp(c, 0.0, 1.0) * (1.0 - ramp(c, 1.2, 1.5));
            let straight = ramp(c, 1.2, 1.5) * (1.0 - ramp(c, 4.6, 5.6));
            let sun = ramp(c, 3.0, 3.8) * (1.0 - ramp(c, 4.6, 5.6));
            Pose { squash: 0.16 * slump - 0.08 * straight - 0.08 * sun, lean: 0.12 * slump, reach: sun, gaze: Some(Vec2::new(0.0, if slump > 0.3 { 0.8 } else { -0.4 })), closed: sun > 0.8, ..rest }
        }
        Gesture::Far => {
            let c = t % 8.0;
            let side = ramp(c, 2.7, 3.3) * 2.0 - 1.0;
            let back = 1.0 - ramp(c, 5.8, 6.3);
            Pose { lean: 0.07 * side * back, gaze: Some(Vec2::new(side * back, -0.6 * back)), closed: (6.4..7.8).contains(&c), ..rest }
        }
        Gesture::Breathe => {
            // In for 4 seconds, out for 6.
            let c = t % 10.0;
            let full = if c < 4.0 { ramp(c, 0.0, 4.0) } else { 1.0 - ramp(c, 4.0, 10.0) };
            Pose { squash: -0.2 * full, reach: 0.6 * full, closed: full > 0.5, puff: c > 4.2 && full > 0.15, ..rest }
        }
        Gesture::Wrists => Pose { wave: if ((t / 3.0) as u32).is_multiple_of(2) { 1.0 } else { -1.0 }, ..rest },
        Gesture::Windmill => {
            let a = t * TAU / 1.2;
            Pose { wave: if ((t / 0.6) as u32).is_multiple_of(2) { 1.0 } else { -1.0 }, lean: 0.06 * a.sin(), reach: 0.25 * (1.0 + a.sin()), ..rest }
        }
    }
}

/// His parachute open (`open`, 0 to 1 and a little past), its strings tied to the pot's rim, in his
/// frame (tipped over with him).
fn paint_chute(painter: &egui::Painter, foot: Pos2, u: f32, look: Look, open: f32) {
    let foot = foot - Vec2::new(0.0, look.hop);
    let pivot = foot - Vec2::new(0.0, 20.0 * u);
    let (sin, cos) = look.tilt.sin_cos();
    let at = |x: f32, y: f32| {
        let v = Vec2::new(x, y + 20.0) * u;
        pivot + Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
    };
    let o = open.max(0.05);
    let base = -36.0 - 62.0 * o.min(1.0);
    let line = Stroke::new(0.9 * u, Color32::from_rgb(90, 80, 70));
    for (rim, edge) in [(-16.0, -1.0), (-6.0, -0.34), (6.0, 0.34), (16.0, 1.0)] {
        painter.line_segment([at(rim, -32.0), at(edge * 40.0 * o, base)], line);
    }
    let map = |x: f32, y: f32| at(x * o, base + y * o);
    paint_canopy(painter, &map, 1.0, 255, u);
}

/// A parachute's canopy, 80 wide and 28 high in `map`'s units (0, 0 the middle of its edge): red and
/// white gores, its edge scalloped.
fn paint_canopy(painter: &egui::Painter, map: &dyn Fn(f32, f32) -> Pos2, _open: f32, alpha: u8, u: f32) {
    let (r, h) = (40.0, 28.0);
    let pi = std::f32::consts::PI;
    let arc = |a: f32| (r * a.cos(), -h * a.sin());
    let colors = [(230, 72, 60), (250, 244, 232)];
    let gores = 6;
    for k in 0..gores {
        let (a0, a1) = (k as f32 / gores as f32 * pi, (k + 1) as f32 / gores as f32 * pi);
        let (c0, c1) = ((r * a0.cos()), (r * a1.cos()));
        let mut points: Vec<Pos2> = (0..=4).map(|i| { let (x, y) = arc(a0 + (a1 - a0) * i as f32 / 4.0); map(x, y) }).collect();
        points.push(map(c1, 0.0));
        points.push(map((c0 + c1) / 2.0, 4.0));
        points.push(map(c0, 0.0));
        let (cr, cg, cb) = colors[k % 2];
        painter.add(egui::Shape::convex_polygon(points, Color32::from_rgba_unmultiplied(cr, cg, cb, alpha), Stroke::NONE));
    }
    let dome: Vec<Pos2> = (0..=24).map(|i| { let (x, y) = arc(i as f32 / 24.0 * pi); map(x, y) }).collect();
    painter.add(egui::Shape::line(dome, Stroke::new(1.0 * u, Color32::from_rgba_unmultiplied(140, 40, 34, alpha))));
}

/// Debug builds, with `MATHEO_GALLERY=1`: his antics, alive, above his outfits.
fn paint_antics_gallery(painter: &egui::Painter, area: Rect, now: f64) {
    let step = 130.0;
    let left = area.center().x - step;
    let y = area.center().y - 330.0;
    painter.rect_filled(Rect::from_min_max(Pos2::new(left - step / 2.0, y - 150.0), Pos2::new(left + step * 2.5, y + 40.0)), 14.0, Color32::from_rgba_unmultiplied(30, 32, 40, 200));
    let base = Look::default();
    let t = (now % 2.0) as f32;
    let label = |foot: Pos2, text: &str| {
        painter.text(foot + Vec2::new(0.0, 22.0), egui::Align2::CENTER_CENTER, text, FontId::proportional(13.0), Color32::from_rgb(235, 235, 240));
    };
    // Under his parachute, swaying, opening again every four seconds.
    let foot = Pos2::new(left, y);
    let look = Look { tilt: 0.16 * (now as f32 * 2.4).sin(), ..base };
    paint_chute(painter, foot, 1.0, look, ease_out((now % 4.0) as f32 / CHUTE_OPENS));
    paint_matheo_as(painter, foot, MATHEO_H, now, look);
    label(foot, "Parachute");
    // Landing hard.
    let foot = Pos2::new(left + step, y);
    let w = wobble(t, 1.0);
    paint_matheo_as(painter, foot, MATHEO_H, now, Look { squash: w, hop: -20.0 * w, ..base });
    label(foot, "Atterrissage");
    // In the air.
    let foot = Pos2::new(left + step * 2.0, y);
    paint_matheo_as(painter, foot, MATHEO_H, now, Look { held: true, tilt: (now as f32 * 5.0) % std::f32::consts::TAU, ..base });
    label(foot, "En vol");
}

/// How he arrives at each start, at random: under his parachute from up high, or popping out of
/// the bottom of the screen with a bomp.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Entrance {
    Chute,
    Pop,
}

impl Entrance {
    /// This start's (debug builds: `MATHEO_ENTRANCE=chute|pop`).
    fn now() -> Entrance {
        if cfg!(debug_assertions)
            && let Ok(forced) = std::env::var("MATHEO_ENTRANCE")
        {
            return if forced.eq_ignore_ascii_case("pop") { Entrance::Pop } else { Entrance::Chute };
        }
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        if (nanos / 1000).is_multiple_of(2) { Entrance::Chute } else { Entrance::Pop }
    }
}

/// Popping out of the bottom of the screen: rising from `depth` points under his place, past it
/// (`POP_JUMP` points over), falling back, then squashed and wobbling (the bomp).
const POP_RISE: f32 = 0.42;
const POP_FALL: f32 = 0.26;
const POP_SETTLE: f32 = 0.5;
const POP_JUMP: f32 = 28.0;

/// Popping out, `t` seconds in: how far under his place he's drawn, how high off it (his `hop`),
/// how squashed; None once over.
fn pop_at(t: f32, depth: f32) -> Option<(f32, f32, f32)> {
    if t < 0.0 {
        return Some((depth, 0.0, 0.0));
    }
    if t < POP_RISE {
        let f = 1.0 - (1.0 - t / POP_RISE).powi(3);
        let y = -depth + (depth + POP_JUMP) * f;
        return Some(if y < 0.0 { (-y, 0.0, -0.12 * (1.0 - f)) } else { (0.0, y, 0.0) });
    }
    let t = t - POP_RISE;
    if t < POP_FALL {
        let g = t / POP_FALL;
        return Some((0.0, POP_JUMP * (1.0 - g * g), 0.0));
    }
    let t = t - POP_FALL;
    if t < POP_SETTLE {
        let g = t / POP_SETTLE;
        return Some((0.0, 0.0, 0.26 * (1.0 - g).powf(1.5) * (g * 2.5 * std::f32::consts::PI).cos()));
    }
    None
}

#[cfg(test)]
mod entrance_tests {
    use super::{POP_FALL, POP_JUMP, POP_RISE, POP_SETTLE, pop_at};

    #[test]
    fn he_pops_out_of_the_bottom_then_bomps() {
        let depth = 150.0;
        // Hidden under the screen at first.
        assert!(pop_at(0.0, depth).is_some_and(|(below, hop, _)| below >= depth - 0.1 && hop == 0.0));
        // Over his place at the top of his jump.
        assert!(pop_at(POP_RISE, depth).is_some_and(|(below, hop, _)| below == 0.0 && (hop - POP_JUMP).abs() < 0.1));
        // Down, squashed.
        assert!(pop_at(POP_RISE + POP_FALL + 0.001, depth).is_some_and(|(below, hop, squash)| below == 0.0 && hop.abs() < 0.5 && squash > 0.2));
        assert_eq!(pop_at(POP_RISE + POP_FALL + POP_SETTLE, depth), None);
        // Never below ground once out, never NaN.
        for k in 0..200 {
            let (below, hop, squash) = pop_at(k as f32 / 150.0, depth).unwrap_or_default();
            assert!(below >= 0.0 && hop >= 0.0 && squash.is_finite());
        }
    }
}
