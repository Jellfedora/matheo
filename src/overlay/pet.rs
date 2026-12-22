//! His Christmas gift (the office Christmas, December 18): he asks whether you'd rather have a dog or
//! a cat, then a parcel stands beside him; a click opens it, and out jumps a husky puppy or a kitten.
//! It strolls along the foot of the screens, sits, naps, comes to see him, and loves being clicked.
//! It stays (his menu puts it away and back).

use super::*;
use crate::settings::Pet as Kind;

/// Unanswered, which you'd rather asked again that long after.
pub(super) const GIFT_AGAIN: Duration = Duration::from_secs(15 * 60);
/// The parcel still shut: he says so again that long after.
pub(super) const GIFT_WAITS: Duration = Duration::from_secs(45 * 60);
/// The parcel opening, from the click (seconds): shaking, the lid flying off, the pet jumping out,
/// the parcel gone.
const OPEN_SHAKE: f32 = 0.45;
pub(super) const OPEN_OUT: f32 = 0.6;
pub(super) const OPEN_END: f32 = 1.6;
/// The pet's jump out of the parcel (seconds), and how high.
const JUMP_LASTS: f32 = 0.65;
const JUMP_HIGH: f32 = 55.0;

/// The days of his gift, this year only: from December 18, 2026 (the office Christmas) to January 5,
/// 2027; unopened by then, the parcel is gone. Debug builds, `MATHEO_GIFT=1`: any day.
pub(super) fn gift_season(now: chrono::NaiveDateTime) -> bool {
    gift_days(now.date()) || gift_forced()
}

/// Debug builds, `MATHEO_GIFT=1`: his gift any day, asked at once (no quiet minutes first).
pub(super) fn gift_forced() -> bool {
    cfg!(debug_assertions) && std::env::var_os("MATHEO_GIFT").is_some()
}

fn gift_days(day: chrono::NaiveDate) -> bool {
    let from = chrono::NaiveDate::from_ymd_opt(2026, 12, 18);
    let to = chrono::NaiveDate::from_ymd_opt(2027, 1, 5);
    from.zip(to).is_some_and(|(from, to)| (from..=to).contains(&day))
}

/// Where the parcel stands beside him (its bottom's middle): on the side his can doesn't take, else
/// further on its side.
pub(super) fn gift_at(foot: Pos2, works: &[Rect]) -> Pos2 {
    let can = can_side(foot, works);
    let left = works.iter().find(|w| (w.min.x..w.max.x).contains(&foot.x)).map_or(f32::NEG_INFINITY, |w| w.min.x);
    if can > 0.0 && foot.x - 100.0 < left {
        foot + Vec2::new(100.0, 0.0)
    } else {
        foot + Vec2::new(-can * 52.0, 0.0)
    }
}

/// The parcel, to be clicked (screen points), standing at `at`.
pub(super) fn gift_rect(at: Pos2) -> Rect {
    Rect::from_center_size(at - Vec2::new(0.0, 21.0), Vec2::new(46.0, 46.0))
}

