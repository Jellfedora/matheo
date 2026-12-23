//! The pet's toy: a bone for the puppy, a ball of yarn for the kitten. Taken and thrown with the mouse,
//! it flies, bounces, rolls on; the pet runs after it, and plays with it by itself now and then (see
//! `pet.rs`). His menu puts it away.

use super::*;
use crate::settings::Pet as Kind;

const GRAVITY: f32 = 1900.0;
/// Thrown that fast at most (points a second).
const FASTEST: f32 = 2400.0;

#[derive(Clone)]
pub(super) struct Toy {
    /// Its bottom's middle (screen points).
    pub(super) at: Pos2,
    pub(super) v: Vec2,
    /// How far it turned (radians).
    pub(super) spin: f32,
    floored: bool,
    /// Held: from the pointer to it; where it was lately, to throw it.
    held: Option<Vec2>,
    track: std::collections::VecDeque<(f64, Pos2)>,
}

impl Toy {
    /// Dropped at `at`, from a little above.
    pub(super) fn new(at: Pos2) -> Self {
        Self { at: at - Vec2::new(0.0, 30.0), v: Vec2::ZERO, spin: 0.0, floored: false, held: None, track: Default::default() }
    }

    /// Where a click takes it (screen points).
    pub(super) fn rect(&self) -> Rect {
        Rect::from_center_size(self.at - Vec2::new(0.0, 8.0), Vec2::new(32.0, 26.0))
    }

    pub(super) fn held(&self) -> bool {
        self.held.is_some()
    }

    /// Lying still (or nearly) on the floor: to be caught.
    pub(super) fn calm(&self) -> bool {
        self.floored && self.held.is_none() && self.v.length() < 90.0
    }

    /// Flying or rolling: drawn again at once.
    pub(super) fn moving(&self) -> bool {
        self.held.is_none() && (!self.floored || self.v != Vec2::ZERO)
    }

    pub(super) fn grab(&mut self, pointer: Pos2) {
        self.held = Some(self.at - pointer);
        self.v = Vec2::ZERO;
        self.track.clear();
    }

    /// Following the pointer, at `now` (seconds).
    pub(super) fn drag(&mut self, pointer: Pos2, now: f64) {
        let Some(off) = self.held else { return };
        self.at = pointer + off;
        self.floored = false;
        self.track.push_back((now, self.at));
        while self.track.len() > 8 || self.track.front().is_some_and(|(t, _)| now - t > 0.12) {
            self.track.pop_front();
        }
    }

    /// Let go: thrown as fast as it was going; just clicked, a little hop.
    pub(super) fn release(&mut self) {
        self.held = None;
        self.floored = false;
        self.v = match (self.track.front(), self.track.back()) {
            (Some(&(t0, p0)), Some(&(t1, p1))) if p0.distance(p1) > 2.0 && t1 > t0 => ((p1 - p0) / (t1 - t0).max(0.016) as f32).clamp(Vec2::splat(-FASTEST), Vec2::splat(FASTEST)),
            _ => Vec2::new(0.0, -260.0),
        };
        self.track.clear();
    }

    /// Batted, or let go by the pet.
    pub(super) fn hit(&mut self, v: Vec2) {
        self.v = v;
        self.floored = false;
    }

