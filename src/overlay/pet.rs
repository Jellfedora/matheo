//! His Christmas gift (the office Christmas, December 18): he asks whether you'd rather have a dog or
//! a cat, then a parcel stands beside him; a click opens it, and out jumps a husky puppy or a kitten.
//! It strolls along the foot of the screens, sits, naps, comes to see him, and loves being clicked.
//! It stays (his menu puts it away and back, changes it for the other one, and gives one to those who
//! missed the gift).

use super::*;
use crate::settings::{Breed, Pet as Kind};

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

/// To another screen: a leap that far at most (from edge to edge, points), landing that far from its
/// edge; how long at most to get there.
const LEAP_FAR: f32 = 260.0;
const EDGE: f32 = 40.0;
/// Floors further apart than that (points): by its burrow, a leap that high would be a flight.
const LEAP_HIGH: f32 = 220.0;
const BURROW_LASTS: Duration = Duration::from_millis(1300);
/// All of it under the floor.
const DEEP: f32 = 54.0;

/// How far under the floor in its burrow, `t` of the way (0 to 1).
fn burrow_at(t: f32) -> f32 {
    let hop = |s: f32| (s * std::f32::consts::PI).sin();
    match t {
        t if t < 0.2 => -12.0 * hop(t / 0.2),
        t if t < 0.4 => DEEP * ((t - 0.2) / 0.2).powi(2),
        t if t < 0.6 => DEEP,
        t if t < 0.8 => DEEP - (DEEP + 24.0) * smooth((t - 0.6) / 0.2),
        t => -24.0 * (1.0 - ((t - 0.8) / 0.2).powi(2)),
    }
}
const TREK_LASTS: Duration = Duration::from_secs(120);

/// Which screen's ground (its number) what stands at `at` is on.
fn ground_of(at: Pos2, grounds: &[Rect]) -> Option<usize> {
    grounds.iter().position(|g| g.x_range().contains(at.x) && (g.min.y..=g.max.y).contains(&(at.y - 1.0)))
}

/// The screens one leap away from the one of ground `k`.
fn beside(k: usize, grounds: &[Rect]) -> Vec<Option<usize>> {
    let h = grounds[k];
    (0..grounds.len()).filter(|&j| j != k && grounds[j].min.x - h.max.x < LEAP_FAR && h.min.x - grounds[j].max.x < LEAP_FAR).map(Some).collect()
}

/// Where it goes to see Mathéo standing at `m` from another screen: a little beside him,
/// on the other side when he's at the screen's edge (past it, on no screen, it leapt there for ever).
fn beside_him(m: Pos2, grounds: &[Rect]) -> Pos2 {
    let off = ground_of(m, grounds).is_some_and(|k| m.x + 60.0 > grounds[k].max.x - EDGE);
    m + Vec2::new(if off { -60.0 } else { 60.0 }, 0.0)
}

/// How long it goes mad with its toy (seconds), then a nap.
const MAD_LASTS: f32 = 15.0;

/// What it does with its toy, one after another, as cats do (and dogs).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Move {
    /// Low, its behind wiggling, eyeing it; then on it in a bound, and it flies off; after it.
    Stalk,
    Pounce { from: f32, to: f32 },
    Chase,
    /// On its back, juggling it with its paws.
    Back,
    /// Thrown up, caught in a somersault.
    Toss,
    /// After its own tail.
    Spin,
    /// To and fro as fast as it can, the yarn on its head, the bone in its mouth.
    Zoom { home: f32 },
    /// The puppy: shaking its bone madly.
    Shake,
}

impl Move {
    fn lasts(self) -> f32 {
        match self {
            Move::Stalk => 0.9,
            Move::Pounce { .. } => 0.45,
            Move::Chase => f32::MAX,
            Move::Back => 3.2,
            Move::Toss => 1.3,
            Move::Spin => 1.5,
            Move::Zoom { .. } => 2.6,
            Move::Shake => 1.8,
        }
    }
}

/// What the pet is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    /// Jumping out of the parcel standing at `from`, to land `to` (x).
    Out { from: Pos2, to: f32 },
    Walk,
    /// Going to see Mathéo.
    Visit,
    /// Off to another screen, up to there.
    Trek(Pos2),
    /// Going from one screen to the next, on its way there (`then`): a leap to one beside; to one
    /// above or below, down its burrow (`burrow`) and out of the other's floor.
    Leap { from: Pos2, to: Pos2, then: Pos2, burrow: bool },
    Sit,
    Sleep,
    /// Its little accident, straining.
    Mess,
    /// Running after its toy; gone mad with it (see `Move`).
    Fetch,
    Play,
    /// Mathéo thrown far from his place `home` (x): running to him (a leap first if he's on another
    /// screen), to take a leaf on the side of his place.
    Rescue { home: f32 },
    /// Pulling him back by that leaf to `home`, walking backwards, facing him (on his `side`, 1 right),
    /// by tugs; he stands at `x`.
    Tow { home: f32, side: f32, x: f32 },
}

/// Bringing Mathéo back: how fast it runs (times its walk), how far from his foot it takes his leaf
/// (on the side of his place), how long it may run before giving up.
const RESCUE_RUN: f32 = 10.0;
/// One bound of its gallop (points).
const BOUND: f32 = 95.0;
const RESCUE_STAND: f32 = 62.0;
const RESCUE_TRIES: Duration = Duration::from_secs(40);
/// Towing him: tipping him over towards it first (seconds), then pulling (points a second, about).
const TOW_TIP: f32 = 0.4;
const TOW_PULL: f32 = 110.0;
/// How far he leans, pulled (radians).
const TOW_LEAN: f32 = 0.9;
/// Its mouth, walking (from between its paws, facing right).
const MOUTH: Vec2 = Vec2::new(16.5, -15.5);

/// Towing, `t` seconds on: how hard it pulls now (0 to 1), a tug a little over each second.
fn tug(t: f32) -> f32 {
    (t * 5.5).sin().max(0.0)
}

/// His gift: a puppy or a kitten, strolling along the foot of the screens.
#[derive(Clone)]
pub(super) struct Pet {
    breed: Breed,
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
    /// Its little accident just left there (to be taken by who looks after it).
    pub(super) left: Option<Pos2>,
    /// Asked to go to another screen (its demo).
    pub(super) wander: bool,
    /// Leaping after its toy.
    chasing: bool,
    /// Mad with its toy: for how long, what it does and since when (seconds), what comes next.
    mad: f32,
    act: (Move, f32),
    bag: Vec<Move>,
    /// Leaping to Mathéo's screen to bring him back to there (x).
    rescuing: Option<f32>,
    /// Towing him: its head raised or lowered to his leaf (points, down positive).
    tug_reach: f32,
    /// Done bringing him back, for the overlay to take: home (true), or given up on the way (an
    /// edge, too far, too long: false).
    pub(super) towed: Option<bool>,
    seed: u64,
}

impl Pet {
    /// Out of the parcel standing at `from`, jumping to its side `face`.
    pub(super) fn out(breed: Breed, from: Pos2, face: f32) -> Self {
        let mut pet = Self::new(breed, from, face);
        pet.doing = Doing::Out { from: from - Vec2::new(0.0, 22.0), to: from.x + face * 46.0 };
        pet
    }