/// The parcel standing at `at` (its bottom's middle): red, a golden ribbon and its bow; `shown`
/// seconds after it came (hopping in, then wiggling now and then to be noticed); opening, `open`
/// seconds after the click (shaking, its lid flying off in sparkles, fading).
pub(super) fn paint_gift(painter: &egui::Painter, at: Pos2, shown: f32, open: Option<f32>) {
    let (angle, hop, lid, alpha) = match open {
        None => {
            let hop = (smooth(shown / 0.35) * std::f32::consts::PI).sin() * 16.0;
            let k = shown % 3.2;
            let wiggle = if shown > 0.4 && k < 0.6 { (k * 26.0).sin() * 0.11 * (1.0 - k / 0.6) } else { 0.0 };
            (wiggle, hop, 0.0, smooth(shown / 0.2))
        }
        Some(t) => {
            let shake = if t < OPEN_SHAKE { (t * 42.0).sin() * 0.1 } else { 0.0 };
            (shake, 0.0, smooth((t - OPEN_SHAKE) / 0.5), 1.0 - smooth((t - OPEN_OUT - 0.5) / (OPEN_END - OPEN_OUT - 0.5)))
        }
    };
    if alpha <= 0.0 {
        return;
    }
    let base = at - Vec2::new(0.0, hop);
    let (sin, cos) = angle.sin_cos();
    let p = |x: f32, y: f32| base + Vec2::new(x * cos - y * sin, x * sin + y * cos);
    let c = |r: u8, g: u8, b: u8| Color32::from_rgb(r, g, b).gamma_multiply(alpha);
    let quad = |a: (f32, f32), b: (f32, f32), fill: Color32| {
        painter.add(egui::Shape::convex_polygon(vec![p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), p(a.0, b.1)], fill, Stroke::NONE));
    };
    let (red, shade, gold, gold_dark) = (c(206, 48, 58), c(168, 32, 44), c(246, 198, 74), c(206, 152, 40));
    painter.add(egui::Shape::ellipse_filled(at, Vec2::new(20.0, 3.5), Color32::from_black_alpha((50.0 * alpha) as u8)));
    // The box: its shaded right side, white dots, the ribbon down its middle.
    quad((-16.0, -26.0), (16.0, 0.0), red);
    quad((7.0, -26.0), (16.0, 0.0), shade);
    for (x, y) in [(-11.0, -19.0), (-8.0, -7.0), (10.0, -15.0), (12.0, -5.0), (-12.0, -4.0)] {
        painter.circle_filled(p(x, y), 1.6, Color32::from_white_alpha((150.0 * alpha) as u8));
    }
    quad((-3.2, -26.0), (3.2, 0.0), gold);
    quad((1.6, -26.0), (3.2, 0.0), gold_dark);
    // The lid and its bow: lifted, turning, fading as it opens.
    let up = lid * 70.0;
    let turn = lid * 1.3;
    let (ls, lc) = turn.sin_cos();
    let lid_at = |x: f32, y: f32| {
        let (x, y) = (x, y + 29.0);
        p(x * lc - y * ls + lid * 18.0, x * ls + y * lc - 29.0 - up)
    };
    let lid_alpha = 1.0 - smooth((lid - 0.5) / 0.5);
    if lid_alpha > 0.0 {
        let l = |r: u8, g: u8, b: u8| Color32::from_rgb(r, g, b).gamma_multiply(alpha * lid_alpha);
        let lquad = |a: (f32, f32), b: (f32, f32), fill: Color32| {
            painter.add(egui::Shape::convex_polygon(vec![lid_at(a.0, a.1), lid_at(b.0, a.1), lid_at(b.0, b.1), lid_at(a.0, b.1)], fill, Stroke::NONE));
        };
        lquad((-18.0, -33.0), (18.0, -25.0), l(222, 64, 72));
        lquad((8.0, -33.0), (18.0, -25.0), l(186, 42, 54));
        lquad((-3.6, -33.0), (3.6, -25.0), l(246, 198, 74));
        // Two loops and their knot, two tails.
        for side in [-1.0f32, 1.0] {
            let loop_pts: Vec<Pos2> = (0..14)
                .map(|k| {
                    let a = k as f32 / 14.0 * std::f32::consts::TAU;
                    let (x, y) = (side * (6.5 + 6.0 * a.cos()), -38.5 + 3.6 * a.sin());
                    lid_at(x, y + (x * side) * -0.12)
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(loop_pts, l(246, 198, 74), Stroke::new(1.0, l(206, 152, 40))));
            painter.add(egui::Shape::convex_polygon(vec![lid_at(side * 1.0, -34.0), lid_at(side * 6.5, -28.0), lid_at(side * 3.5, -27.0)], l(232, 178, 56), Stroke::NONE));
        }
        painter.circle_filled(lid_at(0.0, -36.0), 2.8, l(232, 178, 56));
    }
    // Sparkles bursting out of it.
    if let Some(t) = open {
        let s = (t - OPEN_SHAKE) / 0.8;
        if (0.0..1.0).contains(&s) {
            for k in 0..12 {
                let a = -std::f32::consts::PI * (0.08 + 0.84 * k as f32 / 11.0);
                let d = 10.0 + 58.0 * smooth(s) * (0.7 + 0.3 * ((k * 7) % 5) as f32 / 4.0);
                let c = base + Vec2::new(a.cos() * d, -24.0 + a.sin() * d);
                let fade = 1.0 - s;
                let color = if k % 2 == 0 { Color32::from_rgb(255, 214, 90) } else { Color32::WHITE };
                let r = 3.2 * fade + 0.8;
                painter.add(egui::Shape::convex_polygon(vec![c + Vec2::new(0.0, -r * 1.6), c + Vec2::new(r * 0.45, 0.0), c + Vec2::new(0.0, r * 1.6), c + Vec2::new(-r * 0.45, 0.0)], color.gamma_multiply(fade), Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-r * 1.6, 0.0), c + Vec2::new(0.0, -r * 0.45), c + Vec2::new(r * 1.6, 0.0), c + Vec2::new(0.0, r * 0.45)], color.gamma_multiply(fade), Stroke::NONE));
            }
        }
    }
}