    /// A step `dt` seconds on: falling to the `floor` (as `matheo_floor` gives it), bouncing on it and
    /// on the screens' sides, rolling to a stop.
    pub(super) fn step(&mut self, dt: f32, kind: Kind, floor: &dyn Fn(Pos2) -> (f32, f32)) {
        if self.held.is_some() {
            return;
        }
        // The yarn bounces and rolls far; the bone, not much; the coin rolls on its edge, ringing.
        let (bounce, drag, turn) = match kind {
            Kind::Dog => (0.36, 3.6, 0.045),
            Kind::Cat => (0.58, 1.1, 1.0 / 8.5),
            Kind::Dragon => (0.42, 1.8, 1.0 / 6.5),
        };
        // The floor under where it was: a fast fall doesn't go through to the screen below.
        let from = self.at.y - 1.0;
        if !self.floored {
            self.v.y += GRAVITY * dt;
            self.at.y += self.v.y * dt;
        }
        let x = self.at.x + self.v.x * dt;
        let (stand, ground) = floor(Pos2::new(x, from.min(self.at.y - 1.0)));
        self.at.x = stand;
        if (stand - x).abs() > 0.5 {
            self.v.x *= -0.55;
        }
        self.spin += self.v.x * turn * dt;
        if self.at.y >= ground || self.floored {
            // Rolling off a step (the Dock): it falls.
            if self.floored && ground > self.at.y + 1.0 {
                self.floored = false;
                return;
            }
            self.at.y = ground;
            if self.v.y > 130.0 {
                self.v.y *= -bounce;
                self.v.x *= 0.85;
            } else {
                self.v.y = 0.0;
                self.floored = true;
            }
            self.v.x *= (-drag * dt).exp();
            if self.floored && self.v.x.abs() < 9.0 {
                self.v.x = 0.0;
            }
            if self.floored && kind == Kind::Dog {
                // Lying flat.
                let flat = (self.spin / std::f32::consts::PI).round() * std::f32::consts::PI;
                self.spin += (flat - self.spin) * (1.0 - (-12.0 * dt).exp());
            }
        }
    }

