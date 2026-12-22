// A clock that works both natively and in the browser (std::time::Instant panics on wasm32).
#[derive(Clone, Copy)]
pub struct Instant(f64);

/// Whether the simulation times its own parts (a soak run with ISLA_PROF set). Reading the clock several
/// times for every animal every step costs a few percent, more in the browser.
pub static TIMING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Instant {
    /// The time now when TIMING is on, else a fixed moment.
    pub fn lap() -> Instant {
        if TIMING.load(std::sync::atomic::Ordering::Relaxed) { Instant::now() } else { Instant(0.0) }
    }
    pub fn now() -> Instant {
        Instant(macroquad::miniquad::date::now())
    }
    pub fn elapsed(&self) -> std::time::Duration {
        std::time::Duration::from_secs_f64((macroquad::miniquad::date::now() - self.0).max(0.0))
    }
}

impl std::ops::Sub for Instant {
    type Output = std::time::Duration;
    fn sub(self, earlier: Instant) -> std::time::Duration {
        std::time::Duration::from_secs_f64((self.0 - earlier.0).max(0.0))
    }
}
