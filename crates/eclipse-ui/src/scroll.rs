//! One-dimensional scrolling with fling and snapping: the panorama's horizontal motion and a list's vertical one.
//! Positions are in 1/256 pixel (like `metallium_input::Fx`), time in milliseconds.

/// Friction: the share of the velocity kept each 16 ms step, out of 256.
const KEEP: i64 = 232;
const STEP_MS: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scroller {
    /// Offset of the content's left (or top) edge relative to the view, 1/256 px. 0 = at the start; content moves in the negative direction.
    pub pos: i32,
    /// Velocity, 1/256 px per second.
    vel: i64,
    last: u32,
    dragging: bool,
    /// Lowest offset (content length - view length, negated), 0 or less.
    min: i32,
    /// Where it should come to rest: a multiple of `snap` (1/256 px), or any place if 0.
    snap: i32,
    /// Where it comes to rest, chosen when the finger lifts.
    rest: i32,
}

impl Scroller {
    pub fn new(content: i32, view: i32, snap: i32) -> Scroller {
        Scroller { pos: 0, vel: 0, last: 0, dragging: false, min: -((content - view).max(0)) * 256, snap: snap * 256, rest: 0 }
    }
    pub fn set_content(&mut self, content: i32, view: i32) {
        self.min = -((content - view).max(0)) * 256;
        self.pos = self.pos.clamp(self.min, 0);
    }
    pub fn pixel(&self) -> i32 {
        (self.pos + 128) >> 8
    }
    pub fn moving(&self) -> bool {
        self.dragging || self.vel != 0
    }
    /// A finger is down and moved by `d` (1/256 px). Past either end the content follows at half rate (a rubber band).
    pub fn drag(&mut self, d: i32, now: u32) {
        self.dragging = true;
        self.vel = 0;
        self.last = now;
        let over = self.pos > 0 || self.pos < self.min;
        self.pos += if over { d / 2 } else { d };
    }
    /// The finger lifted at `v` (1/256 px per second... in logical px per second, as the recogniser reports it).
    pub fn release(&mut self, v: i32, now: u32) {
        self.dragging = false;
        self.vel = v as i64 * 256;
        self.last = now;
        self.rest = self.target();
    }
    /// Advance to `now`. Returns true while anything moves.
    pub fn tick(&mut self, now: u32) -> bool {
        if self.dragging {
            return true;
        }
        let mut steps = now.saturating_sub(self.last) / STEP_MS;
        self.last += steps * STEP_MS;
        let shown = self.pixel();
        while steps > 0 {
            steps -= 1;
            self.pos = self.pos.saturating_add((self.vel * STEP_MS as i64 / 1000) as i32);
            self.vel = self.vel * KEEP / 256;
            // the pull back from beyond an end, and the pull to the nearest snap point once slow
            let target = self.rest_now();
            if self.pos > 0 || self.pos < self.min || (self.vel.abs() < 400 * 256 && self.snap != 0) {
                let gap = (target - self.pos) as i64;
                self.vel = self.vel * 3 / 4;
                self.pos += (gap / 4) as i32;
                if gap.abs() < 256 && self.vel.abs() < 40 * 256 {
                    self.pos = target;
                    self.vel = 0;
                }
            } else if self.vel.abs() < 20 * 256 && self.snap == 0 {
                self.vel = 0;
            }
        }
        // (the call that brings it to rest moves it too: that last position must be drawn, so it still counts as moving)
        self.vel != 0 || self.pos != self.rest_now() || self.pixel() != shown
    }
    /// It is at the far end (the end of the content).
    pub fn at_end(&self) -> bool {
        self.pos <= self.min
    }
    /// Jump to the far end without any motion.
    pub fn to_end(&mut self) {
        self.pos = self.min;
        self.vel = 0;
    }
    /// Jump by `px` (positive: towards the start), staying inside the content.
    pub fn jump(&mut self, px: i32) {
        self.pos = (self.pos + px * 256).clamp(self.min, 0);
        self.vel = 0;
    }
    /// Where it is heading: the chosen snap point, or the nearest legal place.
    fn rest_now(&self) -> i32 {
        if self.snap == 0 { self.pos.clamp(self.min, 0) } else { self.rest }
    }
    fn target(&self) -> i32 {
        let p = self.pos.clamp(self.min, 0);
        if self.snap == 0 {
            return p;
        }
        // the nearest multiple of `snap` in the direction the content is going
        let ahead = p + (self.vel / 2) as i32;
        let n = (ahead + self.snap / 2).div_euclid(self.snap);
        (n * self.snap).clamp(self.min, 0)
    }
}

/// A vertical scroll view that follows the end of its content, like a terminal: new lines keep the newest in view until the user scrolls back, and reaching the end again
/// makes it follow once more.
#[derive(Clone, Copy, Debug)]
pub struct Tail {
    pub scroll: Scroller,
    follow: bool,
}

impl Tail {
    pub fn new() -> Tail {
        Tail { scroll: Scroller::new(0, 0, 0), follow: true }
    }

    /// The content is `content` pixels tall in a view `view` pixels tall (either changed).
    pub fn resize(&mut self, content: i32, view: i32) {
        self.scroll.set_content(content, view);
        if self.follow {
            self.scroll.to_end();
        }
    }