/// Asking which you'd rather: his bubble (as `paint_matheo_tip` draws it, `question` on top) with
/// « Dog » and « Cat » under it, the one under the pointer (`hover`) lit. The bubble, the two buttons.
pub(super) fn paint_pet_bubble(painter: &egui::Painter, foot: Pos2, question: &str, hover: Option<Pos2>, bounds: Rect, t: &crate::i18n::Strings) -> [Rect; 3] {
    let r = paint_matheo_tip(painter, foot, &format!("{question}\n\n\n"), bounds);
    let labels = [t.pet_dog, t.pet_cat].map(|l| painter.layout_no_wrap(l.to_owned(), FontId::proportional(14.0), Color32::WHITE));
    let w = labels.iter().map(|g| g.size().x).fold(0.0, f32::max) + 26.0;
    let size = Vec2::new(w, 30.0);
    let y = r.max.y - 10.0 - size.y;
    let dog = Rect::from_min_size(Pos2::new(r.center().x - size.x - 6.0, y), size);
    let cat = Rect::from_min_size(Pos2::new(r.center().x + 6.0, y), size);
    let [dog_text, cat_text] = labels;
    for (b, text, fill, lit) in [(dog, dog_text, Color32::from_rgb(112, 124, 146), Color32::from_rgb(128, 142, 166)), (cat, cat_text, Color32::from_rgb(222, 136, 58), Color32::from_rgb(238, 154, 74))] {
        let on = hover.is_some_and(|p| b.contains(p));
        painter.rect_filled(if on { b.expand(1.5) } else { b }, 15.0, if on { lit } else { fill });
        painter.galley(b.center() - text.size() / 2.0, text, Color32::WHITE);
    }
    [r, dog, cat]
}

/// What the pet is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    /// Jumping out of the parcel standing at `from`, to land `to` (x).
    Out { from: Pos2, to: f32 },
    Walk,
    /// Going to see Mathéo.
    Visit,
    Sit,
    Sleep,
}

/// His gift: a husky puppy or a kitten, strolling along the foot of the screens.
#[derive(Clone)]
pub(super) struct Pet {
    kind: Kind,
    /// Between its paws, on the floor (screen points).
    pub(super) at: Pos2,
    /// Facing right (1) or left (-1).
    face: f32,
    doing: Doing,
    since: Instant,
    until: Instant,
    /// How far it walked (its legs' step).
    stride: f32,
    /// Clicked: hopping, glad, a heart rising.
    patted: Option<Instant>,
    seed: u64,
}

impl Pet {
    /// Out of the parcel standing at `from`, jumping to its side `face`.
    pub(super) fn out(kind: Kind, from: Pos2, face: f32) -> Self {
        let mut pet = Self::new(kind, from, face);
        pet.doing = Doing::Out { from: from - Vec2::new(0.0, 22.0), to: from.x + face * 46.0 };
        pet
    }

