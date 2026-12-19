// A clock that works both natively and in the browser (std::time::Instant panics on wasm32).
#[derive(Clone, Copy)]
pub struct Instant(f64);

impl Instant {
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
