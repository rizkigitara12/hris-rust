//! Aturan kehadiran: evaluasi lokasi absen dan perhitungan keterlambatan.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttendancePolicy {
    pub allow_office: bool,
    pub accuracy_max_m: i32,
}

impl Default for AttendancePolicy {
    fn default() -> Self {
        Self {
            allow_office: true,
            accuracy_max_m: 100,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClockDecision {
    Accepted { distance_m: f64 },
    Rejected { code: &'static str, message: String },
}

/// Jarak great-circle (meter) memakai formula haversine.
pub fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_M: f64 = 6_371_000.0;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * a.sqrt().asin()
}

pub fn evaluate_clock(
    policy: &AttendancePolicy,
    location: &Location,
    lat: f64,
    lon: f64,
    accuracy_m: f64,
) -> ClockDecision {
    if accuracy_m > policy.accuracy_max_m as f64 {
        return ClockDecision::Rejected {
            code: "LOW_ACCURACY",
            message: "Akurasi lokasi terlalu rendah, coba di area terbuka.".into(),
        };
    }
    let distance = haversine_m(lat, lon, location.latitude, location.longitude);
    if policy.allow_office && distance > location.radius_m as f64 {
        return ClockDecision::Rejected {
            code: "OUTSIDE_RADIUS",
            message: format!(
                "Anda berada {distance:.0} m dari kantor (maksimal {} m).",
                location.radius_m
            ),
        };
    }
    ClockDecision::Accepted {
        distance_m: distance,
    }
}

/// Menit keterlambatan berdasarkan jam shift `HH:MM` dan jam masuk `HH:MM`.
pub fn late_minutes(shift_start: &str, clock_in: &str) -> i64 {
    let parse = |value: &str| -> Option<i64> {
        let (h, m) = value.split_once(':')?;
        let h: i64 = h.parse().ok()?;
        let m: i64 = m.parse().ok()?;
        if !(0..24).contains(&h) || !(0..60).contains(&m) {
            return None;
        }
        Some(h * 60 + m)
    };
    match (parse(shift_start), parse(clock_in)) {
        (Some(start), Some(actual)) => (actual - start).max(0),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haversine_zero_for_same_point() {
        assert!(haversine_m(-6.2, 106.8, -6.2, 106.8) < 0.001);
    }

    #[test]
    fn office_radius_is_enforced() {
        let location = Location {
            latitude: -6.2088,
            longitude: 106.8456,
            radius_m: 100,
        };
        let policy = AttendancePolicy::default();
        // Titik yang sama.
        assert!(matches!(
            evaluate_clock(&policy, &location, -6.2088, 106.8456, 10.0),
            ClockDecision::Accepted { .. }
        ));
        // ~1.1 km ke utara.
        assert!(matches!(
            evaluate_clock(&policy, &location, -6.2188, 106.8456, 10.0),
            ClockDecision::Rejected {
                code: "OUTSIDE_RADIUS",
                ..
            }
        ));
    }

    #[test]
    fn low_accuracy_is_rejected_first() {
        let location = Location {
            latitude: -6.2,
            longitude: 106.8,
            radius_m: 100,
        };
        let policy = AttendancePolicy::default();
        assert!(matches!(
            evaluate_clock(&policy, &location, -6.2, 106.8, 500.0),
            ClockDecision::Rejected {
                code: "LOW_ACCURACY",
                ..
            }
        ));
    }

    #[test]
    fn lateness_only_counts_positive_delta() {
        assert_eq!(late_minutes("08:00", "08:17"), 17);
        assert_eq!(late_minutes("08:00", "07:55"), 0);
        assert_eq!(late_minutes("08:00", "rusak"), 0);
    }
}