    /// Sitting at `at`, facing `face` (at the start, beside Mathéo).
    pub(super) fn new(breed: Breed, at: Pos2, face: f32) -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1;
        let now = Instant::now();
        Self { breed, at, face, doing: Doing::Sit, since: now, until: now + Duration::from_secs(4), stride: 0.0, patted: None, left: None, wander: false, chasing: false, mad: 0.0, act: (Move::Stalk, 0.0), bag: Vec::new(), rescuing: None, tug_reach: 0.0, towed: None, seed }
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
        match self.breed.kind() {
            Kind::Dog => 52.0,
            Kind::Cat => 40.0,
            Kind::Dragon => 48.0,
        }
    }

    fn start(&mut self, doing: Doing, lasts: Duration) {
        let now = Instant::now();
        (self.doing, self.since, self.until) = (doing, now, now + lasts);
    }

    /// What next, by chance: a walk, a visit to Mathéo, sitting, a nap.
    fn next(&mut self, matheo: Option<Pos2>, grounds: &[Rect], toy: Option<&Toy>) {
        let r = self.roll() % 100;
        match self.doing {
            Doing::Walk | Doing::Visit | Doing::Trek(_) | Doing::Fetch => {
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
            Doing::Out { .. } | Doing::Leap { .. } | Doing::Sit => {
                // Mathéo on another screen: a leap to it first, if it's beside, above or below.
                let far = matheo.filter(|m| ground_of(*m, grounds) != ground_of(self.at, grounds));
                if r < 22 && let Some(m) = far {
                    match self.beside(grounds).contains(&ground_of(m, grounds)) {
                        true => self.start(Doing::Trek(beside_him(m, grounds)), TREK_LASTS),
                        false => self.start(Doing::Walk, Duration::from_secs(5)),
                    }
                } else if r < 22 && matheo.is_some_and(|m| (m.x - self.at.x).abs() > 70.0) {
                    self.start(Doing::Visit, Duration::from_secs(30));
                } else if r < 40 && let Some(to) = self.elsewhere(grounds) {
                    self.start(Doing::Trek(to), TREK_LASTS);
                } else if r < 50 && toy.is_some_and(|t| t.calm() && self.towards(t.at, grounds).is_some()) {
                    // Its toy, by itself.
                    self.fetch();
                } else if r < 88 {
                    self.face = if self.roll().is_multiple_of(2) { 1.0 } else { -1.0 };
                    let t = self.secs(3, 9);
                    self.start(Doing::Walk, t);
                } else {
                    let t = self.secs(40, 120);
                    self.start(Doing::Sleep, t);
                }
            }
            // Tired of running after him: his place forgotten.
            Doing::Rescue { .. } | Doing::Tow { .. } => {
                self.give_up();
            }
            // Awake: sitting a moment first.
            Doing::Sleep | Doing::Mess | Doing::Play => {
                let t = self.secs(3, 6);
                self.start(Doing::Sit, t);
            }
        }
    }

    /// Its little accident, now if it can (awake, on the floor; `anyway`: asleep too). A chosen
    /// moment of its own (see `Mess`).
    pub(super) fn relieve(&mut self, anyway: bool) {
        if matches!(self.doing, Doing::Walk | Doing::Sit) || (anyway && !matches!(self.doing, Doing::Out { .. } | Doing::Leap { .. } | Doing::Mess | Doing::Play | Doing::Rescue { .. } | Doing::Tow { .. })) {
            self.patted = None;
            self.start(Doing::Mess, MESS_LASTS);
        }
    }

    /// After its toy, thrown (asleep, it wakes up).
    pub(super) fn fetch(&mut self) {
        if !matches!(self.doing, Doing::Out { .. } | Doing::Leap { .. } | Doing::Mess | Doing::Rescue { .. } | Doing::Tow { .. }) {
            self.start(Doing::Fetch, Duration::from_secs(25));
        }
    }

    /// Mathéo thrown far from his place `home`, standing at `matheo` on the same screen: it runs to
    /// bring him back (the puppy only: the kitten watches; asleep, it wakes up). Taken or not.
    pub(super) fn rescue(&mut self, home: Pos2, matheo: Pos2, grounds: &[Rect]) -> bool {
        let same = ground_of(home, grounds).is_some() && ground_of(home, grounds) == ground_of(matheo, grounds);
        // The kitten only watches; the dragon brings him back too.
        if self.breed.kind() == Kind::Cat || !same {
            return false;
        }
        self.patted = None;
        if matches!(self.doing, Doing::Out { .. } | Doing::Leap { .. }) {
            // In the air: as soon as it lands.
            self.chasing = false;
            self.rescuing = Some(home.x);
            return true;
        }
        self.start(Doing::Rescue { home: home.x }, RESCUE_TRIES);
        true
    }

    /// Mathéo taken back with the mouse: it lets go, sitting (his place kept, to bring him back to
    /// once thrown again).
    pub(super) fn call_off(&mut self) {
        self.rescuing = None;
        if matches!(self.doing, Doing::Rescue { .. } | Doing::Tow { .. }) {
            self.tug_reach = 0.0;
            let t = self.secs(4, 8);
            self.start(Doing::Sit, t);
        }
    }

    /// Bringing him back, given up: sitting, his place forgotten.
    fn give_up(&mut self) {
        self.towed = Some(false);
        self.call_off();
    }

    /// Towing him: where he stands (x), how he leans (radians) and on which side it pulls (1 right).
    pub(super) fn towing(&self) -> Option<(f32, f32, f32)> {
        let Doing::Tow { side, x, .. } = self.doing else { return None };
        let t = (Instant::now() - self.since).as_secs_f32();
        let tip = 1.0 - (1.0 - (t / TOW_TIP).min(1.0)).powi(2);
        // At each tug, leaning a little more.
        let tug = if t > TOW_TIP { tug(t).powi(2) * 0.08 } else { 0.0 };
        Some((x, side * (TOW_LEAN * tip + tug), side))
    }

    /// Towing him, his leaf's tip at `bite`: its mouth on it (staying put while he tips over, its head
    /// reaching up).
    pub(super) fn bite(&mut self, bite: Pos2) {
        let Doing::Tow { .. } = self.doing else { return };
        if (Instant::now() - self.since).as_secs_f32() >= TOW_TIP {
            self.at.x = bite.x - self.face * (MOUTH.x + stretch(self.breed));
        }
        self.tug_reach = (bite.y - (self.at.y + MOUTH.y)).clamp(-5.0, 8.0);
    }

    /// To another screen's floor, at `to`, on its way to `then`.
    fn leap(&mut self, to: Pos2, then: Pos2) {
        let burrow = (to.y - self.at.y).abs() > LEAP_HIGH;
        let lasts = if burrow { BURROW_LASTS } else { Duration::from_secs_f32(0.5 + self.at.distance(to) / 1500.0) };
        self.start(Doing::Leap { from: self.at, to, then, burrow }, lasts);
    }

    /// In its burrow: how far under the floor (points; above it, a hop): a hop and down, then up and
    /// out, a hop higher.
    fn sunk(&self) -> Option<f32> {
        let Doing::Leap { burrow: true, .. } = self.doing else { return None };
        let t = (self.since.elapsed().as_secs_f32() / BURROW_LASTS.as_secs_f32()).min(1.0);
        Some(burrow_at(t))
    }

    /// Its toy in its mouth, on its paws, on its head (not flying or rolling on its own).
    pub(super) fn holds(&self) -> bool {
        self.doing == Doing::Play && !matches!(self.act.0, Move::Stalk | Move::Pounce { .. } | Move::Chase)
    }

    /// Its next move with its toy: each once, in any order, then again.
    fn next_move(&mut self) {
        if self.bag.is_empty() {
            self.bag = vec![Move::Back, Move::Toss, Move::Spin, Move::Zoom { home: 0.0 }, if self.kind() == Kind::Cat { Move::Stalk } else { Move::Shake }];
            for k in (1..self.bag.len()).rev() {
                let j = (self.roll() % (k as u64 + 1)) as usize;
                self.bag.swap(k, j);
            }
        }
        let next = match self.bag.pop() {
            Some(Move::Zoom { .. }) => Move::Zoom { home: self.at.x },
            next => next.unwrap_or(Move::Back),
        };
        self.act = (next, 0.0);
    }

    /// Mad with its `toy`, `dt` seconds on.
    fn go_mad(&mut self, dt: f32, floor: &dyn Fn(Pos2) -> (f32, f32), toy: &mut Toy) {
        self.mad += dt;
        self.act.1 += dt;
        let (what, t) = self.act;
        let done = t >= what.lasts();
        let to_toy = if toy.at.x < self.at.x { -1.0 } else { 1.0 };
        let mut x = self.at.x;
        match what {
            Move::Stalk => {
                self.face = to_toy;
                if done {
                    self.act = (Move::Pounce { from: self.at.x, to: toy.at.x }, 0.0);
                }
            }
            Move::Pounce { from, to } => {
                x = from + (to - from) * (t / what.lasts()).min(1.0);
                if done {
                    // Whack.
                    if self.roll().is_multiple_of(3) {
                        self.face = -self.face;
                    }
                    let (far, high) = (260 + self.roll() % 200, 320 + self.roll() % 260);
                    toy.hit(Vec2::new(self.face * far as f32, -(high as f32)));
                    self.act = (Move::Chase, 0.0);
                }
            }
            Move::Chase => {
                let gap = (toy.at.x - x).abs();
                if gap > 14.0 {
                    self.face = to_toy;
                    x += to_toy * (self.speed() * 5.0 * dt).min(gap);
                } else if (toy.at.y - self.at.y).abs() < 14.0 && t > 0.25 {
                    self.next_move();
                }
            }
            Move::Zoom { home } => {
                x = home + 115.0 * (t / what.lasts() * std::f32::consts::TAU * 2.0).sin();
                if (x - self.at.x).abs() > 0.5 {
                    self.face = (x - self.at.x).signum();
                }
            }
            Move::Spin => self.face = if (t * 21.0).sin() < 0.0 { -1.0 } else { 1.0 },
            Move::Back | Move::Toss | Move::Shake => {}
        }
        if done && self.holds() {
            self.next_move();
        }
        let (stand, ground) = floor(Pos2::new(x, self.at.y - 1.0));
        self.stride += (stand - self.at.x).abs();
        self.at = Pos2::new(stand, self.at.y + (ground - self.at.y) * (1.0 - (-14.0 * dt).exp()));
        if !self.holds() {
            return;
        }
        // Its toy with it: brought there quickly, not at once (the bone and the coin in its mouth).
        let dog = self.kind() != Kind::Cat;
        let mouth = Vec2::new(self.face * (17.0 + stretch(self.breed)), -14.0);
        let (what, t) = self.act;
        let (by, spin) = match what {
            Move::Back => (Vec2::new((t * 5.5).sin() * 9.0, -40.0 - (t * 9.0).sin().abs() * 20.0), t * 8.0),
            Move::Toss => {
                let k = (t / what.lasts()).min(1.0);
                (Vec2::new(self.face * (12.0 + stretch(self.breed)), -18.0 - 105.0 * 4.0 * k * (1.0 - k)), t * 16.0)
            }
            Move::Shake => (mouth + Vec2::new((t * 40.0).sin() * 6.0, (t * 31.0).sin() * 2.5), (t * 40.0).sin() * 0.7),
            _ if dog => (mouth, (t * 20.0).sin() * 0.2),
            // The yarn on its head.
            _ => (Vec2::new(self.face * 8.0, -33.0 - (t * 17.0).sin().abs() * 4.0), t * 6.0 * self.face),
        };
        let quick = if what == Move::Shake { 1.0 } else { 1.0 - (-28.0 * dt).exp() };
        toy.at += (self.at + by - toy.at) * quick;
        toy.v = Vec2::ZERO;
        toy.spin = spin;
    }

    /// How it's drawn, mad with its toy: its pose, how far turned over (radians), how high off the
    /// floor, moved aside, its eyes closed with joy.
    fn madness(&self) -> (Pose, f32, f32, f32, bool) {
        let (what, t) = self.act;
        let k = (t / what.lasts()).clamp(0.0, 1.0);
        let run = Pose::Walk(self.stride / 6.5);
        match what {
            Move::Stalk => (Pose::Walk(0.0), 0.10 + (t * 26.0).sin() * 0.05, 0.0, (t * 26.0).sin() * 1.8, false),
            Move::Pounce { .. } => (Pose::Jump, -0.35 + 0.7 * k, (k * std::f32::consts::PI).sin() * 36.0, 0.0, false),
            Move::Chase | Move::Zoom { .. } => (run, 0.0, 0.0, 0.0, false),
            // Over, its paws in the air, going mad; back on its feet.
            Move::Back => {
                let over = smooth(t / 0.25) * smooth((what.lasts() - t) / 0.25);
                (Pose::Walk(t * 24.0), std::f32::consts::PI * over + (t * 7.0).sin() * 0.16 * over, 0.0, 0.0, true)
            }
            Move::Toss => (Pose::Jump, -std::f32::consts::TAU * smooth((k - 0.35) / 0.6), (smooth((k - 0.25) / 0.75) * std::f32::consts::PI).sin() * 44.0, 0.0, false),
            Move::Spin => (Pose::Walk(t * 26.0), 0.0, (t * 21.0).sin().abs() * 3.0, 0.0, false),
            Move::Shake => (Pose::Sit, (t * 40.0).sin() * 0.13, 0.0, (t * 40.0).sin() * 1.6, true),
        }
    }

    pub(super) fn kind(&self) -> Kind {
        self.breed.kind()
    }

    /// Another one in its place, glad (a hop and a heart).
    pub(super) fn turn(&mut self, breed: Breed) {
        self.breed = breed;
        if breed.kind() == Kind::Cat && (self.rescuing.is_some() || matches!(self.doing, Doing::Rescue { .. } | Doing::Tow { .. })) {
            // The kitten doesn't bring Mathéo back.
            self.give_up();
        }
        self.pat();
    }

    /// The screens one leap away from its own (their numbers): beside it, above, below.
    fn beside(&self, grounds: &[Rect]) -> Vec<Option<usize>> {
        ground_of(self.at, grounds).map_or(Vec::new(), |k| beside(k, grounds))
    }

    /// The screen to leap to next on its way to `to` (its own: there already), two leaps away at most.
    fn towards(&self, to: Pos2, grounds: &[Rect]) -> Option<usize> {
        let (here, goal) = (ground_of(self.at, grounds)?, ground_of(to, grounds)?);
        let near = beside(here, grounds);
        if here == goal || near.contains(&Some(goal)) {
            return Some(goal);
        }
        near.into_iter().flatten().find(|&k| beside(k, grounds).contains(&Some(goal)))
    }

    /// Somewhere on another screen, one leap away (none: only one).
    fn elsewhere(&mut self, grounds: &[Rect]) -> Option<Pos2> {
        let beside = self.beside(grounds);
        let g = grounds[(*beside.get((self.roll() % beside.len().max(1) as u64) as usize)?)?];
        Some(Pos2::new(g.min.x + g.width() * (0.15 + 0.7 * (self.roll() % 100) as f32 / 100.0), g.max.y))
    }

    /// The screens it's drawn on: those this touches (going from one to the next, both).
    pub(super) fn reach(&self) -> Rect {
        Rect::from_min_max(self.at + Vec2::new(-32.0 - stretch(self.breed), -48.0), self.at + Vec2::new(32.0 + stretch(self.breed), -1.0))
    }

    /// Clicked: a hop and a heart; asleep, it wakes up, sitting.
    pub(super) fn pat(&mut self) {
        self.patted = Some(Instant::now());
        if matches!(self.doing, Doing::Sleep | Doing::Walk | Doing::Visit | Doing::Trek(_) | Doing::Play) {
            let t = self.secs(4, 8);
            self.start(Doing::Sit, t);
        }
    }

    /// Where a click pats it (screen points).
    pub(super) fn rect(&self) -> Rect {
        Rect::from_center_size(self.at - Vec2::new(0.0, 22.0), Vec2::new(56.0 + 2.0 * stretch(self.breed), 50.0))
    }

    /// A step `dt` seconds on: walking along `floor` (as `matheo_floor` gives it: where it may stand
    /// in its column, and the floor's height there), turning back at the screens' edges, leaping to another
    /// one (`grounds`: each one's) now and then, going to see Mathéo standing at `matheo`, playing
    /// with its `toy`. How soon to draw it again (seconds).
    pub(super) fn step(&mut self, dt: f32, floor: &dyn Fn(Pos2) -> (f32, f32), grounds: &[Rect], matheo: Option<Pos2>, mut toy: Option<&mut Toy>) -> f32 {
        let now = Instant::now();
        if !matches!(self.doing, Doing::Out { .. } | Doing::Leap { .. })
            && std::mem::take(&mut self.wander)
            && let Some(to) = self.elsewhere(grounds)
        {
            self.start(Doing::Trek(to), TREK_LASTS);
        }
        match self.doing {
            Doing::Out { from, to } => {
                let t = (now - self.since).as_secs_f32() / JUMP_LASTS;
                let ground = floor(Pos2::new(to, from.y)).1;
                if t >= 1.0 {
                    self.at = Pos2::new(to, ground);
                    self.patted = Some(now);
                    let t = self.secs(3, 5);
                    self.start(Doing::Sit, t);
                    if let Some(home) = self.rescuing.take() {
                        self.start(Doing::Rescue { home }, RESCUE_TRIES);
                    }
                } else {
                    let y = from.y + (ground - from.y) * t - JUMP_HIGH * 4.0 * t * (1.0 - t);
                    self.at = Pos2::new(from.x + (to - from.x) * t, y);
                }
                return 0.0;
            }
            Doing::Leap { from, to, then, burrow } => {
                let t = (now - self.since).as_secs_f32() / (self.until - self.since).as_secs_f32().max(0.1);
                if t >= 1.0 {
                    self.at = to;
                    if std::mem::take(&mut self.chasing) {
                        self.start(Doing::Fetch, Duration::from_secs(25));
                    } else if let Some(home) = self.rescuing.take() {
                        self.start(Doing::Rescue { home }, RESCUE_TRIES);
                    } else {
                        self.start(Doing::Trek(then), TREK_LASTS);
                    }
                } else {
                    // On one floor, then on the other (see `sunk`); else an arc over the higher.
                    self.at = if burrow { if t < 0.5 { from } else { to } } else { from + (to - from) * smooth(t) - Vec2::new(0.0, 60.0 * 4.0 * t * (1.0 - t)) };
                }
                return 0.0;
            }
            Doing::Play => {
                match toy.as_deref_mut().filter(|t| !t.held()) {
                    // Worn out: it drops it, and a nap.
                    Some(toy) if self.mad >= MAD_LASTS => {
                        if self.holds() {
                            toy.hit(Vec2::new(self.face * 60.0, -60.0));
                        }
                        self.at.y = floor(self.at - Vec2::new(0.0, 1.0)).1;
                        self.patted = Some(now);
                        let t = self.secs(12, 20);
                        self.start(Doing::Sleep, t);
                    }
                    Some(toy) => self.go_mad(dt, floor, toy),
                    // Taken from it.
                    None => self.start(Doing::Sit, Duration::from_secs(3)),
                }
            }
            Doing::Walk | Doing::Visit | Doing::Trek(_) | Doing::Fetch => {
                let mut pace = 1.0;
                if self.doing == Doing::Fetch {
                    let next = toy.as_deref().filter(|t| !t.held()).and_then(|t| Some((t.at, t.calm(), self.towards(t.at, grounds)?)));
                    let Some((to, calm, next)) = next else {
                        // Put away, taken back, or too far: looking.
                        if let Some(t) = toy.as_deref() {
                            self.face = if t.at.x < self.at.x { -1.0 } else { 1.0 };
                        }
                        self.start(Doing::Sit, Duration::from_secs(3));
                        return 0.12;
                    };
                    let far = ground_of(self.at, grounds) != Some(next);
                    let land = if far { self.at.x.clamp(grounds[next].min.x + EDGE, (grounds[next].max.x - EDGE).max(grounds[next].min.x + EDGE)) } else { to.x };
                    let gap = (land - self.at.x).abs();
                    if gap > 1.0 {
                        self.face = (land - self.at.x).signum();
                    }
                    if far && gap < LEAP_FAR {
                        let land = Pos2::from(floor(Pos2::new(land, grounds[next].max.y - 1.0)));
                        self.chasing = true;
                        self.leap(land, to);
                        return 0.0;
                    }
                    if !far && gap < 18.0 {
                        if calm {
                            // Got it: on its back with it first, after a bound.
                            self.mad = 0.0;
                            self.act = (Move::Stalk, 0.0);
                            self.bag.clear();
                            self.next_move();
                            self.bag.retain(|m| *m != Move::Back);
                            self.bag.push(Move::Back);
                            self.act = (Move::Stalk, 0.0);
                            self.start(Doing::Play, Duration::from_secs(60));
                        }
                        return 0.0;
                    }
                    pace = 3.6;
                }
                if let Doing::Trek(to) = self.doing {
                    // On another screen: walking to where it's the nearest, then a leap; on it: up to
                    // there, then a rest.
                    let goal = ground_of(to, grounds);
                    if goal.is_none() {
                        // On no screen (one unplugged meanwhile): it stays here.
                        self.start(Doing::Sit, Duration::from_secs(3));
                        return 0.12;
                    }
                    let far = goal != ground_of(self.at, grounds);
                    let land = goal.map_or(to.x, |k| if far { self.at.x.clamp(grounds[k].min.x + EDGE, (grounds[k].max.x - EDGE).max(grounds[k].min.x + EDGE)) } else { to.x });
                    let gap = (land - self.at.x).abs();
                    if far && gap < LEAP_FAR {
                        if gap > 1.0 {
                            self.face = (land - self.at.x).signum();
                        }
                        let (x, y) = floor(Pos2::new(land, to.y - 1.0));
                        let to_land = Pos2::new(x, y);
                        self.leap(to_land, to);
                        return 0.0;
                    }
                    if gap < 6.0 {
                        let t = self.secs(5, 12);
                        self.start(Doing::Sit, t);
                        return 0.12;
                    }
                    self.face = (land - self.at.x).signum();
                    pace = 1.6;
                }
                if self.doing == Doing::Visit {
                    match matheo {
                        Some(m) if (m.x - self.at.x).abs() > 44.0 + stretch(self.breed) => self.face = (m.x - self.at.x).signum(),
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
                let x = self.at.x + self.face * self.speed() * pace * dt;
                let (stand, ground) = floor(Pos2::new(x, self.at.y - 1.0));
                // Strolling, the dachshund turns back before its long nose is off the screen.
                let nose = x + self.face * stretch(self.breed);
                let out = self.doing == Doing::Walk && (floor(Pos2::new(nose, self.at.y - 1.0)).0 - nose).abs() > 0.5;
                if (stand - x).abs() > 0.5 || out {
                    // An edge: back the other way.
                    self.face = -self.face;
                    if matches!(self.doing, Doing::Trek(_) | Doing::Fetch) {
                        self.start(Doing::Walk, Duration::from_secs(3));
                    }
                } else {
                    self.stride += (x - self.at.x).abs();
                    self.at.x = x;
                }
                // Up or down a step (the Dock): quickly, not at once.
                self.at.y += (ground - self.at.y) * (1.0 - (-14.0 * dt).exp());
            }
            Doing::Sit | Doing::Sleep | Doing::Mess => {
                let ground = floor(self.at - Vec2::new(0.0, 1.0)).1;
                self.at.y = ground;
            }
            Doing::Rescue { home } => {
                let Some(m) = matheo else {
                    self.give_up();
                    return 0.2;
                };
                let here = ground_of(self.at, grounds);
                let to = if here == ground_of(m, grounds) {
                    // Beside him on his place's side, its mouth at his leaf.
                    let side = if home > m.x { 1.0 } else { -1.0 };
                    let to = m.x + side * (RESCUE_STAND + stretch(self.breed));
                    if (to - self.at.x).abs() < 3.0 {
                        self.face = -side;
                        self.start(Doing::Tow { home, side, x: m.x }, Duration::from_secs(600));
                        return 0.0;
                    }
                    to
                } else {
                    // He's on another screen: to where it's the nearest, then a leap (as after its toy).
                    let Some(next) = self.towards(m, grounds) else {
                        self.give_up();
                        return 0.2;
                    };
                    let g = grounds[next];
                    let land = self.at.x.clamp(g.min.x + EDGE, (g.max.x - EDGE).max(g.min.x + EDGE));
                    if (land - self.at.x).abs() < LEAP_FAR {
                        if (land - self.at.x).abs() > 1.0 {
                            self.face = (land - self.at.x).signum();
                        }
                        self.rescuing = Some(home);
                        self.leap(Pos2::from(floor(Pos2::new(land, g.max.y - 1.0))), m);
                        return 0.0;
                    }
                    land
                };
                self.face = (to - self.at.x).signum();
                // Flat out, a moment to get going, slowing down as it gets there.
                let gap = (to - self.at.x).abs();
                let going = 0.3 + 0.7 * smooth((now - self.since).as_secs_f32() / 0.35);
                let x = self.at.x + self.face * ((self.speed() * RESCUE_RUN * going).min(90.0 + gap * 5.0) * dt).min(gap);
                let (stand, ground) = floor(Pos2::new(x, self.at.y - 1.0));
                if (stand - x).abs() > 0.5 {
                    // An edge between it and him.
                    self.give_up();
                    return 0.2;
                }
                self.stride += (x - self.at.x).abs();
                self.at.x = x;
                self.at.y += (ground - self.at.y) * (1.0 - (-14.0 * dt).exp());
            }
            Doing::Tow { home, side, x } => {
                let t = (now - self.since).as_secs_f32();
                if t >= TOW_TIP {
                    // By tugs, backwards, its legs stepping as he comes.
                    let go = (TOW_PULL * (0.3 + 1.7 * tug(t).powi(2)) * dt).min((home - x).abs());
                    let to = x + side * go;
                    let edge = |x: f32| (floor(Pos2::new(x, self.at.y - 1.0)).0 - x).abs() > 0.5;
                    let blocked = edge(to) || edge(self.at.x + side * go);
                    if blocked || (home - x).abs() < 0.5 {
                        // Home (or as near as an edge lets it): proud, a heart.
                        self.towed = Some(!blocked);
                        self.tug_reach = 0.0;
                        self.patted = Some(now);
                        let t = self.secs(6, 12);
                        self.start(Doing::Sit, t);
                        return 0.0;
                    }
                    self.stride += go;
                    self.doing = Doing::Tow { home, side, x: to };
                }
                self.at.y = floor(self.at - Vec2::new(0.0, 1.0)).1;
                return 0.0;
            }
        }
        if now >= self.until && self.doing == Doing::Mess {
            // Left behind it; off it goes, as if nothing had happened.
            self.left = Some(self.at - Vec2::new(self.face * (14.0 + stretch(self.breed)), 0.0));
            self.start(Doing::Walk, Duration::from_secs(3));
        } else if now >= self.until {
            self.next(matheo, grounds, toy.as_deref());
        }
        let hearts = self.patted.is_some_and(|t| t.elapsed().as_secs_f32() < 1.4);
        match self.doing {
            _ if hearts => 0.0,
            Doing::Walk | Doing::Visit | Doing::Trek(_) | Doing::Out { .. } | Doing::Leap { .. } => 0.033,
            Doing::Fetch | Doing::Rescue { .. } | Doing::Tow { .. } => 0.0,
            Doing::Play => 0.02,
            Doing::Mess => 0.05,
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
            Doing::Out { .. } | Doing::Leap { .. } => Pose::Jump,
            Doing::Walk | Doing::Visit | Doing::Trek(_) | Doing::Fetch => Pose::Walk(self.stride / 6.5),
            Doing::Rescue { .. } => Pose::Run(self.stride / BOUND * std::f32::consts::TAU),
            // Backwards: its legs the other way.
            Doing::Tow { .. } => Pose::Tug(-self.stride / 4.0, self.tug_reach),
            Doing::Sit | Doing::Mess | Doing::Play => Pose::Sit,
            Doing::Sleep => Pose::Sleep,
        };
        // Straining: trembling, its eyes shut.
        let strain = self.doing == Doing::Mess;
        let shake = if strain { (t * 45.0).sin() * 0.7 * smooth(t / 0.6) } else { 0.0 };
        let foot = self.at - origin;
        let glad = pat.is_some() || strain;
        if let Some(sunk) = self.sunk() {
            // Its hole, and what is out of it.
            let open = smooth(t / 0.15) * smooth((BURROW_LASTS.as_secs_f32() - t) / 0.15);
            painter.add(egui::Shape::ellipse_filled(foot, Vec2::new(21.0 + stretch(self.breed), 4.0) * open, Color32::from_rgba_unmultiplied(38, 26, 20, 210)));
            let out = painter.with_clip_rect(painter.clip_rect().intersect(Rect::everything_above(foot.y + 1.5)));
            paint_pet(&out, self.breed, foot + Vec2::new(0.0, sunk), self.face, pose, 0.0, glad, now);
            return;
        }
        if self.doing == Doing::Play {
            let (pose, turn, high, aside, joy) = self.madness();
            paint_pet_turned(painter, self.breed, foot + Vec2::new(aside, 0.0), self.face, pose, high, joy, now, turn);
        } else if let Pose::Run(phase) = pose {
            // Off the floor stretched out, rocking from its back legs to its front ones.
            paint_pet_turned(painter, self.breed, foot, self.face, pose, phase.sin().max(0.0) * 7.0, false, now, -phase.cos() * if stretch(self.breed) > 0.0 { 0.06 } else { 0.13 });
        } else {
            paint_pet(painter, self.breed, foot + Vec2::new(shake, 0.0), self.face, pose, hop, glad, now);
        }
        if let Some(p) = pat.filter(|_| self.kind() == Kind::Dragon && pose != Pose::Sleep) {
            flame(painter, foot + Vec2::new(0.0, -hop), self.face, pose, p);
        }
        if let Some(p) = pat {
            let k = p / 1.4;
            let c = foot + Vec2::new(self.face * (14.0 + stretch(self.breed)), -44.0 - 26.0 * k);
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
                let c = foot + Vec2::new(self.face * (16.0 + stretch(self.breed) + 8.0 * z), -20.0 - 18.0 * z);
                painter.text(c, egui::Align2::CENTER_CENTER, "z", FontId::proportional(9.0 + 5.0 * z), Color32::from_rgb(90, 110, 150).gamma_multiply(1.0 - z));
            }
        }
    }
}

/// The baby dragon patted, `p` seconds on: a little flame out of its mouth, then a puff of smoke rising.
fn flame(painter: &egui::Painter, foot: Pos2, face: f32, pose: Pose, p: f32) {
    let (x, y) = if pose == Pose::Sit { (16.0, -21.5) } else { (21.0, -17.5) };
    let mouth = foot + Vec2::new(face * x, y);
    if p < 0.8 {
        let out = smooth(p / 0.15) * smooth((0.8 - p) / 0.2);
        for k in (0..7).rev() {
            let f = k as f32 / 6.0;
            let flicker = ((p * 40.0 + k as f32 * 1.7).sin()) * 1.2 * f;
            let c = mouth + Vec2::new(face * (3.0 + 17.0 * f * out), -1.5 * f + flicker);
            let r = (1.6 + 3.6 * f) * out;
            let (red, green) = (255, 236 - (150.0 * f) as u8);
            painter.circle_filled(c, r, Color32::from_rgba_unmultiplied(red, green, 60, (240.0 * (1.0 - 0.45 * f)) as u8));
        }
        painter.circle_filled(mouth + Vec2::new(face * 4.0, -0.4), 1.8 * out, Color32::from_rgb(255, 250, 210));
    } else {
        // Two little puffs, rising and fading.
        let k = ((p - 0.8) / 0.6).min(1.0);
        for (dx, dy, r) in [(6.0f32, 0.0f32, 3.0f32), (10.0, -4.0, 2.2)] {
            let c = mouth + Vec2::new(face * (dx + 4.0 * k), dy - 16.0 * k);
            painter.circle_filled(c, r + 2.0 * k, Color32::from_rgba_unmultiplied(170, 170, 178, (150.0 * (1.0 - k)) as u8));
        }
    }
}

/// How long the pet strains, and how long the broom sweeps (seconds).
const MESS_LASTS: Duration = Duration::from_millis(2800);
pub(super) const SWEEP_LASTS: f32 = 1.5;

/// The pet's little accident at `at`, to be clicked (screen points).
pub(super) fn mess_rect(at: Pos2) -> Rect {
    Rect::from_min_max(at + Vec2::new(-15.0, -28.0), at + Vec2::new(15.0, 3.0))
}

/// The broom standing at `at`, beside Mathéo, to be clicked (screen points).
pub(super) fn broom_rect(at: Pos2) -> Rect {
    Rect::from_min_max(at + Vec2::new(-12.0, -46.0), at + Vec2::new(14.0, 3.0))
}

/// A small broom standing at `foot`, leaning (radians).
pub(super) fn paint_broom(painter: &egui::Painter, foot: Pos2, lean: f32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let (sin, cos) = lean.sin_cos();
    let p = |x: f32, y: f32| foot + Vec2::new(x * cos - y * sin, x * sin + y * cos);
    let f = |r: u8, g: u8, b: u8| Color32::from_rgb(r, g, b).gamma_multiply(alpha);
    painter.line_segment([p(0.0, -12.0), p(0.0, -42.0)], Stroke::new(2.8, f(178, 116, 66)));
    painter.circle_filled(p(0.0, -42.0), 1.8, f(206, 48, 58));
    painter.add(egui::Shape::convex_polygon(vec![p(-3.4, -12.0), p(3.4, -12.0), p(7.5, 0.0), p(-7.5, 0.0)], f(240, 200, 98), Stroke::NONE));
    for x in [-0.55f32, 0.0, 0.55] {
        painter.line_segment([p(x * 5.0, -8.5), p(x * 8.5, -0.8)], Stroke::new(0.9, f(204, 156, 60)));
    }
    painter.line_segment([p(-4.0, -11.0), p(4.0, -11.0)], Stroke::new(2.8, f(206, 48, 58)));
}

/// The pet's little accident at `at`, `shown` seconds after it was left, smiling, its fumes rising;
/// clicked, or the broom beside Mathéo, a broom sweeps it away (`sweep`, seconds since).
pub(super) fn paint_mess(painter: &egui::Painter, at: Pos2, shown: f32, sweep: Option<f32>, now: f64) {
    let c = Color32::from_rgb;
    let t = sweep.unwrap_or(0.0);
    // Swept: to the left, a little further at each stroke, smaller and smaller.
    let gone = smooth((t - 0.25) / 0.85);
    if gone < 1.0 {
        let k = 1.25 * smooth(shown / 0.3) * (1.0 - gone);
        let foot = at - Vec2::new(gone * 22.0, 0.0);
        let oval = |x: f32, y: f32, rx: f32, ry: f32, color: Color32| {
            painter.add(egui::Shape::ellipse_filled(foot + Vec2::new(x, y) * k, Vec2::new(rx, ry) * k, color));
        };
        let (brown, shade, shine) = (c(134, 88, 50), c(104, 66, 36), c(176, 126, 80));
        oval(0.0, 0.0, 11.0, 2.4, Color32::from_black_alpha(50));
        for (y, rx, ry) in [(-3.4, 9.5, 3.8), (-8.4, 6.8, 3.4), (-12.6, 4.0, 2.8)] {
            oval(0.0, y + 0.7, rx, ry, shade);
            oval(0.0, y, rx, ry, brown);
            oval(-rx * 0.4, y - ry * 0.35, rx * 0.28, ry * 0.22, shine);
        }
        painter.add(egui::Shape::convex_polygon([(-2.6, -13.6), (1.6, -19.0), (2.8, -13.2)].map(|(x, y)| foot + Vec2::new(x, y) * k).to_vec(), brown, Stroke::NONE));
        // Its face: two shiny eyes, a little smile.
        for x in [-2.7f32, 2.7] {
            oval(x, -8.2, 1.7, 2.0, Color32::WHITE);
            oval(x + 0.2, -7.9, 1.0, 1.3, c(40, 30, 26));
            oval(x - 0.2, -8.5, 0.4, 0.4, Color32::WHITE);
        }
        let smile: Vec<Pos2> = (0..=8)
            .map(|j| {
                let a = std::f32::consts::PI * (0.12 + 0.76 * j as f32 / 8.0);
                foot + Vec2::new(a.cos() * 3.0, -5.0 + a.sin() * 2.2) * k
            })
            .collect();
        painter.add(egui::Shape::line(smile, Stroke::new(1.1 * k, c(48, 28, 18))));
        // Its fumes: three wavy wisps rising, fading, one after another (gone once swept).
        let calm = smooth((shown - 0.5) / 0.6) * (1.0 - smooth(t / 0.2));
        for (j, x) in [-9.0f32, 0.5, 9.5].into_iter().enumerate() {
            let rise = ((now / 2.6 + j as f64 * 0.37) % 1.0) as f32;
            let fade = (rise * std::f32::consts::PI).sin() * calm;
            let base = if j == 1 { -25.0 } else { -16.0 };
            let wisp: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let h = i as f32 * 1.2;
                    at + Vec2::new(x + (h * 0.55 + rise * 5.0 + j as f32).sin() * 1.8, base - rise * 9.0 - h)
                })
                .collect();
            painter.add(egui::Shape::line(wisp, Stroke::new(1.5, c(168, 190, 84).gamma_multiply(0.85 * fade))));
        }
    }
    // The broom's strokes over it.
    if sweep.is_some() {
        let on = smooth(t / 0.25);
        let stroke = (t * 13.0).sin();
        let foot = at + Vec2::new(26.0 - on * (18.0 + 14.0 * gone) + on * stroke * 7.0, 0.0);
        paint_broom(painter, foot, 0.14 + on * stroke * 0.22, on * (1.0 - smooth((t - 1.15) / 0.35)));
    }
    // All clean: a few sparkles.
    let s = (t - 0.8) / 0.7;
    if (0.0..1.0).contains(&s) {
        for (x, y) in [(-10.0f32, -8.0f32), (2.0, -16.0), (12.0, -6.0)] {
            let r = 3.4 * (s * std::f32::consts::PI).sin();
            let m = at + Vec2::new(x, y - 6.0 * s);
            for d in [Vec2::new(r, 0.0), Vec2::new(0.0, r)] {
                painter.line_segment([m - d, m + d], Stroke::new(1.4, c(255, 224, 120)));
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
    /// At a gallop, at this point of its bound (radians): stretched out, then gathered.
    Run(f32),
    /// Pulling Mathéo by a leaf, backwards: its legs at this step (radians), its head raised or
    /// lowered (points, down positive).
    Tug(f32, f32),
}

/// A breed's coat.
struct Coat {
    fur: Color32,
    /// Its markings (the husky's back, the spots, the stripes), its belly and muzzle, its eyes.
    dark: Color32,
    light: Color32,
    eye: Color32,
    /// The legs on the far side, the near ones, their paws; the ears; the tail and its tip.
    far: Color32,
    leg: Color32,
    paw: Color32,
    ear: Color32,
    tail: Color32,
    tip: Color32,
}

/// How much longer than the others it is, on each side of its middle (points): the dachshund, far too
/// long on purpose.
fn stretch(breed: Breed) -> f32 {
    if breed == Breed::Dachshund { 24.0 } else { 0.0 }
}

fn coat(breed: Breed) -> Coat {
    let c = Color32::from_rgb;
    match breed {
        // Black and white, brown eyes.
        Breed::Husky => {
            let (fur, dark, light) = (c(50, 50, 58), c(32, 32, 38), c(244, 245, 248));
            Coat { fur, dark, light, eye: c(142, 86, 44), far: dark, leg: fur, paw: light, ear: fur, tail: fur, tip: light }
        }
        Breed::Golden => {
            let (fur, dark, light) = (c(234, 186, 108), c(204, 146, 70), c(252, 230, 186));
            Coat { fur, dark, light, eye: c(150, 92, 48), far: dark, leg: fur, paw: light, ear: dark, tail: fur, tip: light }
        }
        Breed::Dalmatian => {
            let (fur, dark, light) = (c(234, 235, 240), c(54, 54, 62), c(252, 252, 254));
            Coat { fur, dark, light, eye: c(104, 70, 48), far: c(200, 202, 210), leg: fur, paw: light, ear: dark, tail: fur, tip: dark }
        }
        // Black and tan, its paws too (the « bas rouge »).
        Breed::Beauceron => {
            let (fur, dark, light) = (c(66, 64, 74), c(44, 43, 51), c(212, 138, 76));
            Coat { fur, dark, light, eye: c(190, 122, 62), far: dark, leg: fur, paw: light, ear: dark, tail: fur, tip: fur }
        }
        Breed::Dachshund => {
            let (fur, dark, light) = (c(172, 96, 52), c(122, 62, 36), c(222, 156, 100));
            Coat { fur, dark, light, eye: c(110, 66, 36), far: dark, leg: fur, paw: light, ear: dark, tail: fur, tip: fur }
        }
        Breed::SharPei => {
            let (fur, dark, light) = (c(224, 182, 128), c(190, 142, 90), c(196, 146, 98));
            Coat { fur, dark, light, eye: c(110, 72, 44), far: c(188, 142, 92), leg: fur, paw: light, ear: c(158, 108, 64), tail: fur, tip: fur }
        }
        Breed::Ginger => {
            let (fur, dark, light) = (c(238, 152, 70), c(198, 106, 42), c(253, 232, 200));
            Coat { fur, dark, light, eye: c(120, 192, 92), far: c(214, 128, 56), leg: fur, paw: light, ear: fur, tail: fur, tip: fur }
        }
        Breed::Siamese => {
            let (fur, dark, light) = (c(240, 224, 198), c(104, 76, 64), c(252, 243, 228));
            Coat { fur, dark, light, eye: c(98, 178, 246), far: c(84, 60, 52), leg: dark, paw: dark, ear: dark, tail: dark, tip: dark }
        }
        Breed::Chartreux => {
            let (fur, dark, light) = (c(128, 140, 162), c(100, 110, 132), c(164, 175, 196));
            Coat { fur, dark, light, eye: c(244, 172, 56), far: dark, leg: fur, paw: light, ear: fur, tail: fur, tip: fur }
        }
        Breed::Bengal => {
            let (fur, dark, light) = (c(224, 172, 108), c(46, 32, 26), c(248, 226, 188));
            Coat { fur, dark, light, eye: c(142, 196, 84), far: c(188, 136, 80), leg: fur, paw: c(236, 190, 130), ear: fur, tail: fur, tip: dark }
        }
        // Green scales, a cream belly, amber eyes; its horns (`ear`) cream, its spikes and the tip
        // of its tail dark green.
        Breed::Dragon => {
            let (fur, dark, light) = (c(112, 188, 96), c(58, 128, 72), c(246, 224, 156));
            Coat { fur, dark, light, eye: c(250, 182, 44), far: c(82, 152, 78), leg: fur, paw: c(92, 164, 84), ear: c(250, 236, 196), tail: fur, tip: dark }
        }
    }
}

/// A puppy or a kitten of `breed` (a baby's looks: a big round head, big eyes, a round body, stubby legs) standing at `foot` (between its paws), facing `face` (1 right), `hop`
/// points off the floor, `glad` (eyes closed with pleasure).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_pet(painter: &egui::Painter, breed: Breed, foot: Pos2, face: f32, pose: Pose, hop: f32, glad: bool, now: f64) {
    paint_pet_turned(painter, breed, foot, face, pose, hop, glad, now, 0.0);
}

/// The same, turned over by `turn` (radians, forwards) about its middle: on its back at π, lying on
/// the floor.
#[allow(clippy::too_many_arguments)]
fn paint_pet_turned(painter: &egui::Painter, breed: Breed, foot: Pos2, face: f32, pose: Pose, hop: f32, glad: bool, now: f64, turn: f32) {
    let dog = breed.kind() == Kind::Dog;
    let dragon = breed.kind() == Kind::Dragon;
    let long = stretch(breed);
    let Coat { fur, dark, light, eye, far, leg: limb, paw, ear, tail, tip } = coat(breed);
    let (sin, cos) = (turn * face).sin_cos();
    let rot = |v: Vec2| Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
    // Over, its big head is under it: lifted for it to lie on the floor.
    let middle = foot - Vec2::new(0.0, 13.0 + hop + 9.0 * (1.0 - cos) / 2.0);
    let at = |x: f32, y: f32| middle + rot(Vec2::new(x * face, y + 13.0));
    let oval = |x: f32, y: f32, rx: f32, ry: f32, color: Color32| {
        if turn == 0.0 {
            painter.add(egui::Shape::ellipse_filled(at(x, y), Vec2::new(rx, ry), color));
        } else {
            let c = at(x, y);
            let pts: Vec<Pos2> = (0..28).map(|k| Vec2::angled(k as f32 / 28.0 * std::f32::consts::TAU)).map(|a| c + rot(Vec2::new(a.x * rx, a.y * ry))).collect();
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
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
    // The dalmatian's spots (x, y, size).
    let spots = |of: &[(f32, f32, f32)]| {
        if breed == Breed::Dalmatian {
            for &(x, y, r) in of {
                oval(x, y, r, r * 0.85, dark);
            }
        }
    };
    // The bengal's rosettes (x, y, size): black rings, brown at their heart.
    let rosettes = |of: &[(f32, f32, f32)]| {
        if breed == Breed::Bengal {
            for &(x, y, r) in of {
                oval(x, y, r, r * 0.8, dark);
                oval(x + r * 0.12, y + r * 0.1, r * 0.58, r * 0.45, Color32::from_rgb(166, 102, 54));
            }
        }
    };
    // And the rings on its tail, its tip dark.
    let rings = |of: &[(f32, f32)]| {
        if breed == Breed::Bengal {
            for &(x, y) in of {
                painter.circle_filled(at(x, y), 2.3, tip);
            }
        }
    };
    let pink = Color32::from_rgb(240, 160, 170);
    let ink = Color32::from_rgb(40, 40, 48);
    // Its shadow, smaller off the floor.
    painter.add(egui::Shape::ellipse_filled(foot, Vec2::new(15.0 + long, 3.0) * (1.0 - hop / 40.0).max(0.4), Color32::from_black_alpha(50)));
    let wag = (now as f32 * if dog { 11.0 } else if dragon { 5.0 } else { 3.0 }).sin();
    // The dragon's: a spike pointing out from (x, y) along (nx, ny); its wing from its shoulder at
    // (x, y), backwards and up, `open` from folded (0) to spread (1); the arrow at the tip of its
    // tail at (x, y), pointing from (fx, fy).
    let spike = |x: f32, y: f32, nx: f32, ny: f32| {
        tri((x - ny * 2.2, y + nx * 2.2), (x + nx * 4.2, y + ny * 4.2), (x + ny * 2.2, y - nx * 2.2), dark);
    };
    let wing = |x: f32, y: f32, open: f32, skin: Color32| {
        let root = (x, y);
        let tips = [(x - 2.0 - 4.0 * (1.0 - open), y - 6.0 - 12.0 * open), (x - 10.0 + 2.0 * (1.0 - open), y - 3.0 - 9.0 * open), (x - 15.0 + 4.0 * (1.0 - open), y - 4.0 * open)];
        let sag = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0 * 0.75 + root.0 * 0.25, (a.1 + b.1) / 2.0 * 0.75 + root.1 * 0.25);
        let back = (x - 8.0, y + 1.5);
        let edge = [tips[0], sag(tips[0], tips[1]), tips[1], sag(tips[1], tips[2]), tips[2], back];
        for w in edge.windows(2) {
            tri(root, w[0], w[1], skin);
        }
        for (k, tip) in tips.into_iter().enumerate() {
            painter.line_segment([at(root.0, root.1), at(tip.0, tip.1)], Stroke::new(if k == 0 { 1.8 } else { 0.9 }, dark));
        }
        painter.circle_filled(at(tips[0].0, tips[0].1), 1.0, dark);
    };
    let arrow = |x: f32, y: f32, fx: f32, fy: f32| {
        let d = Vec2::new(x - fx, y - fy).normalized();
        let n = Vec2::new(-d.y, d.x);
        let p = |a: f32, b: f32| (x + d.x * a + n.x * b, y + d.y * a + n.y * b);
        tri(p(-1.5, 3.4), p(6.0, 0.0), p(-1.5, -3.4), tip);
        tri(p(-1.5, 3.4), p(0.8, 0.0), p(-1.5, -3.4), tip);
    };
    let skin = Color32::from_rgb(150, 212, 126);
    let flap = match pose {
        Pose::Jump | Pose::Run(_) => 0.5 + 0.5 * (now as f32 * 16.0).sin(),
        Pose::Walk(_) | Pose::Tug(..) => 0.3 + 0.12 * (now as f32 * 5.0).sin(),
        _ => 0.08,
    };
    let sleeping = pose == Pose::Sleep;
    let blush = Color32::from_rgba_unmultiplied(244, 130, 150, 110);
    // Its head, a baby's: big and round, centred at (hx, hy); ears, face, big shiny eyes set low, a
    // little nose, pink cheeks.
    let head = |hx: f32, hy: f32| {
        let h = |x: f32, y: f32| (hx + x, hy + y);
        if dragon {
            // Two little horns, curving back; a spiky frill behind its cheek.
            tri(h(-7.0, -7.5), h(-12.5, -17.0), h(-2.5, -10.5), ear);
            tri(h(0.5, -10.8), h(-2.0, -20.0), h(5.0, -9.8), ear);
            tri(h(-11.5, -3.0), h(-17.0, -6.5), h(-10.5, 2.0), dark);
            tri(h(-11.0, 1.5), h(-15.5, 4.0), h(-9.0, 5.5), dark);
            oval(hx, hy, 12.0, 11.0, fur);
            // A round snout, two nostrils, a big smile.
            oval(hx + 6.2, hy + 5.0, 7.4, 4.8, fur);
            oval(hx + 5.0, hy + 7.4, 6.4, 2.4, light);
            painter.circle_filled(at(hx + 10.6, hy + 3.0), 0.9, dark);
            painter.circle_filled(at(hx + 7.6, hy + 2.6), 0.9, dark);
            curve(&[(hx + 1.6, hy + 7.0), (hx + 6.4, hy + 9.4), (hx + 12.0, hy + 6.6)], 1.0, dark);
        } else if breed == Breed::SharPei {
            // Tiny folded ears, folds all over its forehead, a big padded muzzle.
            oval(hx, hy, 12.6, 11.2, fur);
            tri(h(-11.4, -6.8), h(-4.6, -11.2), h(-9.6, -1.6), ear);
            tri(h(5.0, -11.2), h(11.4, -7.0), h(10.2, -2.4), ear);
            for (y, w) in [(-7.6f32, 3.2f32), (-4.6, 4.4)] {
                curve(&[(hx + 0.8 - w, hy + y + 0.6), (hx + 0.8, hy + y - 1.6), (hx + 0.8 + w, hy + y + 0.4)], 1.0, dark);
            }
            // Its cheek's folds, hanging.
            curve(&[(hx - 8.6, hy + 1.5), (hx - 9.0, hy + 6.0), (hx - 4.0, hy + 9.0)], 1.0, dark);
            curve(&[(hx - 4.6, hy + 4.0), (hx - 5.4, hy + 7.5), (hx - 1.2, hy + 9.6)], 1.0, dark);
            oval(hx + 5.6, hy + 6.0, 7.6, 5.0, Color32::from_rgb(164, 116, 72));
            oval(hx + 5.8, hy + 5.6, 7.4, 4.8, light);
            oval(hx + 8.6, hy + 2.6, 2.7, 1.7, ink);
            curve(&[(hx + 2.0, hy + 8.4), (hx + 5.0, hy + 6.4), (hx + 8.6, hy + 7.4)], 1.0, ink);
            curve(&[(hx + 8.6, hy + 7.4), (hx + 10.6, hy + 6.6), (hx + 11.8, hy + 8.0)], 1.0, ink);
        } else if dog && breed != Breed::Husky {
            // Soft ears hanging down: the far one behind its head, the near one over it.
            let flap = |x: f32, y: f32, rx: f32, ry: f32, lean: f32| {
                let (sin, cos) = lean.sin_cos();
                let pts: Vec<Pos2> = (0..20)
                    .map(|k| {
                        let (s, c) = (k as f32 / 20.0 * std::f32::consts::TAU).sin_cos();
                        at(hx + x + c * rx * cos - s * ry * sin, hy + y + c * rx * sin + s * ry * cos)
                    })
                    .collect();
                painter.add(egui::Shape::convex_polygon(pts, ear, Stroke::NONE));
            };
            let dalmatian = breed == Breed::Dalmatian;
            if dalmatian {
                flap(10.2, -5.0, 3.0, 6.0, -0.55);
            } else {
                flap(10.5, -3.5, 3.6, 7.0, -0.35);
            }
            oval(hx, hy, 12.0, 11.0, fur);
            spots(&[(hx - 1.5, hy - 7.6, 1.9), (hx + 3.6, hy - 8.2, 1.1)]);
            if dalmatian {
                // White on white: its muzzle shaded under, its nose in the middle of it, a little
                // smile on each side.
                oval(hx + 4.6, hy + 6.2, 5.6, 3.9, Color32::from_rgb(210, 213, 224));
                oval(hx + 4.6, hy + 5.8, 5.4, 3.7, light);
                painter.line_segment([at(hx + 5.4, hy + 5.0), at(hx + 5.4, hy + 7.4)], Stroke::new(0.8, ink));
                for side in [-1.0f32, 1.0] {
                    curve(&[(hx + 5.4, hy + 7.4), (hx + 5.4 + side * 1.2, hy + 9.0), (hx + 5.4 + side * 2.4, hy + 7.0)], 0.8, ink);
                }
                oval(hx + 5.4, hy + 4.5, 2.1, 1.4, ink);
            } else if breed == Breed::Dachshund {
                // Its muzzle's long too.
                oval(hx + 7.6, hy + 5.6, 9.2, 3.6, light);
                oval(hx + 16.0, hy + 3.8, 2.0, 1.6, ink);
                painter.line_segment([at(hx + 14.4, hy + 7.0), at(hx + 9.0, hy + 7.2)], Stroke::new(1.0, ink));
            } else {
                oval(hx + 4.8, hy + 5.6, 5.4, 3.6, light);
                oval(hx + 8.4, hy + 4.2, 2.0, 1.5, ink);
                painter.line_segment([at(hx + 7.6, hy + 7.4), at(hx + 5.8, hy + 7.0)], Stroke::new(1.0, ink));
            }
            if breed == Breed::Beauceron {
                // Its tan eyebrows.
                oval(hx - 3.0, hy - 5.2, 1.7, 1.2, light);
                oval(hx + 4.4, hy - 5.4, 1.7, 1.2, light);
            }
            if dalmatian {
                flap(-11.0, -2.5, 3.5, 7.0, 0.5);
            } else if breed == Breed::Dachshund {
                flap(-9.0, 1.5, 4.2, 9.6, 0.2);
            } else {
                flap(-10.0, -0.5, 3.8, 7.8, 0.3);
            }
        } else if dog {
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
            tri(h(-10.5, -2.0), h(e1.0, e1.1), h(-2.0, -9.5), ear);
            tri(h(2.0, -10.0), h(e2.0, e2.1), h(10.5, -2.5), ear);
            tri(h(-8.5, -4.5), h(e1.0 + 0.8, e1.1 + 4.0), h(-3.5, -8.5), pink);
            tri(h(3.5, -9.0), h(e2.0 - 0.6, e2.1 + 4.0), h(8.5, -4.5), pink);
            oval(hx, hy, 11.5, 10.5, fur);
            if matches!(breed, Breed::Ginger | Breed::Bengal) {
                for k in 0..3 {
                    let x = -2.5 + k as f32 * 2.5;
                    painter.line_segment([at(hx + x, hy - 10.0), at(hx + x * 0.8, hy - 6.5)], Stroke::new(1.3, dark));
                }
            }
            if breed == Breed::Bengal {
                // Its cheeks' stripes, from the corner of its eyes.
                painter.line_segment([at(hx - 10.6, hy + 0.4), at(hx - 7.2, hy + 1.6)], Stroke::new(1.3, dark));
                painter.line_segment([at(hx - 10.2, hy + 3.8), at(hx - 7.6, hy + 4.0)], Stroke::new(1.3, dark));
            }
            if breed == Breed::Siamese {
                // Its dark mask, softly edged.
                oval(hx + 1.5, hy + 2.8, 8.6, 6.6, Color32::from_rgb(176, 146, 124));
                oval(hx + 1.8, hy + 3.2, 7.4, 5.6, dark);
            } else {
                oval(hx + 2.5, hy + 5.0, 4.6, 3.0, light);
            }
            tri(h(3.2, 3.0), h(5.4, 3.0), h(4.3, 4.6), pink);
            for dy in [4.4f32, 6.2] {
                painter.line_segment([at(hx + 7.5, hy + dy), at(hx + 14.5, hy + dy - 1.0 + (dy - 4.4) * 0.9)], Stroke::new(0.7, Color32::from_rgb(120, 90, 70)));
            }
        }
        // Pink cheeks.
        oval(hx - 5.5, hy + 5.0, 2.3, 1.4, blush);
        // Its eyes: big and shiny (looking ahead), closed asleep, happy arcs when glad.
        let r = if dog { 3.3 } else { 3.6 };
        // Closed, light on a dark face.
        let lid = if matches!(breed, Breed::Beauceron | Breed::Siamese) { Color32::from_rgb(246, 226, 200) } else { ink };
        // The dalmatian's all black, on each side of its nose.
        let (r, eye, eyes) = if breed == Breed::Dalmatian {
            (2.9, ink, [(-2.6, 0.3), (7.0, 0.0)])
        } else if breed == Breed::SharPei {
            // Small, sunk in its folds.
            (2.5, eye, [(-3.2, 0.2), (5.0, -0.6)])
        } else if breed == Breed::Dachshund {
            // All black, level, well apart above its muzzle: ringed and close together, it squinted.
            (2.8, ink, [(-3.4, -1.0), (4.6, -1.0)])
        } else if dragon {
            // Above its snout.
            (3.4, eye, [(-3.6, -1.4), (3.4, -2.0)])
        } else { (r, eye, [(-3.0, 0.8), (4.2, 0.5)])
        };
        for (x, y) in eyes {
            let c = at(hx + x, hy + y);
            if sleeping {
                let pts: Vec<Pos2> = (0..=6).map(|k| c + rot(Vec2::angled(std::f32::consts::PI * (k as f32 / 6.0)) * r * 0.8)).collect();
                painter.add(egui::Shape::line(pts, Stroke::new(1.3, lid)));
            } else if glad {
                let pts: Vec<Pos2> = (0..=6).map(|k| c + rot(Vec2::angled(std::f32::consts::PI * (1.0 + k as f32 / 6.0)) * r * 0.9)).collect();
                painter.add(egui::Shape::line(pts, Stroke::new(1.5, lid)));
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
        painter.line_segment([at(x, -8.0), at(toe.0, toe.1)], Stroke::new(if dog || dragon { 5.4 } else { 4.8 }, color));
        if breed == Breed::Bengal {
            // Its black bands.
            for k in [0.35f32, 0.7] {
                let (x, y) = (x + (toe.0 - x) * k, -8.0 + 6.5 * k);
                painter.line_segment([at(x - 2.2, y + 0.4), at(x + 1.6, y - 0.4)], Stroke::new(1.2, dark));
            }
        }
        oval(toe.0 + 0.6, toe.1, 3.1, 2.1, paw);
    };
    // The shar-pei's folds on its body: arcs, one behind the other.
    let folds = |of: &[(f32, f32, f32)]| {
        if breed == Breed::SharPei {
            for &(x, y, tall) in of {
                curve(&[(x + 1.2, y - tall), (x - 1.8, y), (x + 1.7, y + tall)], 1.4, Color32::from_rgb(238, 204, 156));
                curve(&[(x, y - tall), (x - 3.0, y), (x + 0.5, y + tall)], 1.0, dark);
            }
        }
    };
    // The dachshund's endless body, from its rump to its chest, its middle at `mid` (its height).
    let sausage = |rump: (f32, f32), mid: f32, chest: (f32, f32)| {
        oval(rump.0, rump.1, 7.6, 6.4, fur);
        oval(chest.0, chest.1, 7.8, 7.0, fur);
        // The curve goes halfway to its middle point.
        let bend = |by: f32| (0.0, 2.0 * mid - (rump.1 + chest.1) / 2.0 + by);
        curve(&[rump, bend(0.0), chest], 12.4, fur);
        curve(&[(rump.0 + 3.0, rump.1 + 4.0), bend(4.0), (chest.0, chest.1 + 4.0)], 3.6, light);
    };
    match pose {
        Pose::Walk(_) | Pose::Jump | Pose::Run(_) | Pose::Tug(..) => {
            let (s, tuck) = match pose {
                // Its back legs together, its front ones together.
                Pose::Run(phase) => (0.0, 1.5 * phase.sin()),
                Pose::Walk(phase) | Pose::Tug(phase, _) => (phase.sin(), 0.0),
                _ => (0.0, 1.0),
            };
            // Its legs, the far ones darker; a trot (diagonal pairs together); tucked in the air.
            leg(-6.0 - long + tuck * 2.0, s - tuck, far, far);
            leg(7.5 + long - tuck * 2.0, -s + tuck, far, far);
            if dragon {
                wing(4.0, -17.0, flap * 0.9, far);
            }
            // Its little tail: a fluffy curl (the dog's, wagging), up and swaying (the cat's).
            if long > 0.0 {
                // Thin and straight, up in the air.
                curve(&[(-6.0 - long, -10.0), (-14.0 - long, -11.0), (-19.0 - long, -20.0 + wag * 2.5)], 3.2, tail);
            } else if dragon {
                // Long, out behind, swaying, its arrow at the end.
                curve(&[(-8.0, -10.0), (-19.0, -7.0), (-24.0, -13.0 + wag * 2.5)], 5.0, tail);
                arrow(-24.0, -13.0 + wag * 2.5, -19.0, -7.0);
            } else if dog {
                curve(&[(-9.0, -12.0), (-17.0, -18.0 + wag * 2.0), (-11.0, -22.0 + wag * 1.5)], 5.6, tail);
                painter.circle_filled(at(-11.0, -22.0 + wag * 1.5), 2.8, tip);
            } else {
                curve(&[(-8.0, -11.0), (-16.0, -16.0), (-14.0 + wag * 1.5, -26.0)], 4.6, tail);
                rings(&[(-12.4, -15.2), (-13.9, -20.2 + wag * 0.2), (-14.0 + wag * 1.5, -26.0)]);
            }
            // A round little body.
            if long > 0.0 {
                // Its middle sags and sways a little after its steps; arched off the floor.
                let mid = match pose {
                    Pose::Run(phase) => -10.0 - 3.5 * phase.sin(),
                    Pose::Jump => -14.0,
                    _ => -8.2 + s * 1.2,
                };
                sausage((-3.0 - long, -9.5), mid, (3.0 + long, -10.5));
            } else {
                oval(0.0, -11.0, if dog || dragon { 11.5 } else { 10.5 }, 7.5, fur);
                oval(1.0, -8.5, if dog || dragon { 8.5 } else { 7.5 }, 3.8, light);
            }
            if dragon {
                // The scales of its belly; spikes down its back; its near wing over it.
                for x in [-4.0f32, 0.0, 4.0] {
                    painter.line_segment([at(x + 1.0, -10.6), at(x + 1.4, -5.6)], Stroke::new(0.9, Color32::from_rgb(222, 190, 112)));
                }
                spike(-7.5, -16.8, -0.35, -0.94);
                spike(-3.0, -18.2, -0.1, -1.0);
                spike(1.5, -18.3, 0.05, -1.0);
                wing(2.0, -15.5, flap, skin);
            }
            folds(&[(-6.0, -13.0, 2.8), (-1.0, -13.2, 3.6)]);
            rosettes(&[(-6.8, -12.5, 2.1), (-2.6, -15.2, 2.1), (-2.4, -10.8, 1.8), (1.8, -13.0, 2.0)]);
            spots(&[(-6.5, -13.5, 1.9), (-1.5, -16.0, 1.6), (-3.0, -11.0, 1.2), (3.5, -12.5, 1.5)]);
            if breed == Breed::Husky {
                oval(-1.5, -15.5, 7.5, 2.6, dark);
            } else if breed == Breed::Ginger {
                for x in [-5.5f32, -1.5] {
                    painter.line_segment([at(x, -17.5), at(x + 1.0, -13.5)], Stroke::new(1.6, dark));
                }
            }
            leg(-8.5 - long + tuck * 2.0, -s - tuck, limb, paw);
            leg(5.0 + long - tuck * 2.0, s + tuck, limb, paw);
            let reach = if let Pose::Tug(_, reach) = pose { reach } else { 0.0 };
            head(9.5 + long, -23.0 + reach);
        }
        Pose::Sit => {
            // Its tail along the floor, its tip moving.
            if long > 0.0 {
                curve(&[(-6.0 - long, -3.0), (-15.0 - long, -1.5), (-19.0 - long, -7.0 + wag * 2.5)], 3.2, tail);
            } else if dragon {
                curve(&[(-8.0, -3.0), (-18.0, -1.5), (-21.0, -7.0 + wag * 2.5)], 5.0, tail);
                arrow(-21.0, -7.0 + wag * 2.5, -18.0, -1.5);
            } else if dog {
                curve(&[(-8.0, -3.0), (-16.0, -2.0), (-15.0, -8.0 + wag * 2.5)], 5.6, tail);
                painter.circle_filled(at(-15.0, -8.0 + wag * 2.5), 2.8, tip);
            } else {
                curve(&[(-7.0, -3.0), (-15.0, -2.0), (-15.0 + wag * 2.0, -12.0)], 4.6, tail);
                rings(&[(-11.0, -3.4), (-14.0 + wag, -6.7), (-15.0 + wag * 2.0, -12.0)]);
            }
            if long > 0.0 {
                // Its rump on the floor, far behind its front.
                sausage((-long, -6.5), -9.0, (long + 1.0, -14.0));
            } else {
                if dragon {
                    wing(-1.0, -18.0, 0.15, far);
                }
                oval(-3.5, -6.5, 8.0, 6.5, fur);
                oval(0.0, -13.0, 8.5, 9.5, fur);
                oval(3.0, -11.5, 4.5, 6.5, light);
            }
            if dragon {
                for y in [-15.0f32, -11.5, -8.0] {
                    painter.line_segment([at(1.0, y), at(5.0, y + 0.3)], Stroke::new(0.9, Color32::from_rgb(222, 190, 112)));
                }
                spike(-7.0, -18.0, -0.75, -0.66);
                spike(-8.6, -12.5, -1.0, -0.15);
                spike(-10.8, -6.5, -0.98, 0.2);
                wing(-2.0, -16.5, flap, skin);
            }
            folds(&[(-6.4, -7.0, 3.0), (-3.0, -11.5, 3.6)]);
            rosettes(&[(-7.6, -7.0, 2.2), (-3.4, -5.0, 2.0), (-4.8, -11.0, 2.1), (-2.2, -14.6, 1.8)]);
            spots(&[(-7.5, -6.5, 2.0), (-4.5, -11.5, 1.6), (-3.0, -4.5, 1.2)]);
            for x in [2.0 + long, 6.5 + long] {
                painter.line_segment([at(x, -10.0), at(x, -2.0)], Stroke::new(if dog || dragon { 5.4 } else { 4.8 }, limb));
                if breed == Breed::Bengal {
                    for y in [-7.6f32, -4.8] {
                        painter.line_segment([at(x - 2.2, y + 0.4), at(x + 1.6, y - 0.4)], Stroke::new(1.2, dark));
                    }
                }
                oval(x + 0.6, -1.5, 3.1, 2.1, paw);
            }
            oval(-0.5 - long, -1.6, 4.0, 2.0, paw);
            head(4.5 + long, -27.0);
        }
        Pose::Sleep => {
            if long > 0.0 {
                sausage((-5.0 - long, -6.0), -6.0, (4.0 + long, -6.5));
            } else {
                oval(0.0, -6.5, 13.5, 6.5, fur);
            }
            if dragon {
                // Its spikes, its wing folded over it.
                for (x, nx) in [(-7.0f32, -0.3f32), (-2.0, -0.1), (3.0, 0.1)] {
                    spike(x, -12.4, nx, -0.95);
                }
                wing(4.0, -9.5, 0.0, skin);
            }
            folds(&[(-8.0, -7.4, 2.8), (-3.4, -7.8, 3.4)]);
            rosettes(&[(-9.0, -6.2, 2.1), (-5.0, -9.6, 2.1), (-3.6, -5.2, 2.0), (-0.6, -9.4, 1.8)]);
            spots(&[(-8.0, -7.0, 2.0), (-3.5, -10.0, 1.6), (-3.5, -5.0, 1.3)]);
            if breed == Breed::Husky {
                oval(-2.0, -9.5, 8.0, 2.6, dark);
            } else if breed == Breed::Ginger {
                for x in [-6.0f32, -2.0] {
                    painter.line_segment([at(x, -12.0), at(x + 1.0, -8.5)], Stroke::new(1.6, dark));
                }
            }
            // Its tail around its front, its head on its paws; breathing slowly.
            if long > 0.0 {
                // Too far from its nose: just lying behind it.
                curve(&[(-10.0 - long, -4.0), (-16.0 - long, 0.0), (-21.0 - long, -2.0)], 3.2, tail);
            } else {
                curve(&[(-13.0, -4.0), (-3.0, 3.0), (10.0, -1.5)], if dog { 5.6 } else if dragon { 5.0 } else { 4.6 }, tail);
                rings(&[(-6.0, -0.8), (1.5, 0.0), (10.0, -1.5)]);
                if dragon {
                    arrow(11.0, -1.8, -3.0, 3.0);
                }
            }
            if dog && long == 0.0 {
                painter.circle_filled(at(10.0, -1.5), 2.8, tip);
            }
            oval(11.0 + long, -2.0, 4.5, 2.2, paw);
            let breathe = ((now as f32) * 1.6).sin() * 0.6;
            head(9.5 + long, -10.5 - breathe);
        }
    }
}

/// Debug builds, `MATHEO_GALLERY=1`: each puppy, and each kitten beside it, in each of their poses, and the parcel
/// shut and opening, below the antics.
pub(super) fn paint_pet_gallery(painter: &egui::Painter, area: Rect, now: f64) {
    let step = 90.0;
    let left = area.min.x + 90.0;
    let y = area.min.y + 130.0;
    painter.rect_filled(Rect::from_min_max(Pos2::new(left - step / 2.0, y - 80.0), Pos2::new(left + step * 10.5, y + 380.0)), 14.0, Color32::from_rgba_unmultiplied(30, 32, 40, 200));
    let poses = [(Pose::Walk(now as f32 * 8.0), false), (Pose::Sit, false), (Pose::Sit, true), (Pose::Sleep, false), (Pose::Jump, false)];
    for breed in Breed::ALL {
        // The puppies on the left; the kittens on the right, the dragon under them.
        let block = usize::from(breed.kind() != Kind::Dog);
        let row = Breed::ALL.iter().filter(|b| (b.kind() == Kind::Dog) == (breed.kind() == Kind::Dog)).position(|&b| b == breed).unwrap_or(0);
        for (k, (pose, glad)) in poses.into_iter().enumerate() {
            let foot = Pos2::new(left + step * (k + block * 5) as f32, y + row as f32 * 70.0);
            paint_pet(painter, breed, foot, if k % 2 == 0 { 1.0 } else { -1.0 }, pose, 0.0, glad, now);
        }
    }
    // On its back, in the middle of a somersault, on the prowl.
    for (k, breed) in [Breed::Ginger, Breed::SharPei, Breed::Dachshund].into_iter().enumerate() {
        let foot = |j: usize| Pos2::new(left + step * (5.2 + (k * 3 + j) as f32 * 0.6), y + 352.0);
        paint_pet_turned(painter, breed, foot(0), 1.0, Pose::Walk(now as f32 * 24.0), 0.0, true, now, std::f32::consts::PI);
        paint_pet_turned(painter, breed, foot(1), 1.0, Pose::Jump, 10.0, false, now, -std::f32::consts::FRAC_PI_2);
        paint_pet_turned(painter, breed, foot(2), 1.0, Pose::Walk(0.0), 0.0, false, now, 0.1);
    }
    let t = (now % 3.0) as f32;
    paint_gift(painter, Pos2::new(left + step * 10.0, y), t + 1.0, None);
    paint_gift(painter, Pos2::new(left + step * 10.0, y + 70.0), 0.0, Some(t * 0.7));
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use super::{Breed, Doing, Pet, Pos2, Rect, ground_of};
    use std::time::{Duration, Instant};

    /// Off from `at` to another screen: where it is once there.
    fn trekked(grounds: &[Rect], at: Pos2, to: Pos2) -> Pos2 {
        let mut pet = Pet::new(Breed::Husky, at, 1.0);
        pet.start(Doing::Trek(to), Duration::from_secs(600));
        for _ in 0..4000 {
            pet.step(0.05, &|p| super::matheo_floor(p, grounds, None), grounds, None, None);
            match &mut pet.doing {
                // The leap over at once (its time is the clock's).
                Doing::Leap { .. } => pet.until = pet.since + Duration::from_nanos(1),
                Doing::Trek(_) => pet.until = Instant::now() + Duration::from_secs(600),
                _ => break,
            }
            if matches!(pet.doing, Doing::Leap { .. }) {
                pet.since = Instant::now() - Duration::from_secs(1);
            }
        }
        pet.at
    }

    #[test]
    fn it_stops_beside_him_at_the_edge() {
        // Mathéo at the very right of the lower screen, the upper one wider: beside him is on no screen.
        let grounds = [Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1710.0, 1107.0)), Rect::from_min_max(Pos2::new(-121.0, -1080.0), Pos2::new(1799.0, 0.0))];
        let m = Pos2::new(1679.0, 1107.0);
        let start = Pos2::new(1500.0, 0.0);
        let at = trekked(&grounds, start, super::beside_him(m, &grounds));
        assert_eq!(ground_of(at - super::Vec2::new(0.0, 1.0), &grounds), Some(0), "{at:?}");
        // Even sent nowhere, it doesn't leap for ever.
        let mut pet = Pet::new(Breed::Dachshund, start, 1.0);
        pet.start(Doing::Trek(Pos2::new(1739.0, 1107.0)), Duration::from_secs(600));
        pet.step(0.05, &|p| super::matheo_floor(p, &grounds, None), &grounds, None, None);
        assert_eq!(pet.doing, Doing::Sit);
    }

    #[test]
    fn it_goes_mad_with_its_toy_then_naps() {
        use super::{Move, Vec2};
        let grounds = [Rect::from_min_max(Pos2::new(0.0, 37.0), Pos2::new(1700.0, 1100.0))];
        let floor = |p: Pos2| super::matheo_floor(p, &grounds, None);
        for breed in [Breed::Dalmatian, Breed::Dachshund, Breed::Siamese] {
            // In the middle, and at the very edge of the screen.
            for x in [800.0, 1660.0] {
                let mut pet = Pet::new(breed, Pos2::new(x, 1100.0), 1.0);
                let mut toy = super::Toy::new(Pos2::new(x + 5.0, 1100.0));
                pet.fetch();
                let (mut seen, mut played): (Vec<_>, f32) = (Vec::new(), 0.0);
                for _ in 0..1500 {
                    pet.step(0.02, &floor, &grounds, None, Some(&mut toy));
                    if !pet.holds() {
                        toy.step(0.02, pet.kind(), &floor);
                    }
                    match pet.doing {
                        Doing::Play => {
                            played += 0.02;
                            let what = std::mem::discriminant(&pet.act.0);
                            if !seen.contains(&what) {
                                seen.push(what);
                            }
                            assert!((0.0..=1700.0).contains(&pet.at.x) && (pet.at.y - 1100.0).abs() < 1.0);
                            if pet.holds() && pet.act.1 > 0.3 {
                                assert!((toy.at - pet.at).length() < 190.0, "{:?} {:?}", pet.act, toy.at - pet.at);
                            }
                        }
                        Doing::Sleep => break,
                        _ => {}
                    }
                }
                assert_eq!(pet.doing, Doing::Sleep, "{breed:?} {x}: worn out");
                assert!((played - 15.0).abs() < 0.5, "{played}");
                assert!(seen.contains(&std::mem::discriminant(&Move::Back)) && seen.len() >= 5, "{breed:?} {x}: {}", seen.len());
                assert!(toy.v != Vec2::ZERO || !toy.held());
            }
        }
    }

    #[test]
    fn a_leap_beside_a_burrow_above() {
        let mut pet = Pet::new(Breed::Ginger, Pos2::new(1700.0, 0.0), 1.0);
        pet.leap(Pos2::new(1840.0, -88.0), Pos2::new(2500.0, -88.0));
        assert!(matches!(pet.doing, Doing::Leap { burrow: false, .. }) && pet.sunk().is_none());
        pet.leap(Pos2::new(1700.0, 1107.0), Pos2::new(900.0, 1107.0));
        assert!(matches!(pet.doing, Doing::Leap { burrow: true, .. }) && pet.sunk().is_some());
        // Down out of sight where it goes from one screen to the other, on the floor at both ends, no jump.
        assert_eq!(super::burrow_at(0.5), super::DEEP);
        assert!(super::burrow_at(0.0).abs() < 0.1 && super::burrow_at(1.0).abs() < 0.1);
        assert!((0..200).all(|k| (super::burrow_at(k as f32 / 200.0) - super::burrow_at((k + 1) as f32 / 200.0)).abs() < 4.0));
    }

    #[test]
    fn the_puppy_brings_him_back() {
        let left = Rect::from_min_max(Pos2::new(0.0, 37.0), Pos2::new(1700.0, 1100.0));
        let right = Rect::from_min_max(Pos2::new(1700.0, 37.0), Pos2::new(3400.0, 1100.0));
        let grounds = [left, right];
        let floor = |p: Pos2| super::matheo_floor(p, &grounds, None);
        let home = Pos2::new(500.0, 1100.0);
        // Thrown to the right on its screen, then to the left; the puppy on the other screen.
        for (start, thrown) in [(300.0, 1400.0), (2600.0, 150.0)] {
            let mut pet = Pet::new(Breed::Husky, Pos2::new(start, 1100.0), 1.0);
            let mut m = Pos2::new(thrown, 1100.0);
            assert!(pet.rescue(home, m, &grounds));
            for _ in 0..20000 {
                pet.step(0.02, &floor, &grounds, Some(m), None);
                match pet.doing {
                    Doing::Leap { .. } => {
                        pet.since = Instant::now() - Duration::from_secs(1);
                        pet.until = pet.since + Duration::from_nanos(1);
                    }
                    // He tipped over at once (its time is the clock's).
                    Doing::Tow { .. } if pet.since.elapsed().as_secs_f32() < super::TOW_TIP => pet.since -= Duration::from_secs(1),
                    _ => {}
                }
                if let Some((x, _, _)) = pet.towing() {
                    m.x = x;
                }
                if pet.towed.is_some() {
                    break;
                }
            }
            assert_eq!(pet.towed, Some(true), "from {start}, thrown to {thrown}: he is at {m:?}");
            assert!((m.x - home.x).abs() < 1.0, "{m:?}");
        }
        // Thrown while it leaps to another screen: once landed, unless he's caught meanwhile.
        for caught in [false, true] {
            let mut pet = Pet::new(Breed::Husky, Pos2::new(1650.0, 1100.0), 1.0);
            pet.leap(Pos2::new(1750.0, 1100.0), Pos2::new(1900.0, 1100.0));
            assert!(pet.rescue(home, Pos2::new(1400.0, 1100.0), &grounds));
            assert!(matches!(pet.doing, Doing::Leap { .. }));
            if caught {
                pet.call_off();
            }
            pet.since = Instant::now() - Duration::from_secs(5);
            pet.until = pet.since + Duration::from_secs(1);
            pet.step(0.02, &floor, &grounds, Some(Pos2::new(1400.0, 1100.0)), None);
            assert_eq!(matches!(pet.doing, Doing::Rescue { .. }), !caught);
        }
        // Changed for the kitten on the way: it lets go.
        let mut pet = Pet::new(Breed::Husky, Pos2::new(300.0, 1100.0), 1.0);
        assert!(pet.rescue(home, Pos2::new(1400.0, 1100.0), &grounds));
        pet.turn(Breed::Ginger);
        assert!(pet.towed == Some(false) && pet.doing == Doing::Sit);
        // The kitten watches; thrown onto another screen, his place is there now.
        let mut kitten = Pet::new(Breed::Ginger, Pos2::new(300.0, 1100.0), 1.0);
        assert!(!kitten.rescue(home, Pos2::new(1400.0, 1100.0), &grounds));
        let mut puppy = Pet::new(Breed::Husky, Pos2::new(300.0, 1100.0), 1.0);
        assert!(!puppy.rescue(home, Pos2::new(2400.0, 1100.0), &grounds));
    }

    #[test]
    fn it_runs_after_its_toy() {
        let below = Rect::from_min_max(Pos2::new(0.0, 37.0), Pos2::new(1700.0, 1100.0));
        let above = Rect::from_min_max(Pos2::new(-100.0, -1080.0), Pos2::new(1800.0, 0.0));
        let grounds = [below, above];
        let floor = |p: Pos2| super::matheo_floor(p, &grounds, None);
        for breed in [Breed::Husky, Breed::Ginger] {
            // Thrown on its screen, then on the one above.
            for y in [1090.0, -10.0] {
                let mut pet = Pet::new(breed, Pos2::new(300.0, 1100.0), 1.0);
                let mut toy = super::Toy::new(Pos2::new(1200.0, y));
                pet.fetch();
                for _ in 0..3000 {
                    pet.step(0.02, &floor, &grounds, None, Some(&mut toy));
                    toy.step(0.02, pet.kind(), &floor);
                    if matches!(pet.doing, Doing::Leap { .. }) {
                        pet.since = Instant::now() - Duration::from_secs(1);
                        pet.until = pet.since + Duration::from_nanos(1);
                    }
                    if pet.doing == Doing::Play {
                        break;
                    }
                }
                assert_eq!(pet.doing, Doing::Play, "{breed:?} {y}");
                assert!((pet.at - toy.at).length() < 20.0, "{breed:?} {y}: {:?} {:?}", pet.at, toy.at);
                // Taken from it: it sits.
                toy.grab(toy.at);
                pet.step(0.02, &floor, &grounds, None, Some(&mut toy));
                assert_eq!(pet.doing, Doing::Sit);
            }
        }
    }

    #[test]
    fn it_leaps_to_the_other_screens() {
        // A laptop under three screens, as on a desk.
        let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(Pos2::new(x, y), super::Vec2::new(w, h));
        let grounds = [rect(0.0, 37.0, 1710.0, 1070.0), rect(-121.0, -1080.0, 1920.0, 1080.0), rect(1799.0, -1080.0, 1920.0, 1080.0), rect(-2041.0, -1168.0, 1920.0, 1080.0)];
        let on = |k: usize| Pos2::new(grounds[k].center().x, grounds[k].max.y);
        for (from, to) in [(0, 1), (1, 0), (0, 2), (2, 0), (0, 3), (3, 0), (1, 2), (3, 1)] {
            let end = trekked(&grounds, on(from), on(to));
            assert!((end - on(to)).length() < 8.0, "{from} to {to}: {end:?}");
        }
        // Always one leap away; alone, nowhere.
        let mut pet = Pet::new(Breed::Ginger, on(3), 1.0);
        for _ in 0..50 {
            let to = pet.elsewhere(&grounds).unwrap();
            assert!(matches!(ground_of(to, &grounds), Some(0 | 1)), "{to:?}");
        }
        pet.at = on(0);
        assert!(pet.elsewhere(&grounds[..1]).is_none());
    }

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
