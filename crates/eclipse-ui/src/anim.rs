//! Easing and tweens in fixed point: progress is 0..=1024.
pub const ONE: i32 = 1024;

/// Cubic ease-out: fast start, gentle stop (the Metro "decelerate").
pub fn ease_out(t: i32) -> i32 {
    let u = ONE - t.clamp(0, ONE);
    ONE - (u * u / ONE) * u / ONE
}

/// Cubic ease-in-out.
pub fn ease_in_out(t: i32) -> i32 {
    let t = t.clamp(0, ONE);
    if t < ONE / 2 {
        4 * t * t / ONE * t / ONE
    } else {
        let u = ONE - t;
        ONE - 4 * u * u / ONE * u / ONE
    }
}

/// A value moving from `from` to `to` over `ms` milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tween {
    pub from: i32,
    pub to: i32,
    start: u32,
    ms: u32,
}

impl Tween {
    pub fn new(from: i32, to: i32, now: u32, ms: u32) -> Tween {
        Tween { from, to, start: now, ms: ms.max(1) }
    }
    pub fn at(&self, now: u32) -> i32 {
        let t = (now.saturating_sub(self.start).min(self.ms) as i64 * ONE as i64 / self.ms as i64) as i32;
        self.from + ((self.to - self.from) as i64 * ease_out(t) as i64 / ONE as i64) as i32
    }
    pub fn done(&self, now: u32) -> bool {
        now.saturating_sub(self.start) >= self.ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn easing_endpoints_and_monotonic() {
        for f in [ease_out, ease_in_out] {
            assert_eq!(f(0), 0);
            assert_eq!(f(ONE), ONE);
            let mut last = 0;
            for t in 0..=ONE {
                let v = f(t);
                assert!(v >= last);
                last = v;
            }
        }
    }
    #[test]
    fn tween_runs_to_its_target() {
        let t = Tween::new(100, -300, 1000, 200);
        assert_eq!(t.at(1000), 100);
        assert_eq!(t.at(1200), -300);
        assert_eq!(t.at(5000), -300);
        assert!(!t.done(1100) && t.done(1200));
        assert!(t.at(1100) < -100); // ease-out: more than halfway at half time
    }
}