    /// Sitting at `at`, facing `face` (at the start, beside Mathéo).
    pub(super) fn new(kind: Kind, at: Pos2, face: f32) -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1;
        let now = Instant::now();
        Self { kind, at, face, doing: Doing::Sit, since: now, until: now + Duration::from_secs(4), stride: 0.0, patted: None, seed }
    }

    fn roll(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed >> 8
    }

    /// Seconds between `a` and `b`, by chance.
    fn secs(&mut self, a: u64, b: u64) -> Duration {
        Duration::from_millis(a * 1000 + self.roll() % ((b - a) * 1000).max(1))
    }

    fn speed(&self) -> f32 {
        match self.kind {
            Kind::Dog => 52.0,
            Kind::Cat => 40.0,
        }
    }

    fn start(&mut self, doing: Doing, lasts: Duration) {
        let now = Instant::now();
        (self.doing, self.since, self.until) = (doing, now, now + lasts);
    }

    /// What next, by chance: a walk, a visit to Mathéo, sitting, a nap.
    fn next(&mut self, matheo: Option<Pos2>) {
        let r = self.roll() % 100;
        match self.doing {
            Doing::Walk | Doing::Visit => {
                if r < 55 {
                    let t = self.secs(5, 16);
                    self.start(Doing::Sit, t);
                } else if r < 72 {
                    let t = self.secs(40, 120);
                    self.start(Doing::Sleep, t);
                } else {
                    if self.roll().is_multiple_of(2) {
                        self.face = -self.face;
                    }
                    let t = self.secs(3, 8);
                    self.start(Doing::Walk, t);
                }
            }
            Doing::Out { .. } | Doing::Sit => {
                if r < 22 && matheo.is_some_and(|m| (m.x - self.at.x).abs() > 70.0) {
                    self.start(Doing::Visit, Duration::from_secs(30));
                } else if r < 88 {
                    self.face = if self.roll().is_multiple_of(2) { 1.0 } else { -1.0 };
                    let t = self.secs(3, 9);
                    self.start(Doing::Walk, t);
                } else {
                    let t = self.secs(40, 120);
                    self.start(Doing::Sleep, t);
                }
            }
            // Awake: sitting a moment first.
            Doing::Sleep => {
                let t = self.secs(3, 6);
                self.start(Doing::Sit, t);
            }
        }
    }

    /// Clicked: a hop and a heart; asleep, it wakes up, sitting.
    pub(super) fn pat(&mut self) {
        self.patted = Some(Instant::now());
        if matches!(self.doing, Doing::Sleep | Doing::Walk | Doing::Visit) {
            let t = self.secs(4, 8);
            self.start(Doing::Sit, t);
        }
    }

    /// Where a click pats it (screen points).
    pub(super) fn rect(&self) -> Rect {
        Rect::from_center_size(self.at - Vec2::new(0.0, 22.0), Vec2::new(56.0, 50.0))
    }

    /// A step `dt` seconds on: walking along `floor` (as `matheo_floor` gives it: where it may stand
    /// in its column, and the floor's height there), turning back at the screens' edges, going to see
    /// Mathéo standing at `matheo`. How soon to draw it again (seconds).
    pub(super) fn step(&mut self, dt: f32, floor: &dyn Fn(Pos2) -> (f32, f32), matheo: Option<Pos2>) -> f32 {
        let now = Instant::now();
        match self.doing {
            Doing::Out { from, to } => {
                let t = (now - self.since).as_secs_f32() / JUMP_LASTS;
                let ground = floor(Pos2::new(to, from.y)).1;
                if t >= 1.0 {
                    self.at = Pos2::new(to, ground);
                    self.patted = Some(now);
                    let t = self.secs(3, 5);
                    self.start(Doing::Sit, t);
                } else {
                    let y = from.y + (ground - from.y) * t - JUMP_HIGH * 4.0 * t * (1.0 - t);
                    self.at = Pos2::new(from.x + (to - from.x) * t, y);
                }
                return 0.0;
            }
            Doing::Walk | Doing::Visit => {
                if self.doing == Doing::Visit {
                    match matheo {
                        Some(m) if (m.x - self.at.x).abs() > 44.0 => self.face = (m.x - self.at.x).signum(),
                        // There: sitting beside him, looking at him.
                        Some(m) => {
                            self.face = (m.x - self.at.x).signum();
                            let t = self.secs(8, 16);
                            self.start(Doing::Sit, t);
                            return 0.2;
                        }
                        None => self.doing = Doing::Walk,
                    }
                }
                let x = self.at.x + self.face * self.speed() * dt;
                let (stand, ground) = floor(Pos2::new(x, self.at.y));
                if (stand - x).abs() > 0.5 {
                    // An edge: back the other way.
                    self.face = -self.face;
                } else {
                    self.stride += (x - self.at.x).abs();
                    self.at.x = x;
                }
                // Up or down a step (the Dock): quickly, not at once.
                self.at.y += (ground - self.at.y) * (1.0 - (-14.0 * dt).exp());
            }
            Doing::Sit | Doing::Sleep => {
                let ground = floor(self.at).1;
                self.at.y = ground;
            }
        }
        if now >= self.until {
            self.next(matheo);
        }
        let hearts = self.patted.is_some_and(|t| t.elapsed().as_secs_f32() < 1.4);
        match self.doing {
            _ if hearts => 0.0,
            Doing::Walk | Doing::Visit | Doing::Out { .. } => 0.033,
            Doing::Sit => 0.12,
            Doing::Sleep => 0.25,
        }
    }

    /// The pet, drawn from `origin` (its window's top left on the screens); `tag`, its name over it.
    pub(super) fn paint(&self, painter: &egui::Painter, origin: Vec2, now: f64, tag: Option<&str>) {
        let t = (Instant::now() - self.since).as_secs_f32();
        let pat = self.patted.map(|p| p.elapsed().as_secs_f32()).filter(|&p| p < 1.4);
        let hop = pat.filter(|&p| p < 0.45).map_or(0.0, |p| (p / 0.45 * std::f32::consts::PI).sin() * 9.0);
        let pose = match self.doing {
            Doing::Out { .. } => Pose::Jump,
            Doing::Walk | Doing::Visit => Pose::Walk(self.stride / 6.5),
            Doing::Sit => Pose::Sit,
            Doing::Sleep => Pose::Sleep,
        };
        let foot = self.at - origin;
        paint_pet(painter, self.kind, foot, self.face, pose, hop, pat.is_some(), now);
        if let Some(p) = pat {
            let k = p / 1.4;
            let c = foot + Vec2::new(self.face * 14.0, -44.0 - 26.0 * k);
            heart(painter, c, 5.0 + 2.0 * (1.0 - k), Color32::from_rgb(232, 70, 96).gamma_multiply(1.0 - k * k));
        }
        if let Some(name) = tag {
            let text = painter.layout_no_wrap(name.to_owned(), FontId::proportional(12.0), Color32::from_rgb(46, 64, 36));
            let r = Rect::from_center_size(foot - Vec2::new(0.0, 52.0), text.size() + Vec2::new(14.0, 6.0));
            painter.rect(r, 8.0, Color32::from_rgb(250, 248, 234), Stroke::new(1.2, Color32::from_rgb(104, 156, 84)), egui::StrokeKind::Inside);
            painter.galley(r.center() - text.size() / 2.0, text, Color32::from_rgb(46, 64, 36));
        }
        if self.doing == Doing::Sleep && t > 1.0 {
            // Z's rising from its head, one after another.
            for k in 0..2 {
                let z = ((now as f32 + k as f32 * 1.1) % 2.2) / 2.2;
                let c = foot + Vec2::new(self.face * (16.0 + 8.0 * z), -20.0 - 18.0 * z);
                painter.text(c, egui::Align2::CENTER_CENTER, "z", FontId::proportional(9.0 + 5.0 * z), Color32::from_rgb(90, 110, 150).gamma_multiply(1.0 - z));
            }
        }
    }
}