    pub fn following(&self) -> bool {
        self.follow
    }

    /// A finger moved by `dy` pixels (positive: down, which shows earlier content).
    pub fn drag(&mut self, dy: i32, now: u32) {
        self.scroll.drag(dy * 256, now);
        self.follow = false;
    }

    /// The finger lifted at `v` pixels per second.
    pub fn release(&mut self, v: i32, now: u32) {
        self.scroll.release(v, now);
    }

    /// A wheel click or a page key: jump `px` pixels (positive: towards earlier content).
    pub fn jump(&mut self, px: i32) {
        self.scroll.jump(px);
        self.follow = self.scroll.at_end();
    }

    /// Show the end again (the user typed).
    pub fn to_end(&mut self) {
        self.scroll.to_end();
        self.follow = true;
    }

    /// Advance the fling. Returns true while anything moves.
    pub fn tick(&mut self, now: u32) -> bool {
        let moving = self.scroll.tick(now);
        if !self.scroll.moving() && self.scroll.at_end() {
            self.follow = true;
        }
        moving
    }

    /// How far the content is shifted up (0 or negative), in pixels.
    pub fn offset(&self) -> i32 {
        self.scroll.pixel()
    }
}

impl Default for Tail {
    fn default() -> Tail {
        Tail::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: &mut Scroller, mut t: u32) -> u32 {
        for _ in 0..600 {
            t += 16;
            if !s.tick(t) {
                break;
            }
        }
        t
    }
    #[test]
    fn fling_slows_and_stops_inside_the_content() {
        let mut s = Scroller::new(3000, 1000, 0);
        s.drag(-300 * 256, 0);
        s.release(-1500, 10);
        run(&mut s, 10);
        assert!(!s.moving());
        assert!(s.pixel() < -300 && s.pixel() >= -2000);
    }
    #[test]
    fn it_never_rests_past_an_end() {
        let mut s = Scroller::new(1500, 1000, 0);
        s.drag(-100 * 256, 0);
        s.release(-6000, 10);
        run(&mut s, 10);
        assert_eq!(s.pixel(), -500);
        s.drag(200 * 256, 2000);
        s.release(3000, 2010);
        run(&mut s, 2010);
        assert_eq!(s.pixel(), 0);
    }
    #[test]
    fn it_snaps_to_pages() {
        let mut s = Scroller::new(3000, 1000, 1000);
        s.drag(-420 * 256, 0); // past a third of a page: the next page
        s.release(-300, 10);
        run(&mut s, 10);
        assert_eq!(s.pixel(), -1000);
        s.drag(-100 * 256, 5000); // a short drag comes back
        s.release(0, 5010);
        run(&mut s, 5010);
        assert_eq!(s.pixel(), -1000);
    }

    #[test]
    fn a_tail_follows_new_content_until_the_user_scrolls_back() {
        let mut t = Tail::new();
        t.resize(2000, 1000);
        assert_eq!(t.offset(), -1000, "starts at the end");
        t.resize(2200, 1000);
        assert_eq!(t.offset(), -1200, "new lines keep the newest in view");
        t.drag(300, 0);
        t.release(0, 10);
        let before = t.offset();
        assert!(!t.following());
        t.resize(2400, 1000);
        assert_eq!(t.offset(), before, "scrolled back: the view stays where it is");
    }

    #[test]
    fn a_tail_follows_again_once_it_reaches_the_end() {
        let mut t = Tail::new();
        t.resize(3000, 1000);
        t.jump(500);
        assert!(!t.following());
        t.jump(-500);
        assert!(t.following(), "back at the end");
        t.drag(200, 0);
        t.release(-4000, 10); // flung down to the end
        let mut now = 10;
        for _ in 0..600 {
            now += 16;
            if !t.tick(now) {
                break;
            }
        }
        assert!(t.following());
        assert_eq!(t.offset(), -2000);
    }

    #[test]
    fn a_tail_with_less_content_than_the_view_stays_at_the_top() {
        let mut t = Tail::new();
        t.resize(300, 1000);
        assert_eq!(t.offset(), 0);
        t.jump(-50);
        assert_eq!(t.offset(), 0);
    }

    #[test]
    fn typing_brings_back_the_end() {
        let mut t = Tail::new();
        t.resize(3000, 1000);
        t.jump(800);
        t.to_end();
        assert_eq!((t.offset(), t.following()), (-2000, true));
    }
    /// Whatever a tick changes on screen, it says so: a caller that draws only when `tick` returns true must never be left showing an older position.
    #[test]
    fn a_tick_that_moves_the_content_says_so_even_the_last_one() {
        for (v, snap) in [(900, 0), (-1500, 0), (300, 100), (-250, 100), (40, 64), (2500, 0)] {
            let mut s = Scroller::new(4000, 600, snap);
            s.drag(-30 * 256, 0);
            s.release(v, 10);
            let (mut t, mut drawn) = (10u32, s.pixel());
            for _ in 0..800 {
                t += 16;
                let moving = s.tick(t);
                if moving {
                    drawn = s.pixel();
                } else {
                    assert_eq!(drawn, s.pixel(), "v {v} snap {snap}: the position changed in a tick that said nothing moved");
                    break;
                }
            }
        }
    }
}
