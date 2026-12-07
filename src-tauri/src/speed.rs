//! Rolling transfer rate shared by FFmpeg and yt-dlp progress counters.
use std::collections::VecDeque;

pub struct SpeedMeter {
    samples: VecDeque<(f64, u64)>,
}
impl Default for SpeedMeter {
    fn default() -> Self {
        Self {
            samples: VecDeque::from([(0.0, 0)]),
        }
    }
}
impl SpeedMeter {
    pub fn observe(&mut self, now: f64, bytes: u64, window: f64) -> Option<f64> {
        let window = if window.is_finite() && (0.5..=30.0).contains(&window) {
            window
        } else {
            3.0
        };
        let &(last_time, last_bytes) = self.samples.back()?;
        if !now.is_finite() || now <= last_time {
            return None;
        }
        // yt-dlp starts a new counter for each stream. Never mix video and audio rates.
        if bytes < last_bytes {
            self.samples.clear();
            self.samples.push_back((now, bytes));
            return None;
        }
        self.samples.push_back((now, bytes));
        let cutoff = (now - window).max(0.0);
        while self.samples.len() > 1 && self.samples[1].0 <= cutoff {
            self.samples.pop_front();
        }
        let &(mut start, baseline) = self.samples.front()?;
        let mut start_bytes = baseline as f64;
        // Interpolate the boundary so irregular progress updates still use the chosen window.
        if start < cutoff && self.samples.len() > 1 {
            let (next_time, next_bytes) = self.samples[1];
            start_bytes += (next_bytes - baseline) as f64 * (cutoff - start) / (next_time - start);
            start = cutoff;
        }
        let elapsed = now - start;
        (elapsed > 0.0).then(|| (bytes as f64 - start_bytes).max(0.0) / elapsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_second_window_smooths_a_burst_and_then_expires_it() {
        let mut rate = SpeedMeter::default();
        rate.observe(1.0, 1000, 3.0);
        rate.observe(2.0, 2000, 3.0);
        assert_eq!(rate.observe(3.0, 8000, 3.0), Some(8000.0 / 3.0));
        assert_eq!(rate.observe(4.0, 8000, 3.0), Some(7000.0 / 3.0));
        assert_eq!(rate.observe(6.0, 8000, 3.0), Some(0.0));
    }
    #[test]
    fn window_changes_and_irregular_updates_use_the_selected_interval() {
        let mut rate = SpeedMeter::default();
        rate.observe(1.0, 1000, 3.0);
        rate.observe(2.0, 3000, 3.0);
        assert_eq!(rate.observe(3.0, 7000, 1.0), Some(4000.0));
        assert_eq!(rate.observe(3.5, 9000, 0.5), Some(4000.0));
    }
    #[test]
    fn a_new_stream_resets_the_counter_without_a_spike() {
        let mut rate = SpeedMeter::default();
        rate.observe(1.0, 10000, 3.0);
        assert_eq!(rate.observe(2.0, 500, 3.0), None);
        assert_eq!(rate.observe(3.0, 1500, 3.0), Some(1000.0));
    }
}
