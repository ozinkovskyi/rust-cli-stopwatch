use std::time::Duration;

/// Format duration as HH:MM:SS.cc (centiseconds).
pub fn format_duration(d: Duration) -> String {
    let total_centis = d.as_millis() / 10;
    let centis = (total_centis % 100) as u8;
    let total_seconds = total_centis / 100;
    let seconds = (total_seconds % 60) as u8;
    let total_minutes = total_seconds / 60;
    let minutes = (total_minutes % 60) as u8;
    let hours = (total_minutes / 60) as u32;
    format!("{:02}:{:02}:{:02}.{:02}", hours, minutes, seconds, centis)
}

/// Format the difference between two lap times. Returns a string like " (delta +9.14)".
pub fn format_lap_delta(lap: Duration, prev: Duration) -> String {
    let diff = lap.saturating_sub(prev);
    let secs = diff.as_secs_f64();
    format!(" (delta +{:.2})", secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_zero() {
        assert_eq!(format_duration(Duration::ZERO), "00:00:00.00");
    }

    #[test]
    fn format_complex() {
        let d = Duration::from_millis(3_754_180); // 1h 02m 34s .18
        assert_eq!(format_duration(d), "01:02:34.18");
    }

    #[test]
    fn delta_basic() {
        let a = Duration::from_secs_f64(12.34);
        let b = Duration::from_secs_f64(3.20);
        assert_eq!(format_lap_delta(a, b), " (delta +9.14)");
    }
}
