use std::time::Duration;

const BATCH: usize = 60;

/// Prints how long screen changes took to be drawn, once every 60 frames.
#[derive(Default)]
pub struct Latency(Vec<Duration>);

impl Latency {
    pub fn add(&mut self, age: Duration) {
        self.0.push(age);
        if self.0.len() < BATCH {
            return;
        }
        self.0.sort();
        let at = |share: f64| self.0[(share * (BATCH - 1) as f64) as usize].as_secs_f64() * 1000.;
        println!(
            "screen change to draw, last {BATCH} frames: median {:.1} ms, p95 {:.1} ms, max {:.1} ms",
            at(0.51),
            at(0.97),
            at(1.)
        );
        self.0.clear();
    }
}
