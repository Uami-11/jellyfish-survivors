/// Threat budget gained per second.
pub fn spawn_rate(minutes: f64) -> f64 {
    spawn_rate_with_coefficients(minutes, 0.8, 0.7, 0.06)
}

pub fn spawn_rate_with_coefficients(minutes: f64, base: f64, linear: f64, quadratic: f64) -> f64 {
    let m = minutes.max(0.0);
    base + linear * m + quadratic * m * m
}

/// Minimum active enemy count used by the director's rubber-band floor.
pub fn min_enemies(minutes: f64) -> i32 {
    (3.0 + 2.0 * minutes.max(0.0)).min(40.0).floor() as i32
}

pub fn hp_mult(minutes: f64) -> f32 {
    let m = minutes.max(0.0);
    (1.0 + 0.12 * m + 0.01 * m * m) as f32
}

pub fn damage_mult(minutes: f64) -> f32 {
    (1.0 + 0.08 * minutes.max(0.0)) as f32
}

/// Honey needed to advance from `level` to the next level.
///
/// The first two thresholds are intentionally special-cased so ten honey
/// from the opening kill produces two level-ups with one honey remaining.
pub fn xp_cost(level: i32) -> i32 {
    let level = level.max(1);
    match level {
        1 => 3,
        2 => 6,
        3..=11 => 4 + 4 * (level - 1),
        _ => {
            let offset = (level - 11) as f64;
            (48.0 + 12.0 * offset + 0.4 * offset * offset).round() as i32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_rate_matches_checkpoints() {
        assert!((spawn_rate(0.0) - 0.8).abs() < f64::EPSILON);
        assert!((spawn_rate(1.0) - 1.56).abs() < 0.001);
        assert!((spawn_rate(5.0) - 5.8).abs() < 0.001);
        assert!((spawn_rate(11.0) - 15.76).abs() < 0.001);
    }

    #[test]
    fn scaling_curves_match_targets() {
        assert!((hp_mult(11.0) - 3.53).abs() < 0.001);
        assert!((hp_mult(20.0) - 7.4).abs() < 0.001);
        assert!((damage_mult(5.0) - 1.4).abs() < 0.001);
        assert_eq!(min_enemies(0.0), 3);
        assert_eq!(min_enemies(20.0), 40);
    }

    #[test]
    fn opening_xp_gives_two_levels() {
        assert_eq!(xp_cost(1), 3);
        assert_eq!(xp_cost(2), 6);
        assert_eq!(xp_cost(3), 12);
        assert_eq!(xp_cost(11), 44);
        assert_eq!(xp_cost(12), 60);
    }
}