    /// The toy of a pet of `kind`, drawn from `origin` (its window's top left on the screens).
    pub(super) fn paint(&self, painter: &egui::Painter, origin: Vec2, kind: Kind) {
        let c = Color32::from_rgb;
        let foot = self.at - origin;
        if self.floored {
            painter.add(egui::Shape::ellipse_filled(foot, Vec2::new(10.0, 2.2), Color32::from_black_alpha(50)));
        }
        let (sin, cos) = self.spin.sin_cos();
        match kind {
            Kind::Dragon => {
                let (gold, rim, shine) = (c(246, 196, 58), c(196, 138, 30), c(255, 236, 150));
                if self.floored && self.v.x == 0.0 {
                    // Fallen flat.
                    let mid = foot - Vec2::new(0.0, 2.0);
                    painter.add(egui::Shape::ellipse_filled(mid + Vec2::new(0.0, 1.0), Vec2::new(7.6, 2.8), rim));
                    painter.add(egui::Shape::ellipse_filled(mid, Vec2::new(7.2, 2.5), gold));
                    painter.add(egui::Shape::ellipse_stroke(mid, Vec2::new(4.8, 1.6), Stroke::new(0.9, rim)));
                } else {
                    // On its edge, rolling: its face, a star struck on it turning.
                    let r = 7.0;
                    let mid = foot - Vec2::new(0.0, r);
                    painter.circle(mid, r, gold, Stroke::new(1.3, rim));
                    painter.circle_stroke(mid, r * 0.68, Stroke::new(0.9, rim));
                    let star: Vec<Pos2> = (0..10).map(|k| mid + Vec2::angled(self.spin + k as f32 * std::f32::consts::TAU / 10.0) * if k % 2 == 0 { 3.4 } else { 1.5 }).collect();
                    painter.add(egui::Shape::closed_line(star, Stroke::new(0.9, rim)));
                    painter.circle_filled(mid + Vec2::new(-2.6, -3.0), 1.3, shine);
                }
            }
            Kind::Dog => {
                let mid = foot - Vec2::new(0.0, 5.0);
                let p = |x: f32, y: f32| mid + Vec2::new(x * cos - y * sin, x * sin + y * cos);
                // Its edge first, then its ivory.
                for (grow, color) in [(1.1, c(176, 150, 112)), (0.0, c(250, 240, 216))] {
                    painter.line_segment([p(-7.0, 0.0), p(7.0, 0.0)], Stroke::new(4.6 + 2.0 * grow, color));
                    for (x, y) in [(-8.0, -2.4), (-8.0, 2.4), (8.0, -2.4), (8.0, 2.4)] {
                        painter.circle_filled(p(x, y), 3.0 + grow, color);
                    }
                }
            }
            Kind::Cat => {
                let r = 8.5;
                let mid = foot - Vec2::new(0.0, r);
                let p = |x: f32, y: f32| mid + Vec2::new(x * cos - y * sin, x * sin + y * cos);
                let (wool, dark, light) = (c(226, 84, 122), c(176, 52, 92), c(248, 146, 172));
                // Its end of yarn trailing on the floor.
                if self.floored {
                    let tail: Vec<Pos2> = (0..=12).map(|k| k as f32 / 12.0).map(|f| foot + Vec2::new(-4.0 - 17.0 * f, -1.2 - (f * 9.0).sin() * 1.6 * f)).collect();
                    painter.add(egui::Shape::line(tail, Stroke::new(1.5, wool)));
                }
                painter.circle(mid, r, wool, Stroke::new(1.2, dark));
                // Its strands, one way then the other.
                for (k, color) in [(-1.0f32, dark), (0.0, light), (1.0, dark)] {
                    let one: Vec<Pos2> = (0..=8).map(|j| j as f32 / 4.0 - 1.0).map(|f| p(f * 6.6, k * 3.4 - (1.0 - f * f) * 2.4)).collect();
                    painter.add(egui::Shape::line(one, Stroke::new(1.1, color)));
                }
                for (k, color) in [(-0.6f32, light), (0.6, dark)] {
                    let other: Vec<Pos2> = (0..=8).map(|j| j as f32 / 4.0 - 1.0).map(|f| p(k * 4.6 + (1.0 - f * f) * 2.2, f * 6.4)).collect();
                    painter.add(egui::Shape::line(other, Stroke::new(1.0, color)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Pos2, Rect, Toy, Vec2, matheo_floor};

    #[test]
    fn thrown_it_lands_and_stops_on_its_screen() {
        let below = Rect::from_min_max(Pos2::new(0.0, 37.0), Pos2::new(1700.0, 1100.0));
        let above = Rect::from_min_max(Pos2::new(-100.0, -1080.0), Pos2::new(1800.0, 0.0));
        let grounds = [below, above];
        for kind in [Kind::Dog, Kind::Cat, Kind::Dragon] {
            for (from, v, to) in [((800.0, 1000.0), (900.0, -700.0), 1100.0), ((1600.0, 1000.0), (2400.0, 0.0), 1100.0), ((800.0, -500.0), (-600.0, 2400.0), 0.0), ((800.0, 900.0), (100.0, -2400.0), 0.0)] {
                let mut toy = Toy::new(Pos2::new(from.0, from.1));
                toy.hit(Vec2::new(v.0, v.1));
                for _ in 0..1200 {
                    toy.step(1.0 / 60.0, kind, &|p| matheo_floor(p, &grounds, None));
                }
                assert!(toy.calm() && !toy.moving(), "{kind:?} {from:?} {v:?}: still {:?}", toy.v);
                assert_eq!(toy.at.y, to, "{kind:?} {from:?} {v:?}");
                assert!((0.0..1800.0).contains(&toy.at.x) || to == 0.0);
            }
        }
    }

    #[test]
    fn thrown_as_fast_as_the_pointer() {
        let mut toy = Toy::new(Pos2::new(100.0, 100.0));
        toy.grab(toy.at);
        for k in 0..6 {
            toy.drag(Pos2::new(100.0 + 10.0 * k as f32, 70.0), k as f64 / 60.0);
        }
        toy.release();
        assert!((toy.v.x - 600.0).abs() < 5.0 && toy.v.y == 0.0, "{:?}", toy.v);
        // Only clicked: a hop.
        toy.grab(toy.at);
        toy.release();
        assert!(toy.v.y < 0.0 && toy.v.x == 0.0);
    }
}