/// How the pet stands.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Pose {
    /// Walking, its legs at this step (radians).
    Walk(f32),
    Sit,
    Sleep,
    /// In the air, out of the parcel.
    Jump,
}

/// A husky puppy or a kitten (a baby's looks: a big round head, big eyes, a round body, stubby legs) standing at `foot` (between its paws), facing `face` (1 right), `hop`
/// points off the floor, `glad` (eyes closed with pleasure).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_pet(painter: &egui::Painter, kind: Kind, foot: Pos2, face: f32, pose: Pose, hop: f32, glad: bool, now: f64) {
    let dog = kind == Kind::Dog;
    let at = |x: f32, y: f32| foot + Vec2::new(x * face, y - hop);
    let oval = |x: f32, y: f32, rx: f32, ry: f32, color: Color32| {
        painter.add(egui::Shape::ellipse_filled(at(x, y), Vec2::new(rx, ry), color));
    };
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color32| {
        painter.add(egui::Shape::convex_polygon(vec![at(a.0, a.1), at(b.0, b.1), at(c.0, c.1)], color, Stroke::NONE));
    };
    let curve = |pts: &[(f32, f32)], width: f32, color: Color32| {
        let a = Vec2::new(pts[0].0, pts[0].1);
        let b = Vec2::new(pts[1].0, pts[1].1);
        let c = Vec2::new(pts[2].0, pts[2].1);
        let line: Vec<Pos2> = bezier(a, b, c, 10).into_iter().map(|v| at(v.x, v.y)).collect();
        for w in line.windows(2) {
            painter.line_segment([w[0], w[1]], Stroke::new(width, color));
            painter.circle_filled(w[1], width / 2.0, color);
        }
    };
    let (fur, dark, light, eye) = if dog {
        (Color32::from_rgb(130, 138, 152), Color32::from_rgb(92, 98, 112), Color32::from_rgb(244, 245, 248), Color32::from_rgb(86, 166, 230))
    } else {
        (Color32::from_rgb(238, 152, 70), Color32::from_rgb(198, 106, 42), Color32::from_rgb(253, 232, 200), Color32::from_rgb(120, 192, 92))
    };
    let pink = Color32::from_rgb(240, 160, 170);
    let ink = Color32::from_rgb(40, 40, 48);
    // Its shadow, smaller off the floor.
    painter.add(egui::Shape::ellipse_filled(foot, Vec2::new(15.0, 3.0) * (1.0 - hop / 40.0).max(0.4), Color32::from_black_alpha(50)));
    let wag = (now as f32 * if dog { 11.0 } else { 3.0 }).sin();
    let sleeping = pose == Pose::Sleep;
    let blush = Color32::from_rgba_unmultiplied(244, 130, 150, 110);
    // Its head, a baby's: big and round, centred at (hx, hy); ears, face, big shiny eyes set low, a
    // little nose, pink cheeks.
    let head = |hx: f32, hy: f32| {
        let h = |x: f32, y: f32| (hx + x, hy + y);
        if dog {
            // Small rounded ears, folded back asleep.
            let (e1, e2) = if sleeping { ((-12.0, -5.0), (11.0, -7.0)) } else { ((-8.0, -15.0), (7.0, -15.5)) };
            tri(h(-9.5, -4.0), h(e1.0, e1.1), h(-2.5, -10.0), fur);
            tri(h(2.5, -10.5), h(e2.0, e2.1), h(9.5, -4.5), fur);
            painter.circle_filled(at(hx + e1.0 + 0.4, hy + e1.1 + 1.0), 1.6, fur);
            painter.circle_filled(at(hx + e2.0 - 0.4, hy + e2.1 + 1.0), 1.6, fur);
            if !sleeping {
                tri(h(-7.5, -6.0), h(-7.3, -12.5), h(-4.0, -9.5), pink);
                tri(h(4.0, -10.0), h(6.6, -13.0), h(7.6, -6.0), pink);
            }
            oval(hx, hy, 12.0, 11.0, fur);
            // The husky's mask: a white face, a white streak up its forehead.
            oval(hx + 1.0, hy + 4.0, 9.5, 6.5, light);
            oval(hx + 0.5, hy - 5.0, 2.0, 3.6, light);
            oval(hx + 5.5, hy + 5.5, 4.0, 2.9, light);
            oval(hx + 8.4, hy + 4.2, 2.0, 1.5, ink);
            painter.line_segment([at(hx + 7.6, hy + 7.4), at(hx + 5.8, hy + 7.0)], Stroke::new(1.0, ink));
        } else {
            let (e1, e2) = if sleeping { ((-12.0, -8.0), (11.0, -9.0)) } else { ((-8.0, -15.0), (8.0, -15.0)) };
            tri(h(-10.5, -2.0), h(e1.0, e1.1), h(-2.0, -9.5), fur);
            tri(h(2.0, -10.0), h(e2.0, e2.1), h(10.5, -2.5), fur);
            tri(h(-8.5, -4.5), h(e1.0 + 0.8, e1.1 + 4.0), h(-3.5, -8.5), pink);
            tri(h(3.5, -9.0), h(e2.0 - 0.6, e2.1 + 4.0), h(8.5, -4.5), pink);
            oval(hx, hy, 11.5, 10.5, fur);
            for k in 0..3 {
                let x = -2.5 + k as f32 * 2.5;
                painter.line_segment([at(hx + x, hy - 10.0), at(hx + x * 0.8, hy - 6.5)], Stroke::new(1.3, dark));
            }
            oval(hx + 2.5, hy + 5.0, 4.6, 3.0, light);
            tri(h(3.2, 3.0), h(5.4, 3.0), h(4.3, 4.6), pink);
            for dy in [4.4f32, 6.2] {
                painter.line_segment([at(hx + 7.5, hy + dy), at(hx + 14.5, hy + dy - 1.0 + (dy - 4.4) * 0.9)], Stroke::new(0.7, Color32::from_rgb(120, 90, 70)));
            }
        }
        // Pink cheeks.
        oval(hx - 5.5, hy + 5.0, 2.3, 1.4, blush);
        // Its eyes: big and shiny (looking ahead), closed asleep, happy arcs when glad.
        let r = if dog { 3.3 } else { 3.6 };
        for (x, y) in [(-3.0, 0.8), (4.2, 0.5)] {
            let c = at(hx + x, hy + y);
            if sleeping {
                let pts: Vec<Pos2> = (0..=6).map(|k| c + Vec2::angled(std::f32::consts::PI * (k as f32 / 6.0)) * r * 0.8).collect();
                painter.add(egui::Shape::line(pts, Stroke::new(1.3, ink)));
            } else if glad {
                let pts: Vec<Pos2> = (0..=6).map(|k| c + Vec2::angled(std::f32::consts::PI * (1.0 + k as f32 / 6.0)) * r * 0.9).collect();
                painter.add(egui::Shape::line(pts, Stroke::new(1.5, ink)));
            } else {
                painter.circle_filled(c, r, eye);
                painter.circle_filled(c + Vec2::new(face * 0.4, 0.2), r * 0.7, ink);
                painter.circle_filled(c + Vec2::new(-r * 0.35, -r * 0.4), r * 0.36, Color32::WHITE);
                painter.circle_filled(c + Vec2::new(r * 0.35, r * 0.3), r * 0.16, Color32::WHITE);
            }
        }
    };
    // Stubby legs and round paws.
    let leg = |x: f32, swing: f32, color: Color32, paw: Color32| {
        let toe = (x + swing * 3.5, -1.5);
        painter.line_segment([at(x, -8.0), at(toe.0, toe.1)], Stroke::new(if dog { 5.4 } else { 4.8 }, color));
        oval(toe.0 + 0.6, toe.1, 3.1, 2.1, paw);
    };
    match pose {
        Pose::Walk(_) | Pose::Jump => {
            let (s, tuck) = match pose {
                Pose::Walk(phase) => (phase.sin(), 0.0),
                _ => (0.0, 1.0),
            };
            // Its legs, the far ones darker; a trot (diagonal pairs together); tucked in the air.
            let far = if dog { dark } else { Color32::from_rgb(214, 128, 56) };
            leg(-6.0 + tuck * 2.0, s - tuck, far, far);
            leg(7.5 - tuck * 2.0, -s + tuck, far, far);
            // Its little tail: a fluffy curl (the dog's, wagging), up and swaying (the cat's).
            if dog {
                curve(&[(-9.0, -12.0), (-17.0, -18.0 + wag * 2.0), (-11.0, -22.0 + wag * 1.5)], 5.6, fur);
                painter.circle_filled(at(-11.0, -22.0 + wag * 1.5), 2.8, light);
            } else {
                curve(&[(-8.0, -11.0), (-16.0, -16.0), (-14.0 + wag * 1.5, -26.0)], 4.6, fur);
            }
            // A round little body.
            oval(0.0, -11.0, if dog { 11.5 } else { 10.5 }, 7.5, fur);
            oval(1.0, -8.5, if dog { 8.5 } else { 7.5 }, 3.8, light);
            if dog {
                oval(-1.5, -15.5, 7.5, 2.6, dark);
            } else {
                for x in [-5.5f32, -1.5] {
                    painter.line_segment([at(x, -17.5), at(x + 1.0, -13.5)], Stroke::new(1.6, dark));
                }
            }
            leg(-8.5 + tuck * 2.0, -s - tuck, fur, light);
            leg(5.0 - tuck * 2.0, s + tuck, fur, light);
            head(9.5, -23.0);
        }
        Pose::Sit => {
            // Its tail along the floor, its tip moving.
            if dog {
                curve(&[(-8.0, -3.0), (-16.0, -2.0), (-15.0, -8.0 + wag * 2.5)], 5.6, fur);
                painter.circle_filled(at(-15.0, -8.0 + wag * 2.5), 2.8, light);
            } else {
                curve(&[(-7.0, -3.0), (-15.0, -2.0), (-15.0 + wag * 2.0, -12.0)], 4.6, fur);
            }
            oval(-3.5, -6.5, 8.0, 6.5, fur);
            oval(0.0, -13.0, 8.5, 9.5, fur);
            oval(3.0, -11.5, 4.5, 6.5, light);
            for x in [2.0f32, 6.5] {
                painter.line_segment([at(x, -10.0), at(x, -2.0)], Stroke::new(if dog { 5.4 } else { 4.8 }, fur));
                oval(x + 0.6, -1.5, 3.1, 2.1, light);
            }
            oval(-0.5, -1.6, 4.0, 2.0, light);
            head(4.5, -27.0);
        }
        Pose::Sleep => {
            oval(0.0, -6.5, 13.5, 6.5, fur);
            if dog {
                oval(-2.0, -9.5, 8.0, 2.6, dark);
            } else {
                for x in [-6.0f32, -2.0] {
                    painter.line_segment([at(x, -12.0), at(x + 1.0, -8.5)], Stroke::new(1.6, dark));
                }
            }
            // Its tail around its front, its head on its paws; breathing slowly.
            curve(&[(-13.0, -4.0), (-3.0, 3.0), (10.0, -1.5)], if dog { 5.6 } else { 4.6 }, fur);
            if dog {
                painter.circle_filled(at(10.0, -1.5), 2.8, light);
            }
            oval(11.0, -2.0, 4.5, 2.2, light);
            let breathe = ((now as f32) * 1.6).sin() * 0.6;
            head(9.5, -10.5 - breathe);
        }
    }
}

/// Debug builds, `MATHEO_GALLERY=1`: the puppy and the kitten in each of their poses, and the parcel
/// shut and opening, below the antics.
pub(super) fn paint_pet_gallery(painter: &egui::Painter, area: Rect, now: f64) {
    let step = 90.0;
    let left = area.min.x + 90.0;
    let y = area.min.y + 130.0;
    painter.rect_filled(Rect::from_min_max(Pos2::new(left - step / 2.0, y - 80.0), Pos2::new(left + step * 5.5, y + 150.0)), 14.0, Color32::from_rgba_unmultiplied(30, 32, 40, 200));
    let poses = [(Pose::Walk(now as f32 * 8.0), false), (Pose::Sit, false), (Pose::Sit, true), (Pose::Sleep, false), (Pose::Jump, false)];
    for (row, kind) in [Kind::Dog, Kind::Cat].into_iter().enumerate() {
        for (k, (pose, glad)) in poses.into_iter().enumerate() {
            let foot = Pos2::new(left + step * k as f32, y + row as f32 * 70.0);
            paint_pet(painter, kind, foot, if k % 2 == 0 { 1.0 } else { -1.0 }, pose, 0.0, glad, now);
        }
    }
    let t = (now % 3.0) as f32;
    paint_gift(painter, Pos2::new(left + step * 5.0, y), t + 1.0, None);
    paint_gift(painter, Pos2::new(left + step * 5.0, y + 70.0), 0.0, Some(t * 0.7));
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    #[test]
    fn his_gift_only_this_christmas() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert!(!super::gift_days(day(2026, 12, 17)));
        assert!(super::gift_days(day(2026, 12, 18)));
        assert!(super::gift_days(day(2026, 12, 31)));
        assert!(super::gift_days(day(2027, 1, 5)));
        assert!(!super::gift_days(day(2027, 1, 6)));
        assert!(!super::gift_days(day(2027, 12, 20)), "this year only");
    }
}
