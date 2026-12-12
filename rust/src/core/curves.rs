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
    (1.0 + 0.12 * m + 0.01 * m * m + late_minutes(m) * 0.05) as f32
}

pub fn damage_mult(minutes: f64) -> f32 {
    let m = minutes.max(0.0);
    (1.0 + 0.08 * m + late_minutes(m) * 0.03) as f32
}

/// Additional scaling starts after five minutes.
fn late_minutes(minutes: f64) -> f64 {
    (minutes - 5.0).max(0.0)
}

pub fn late_hp_mult(minutes: f64) -> f32 {
    (1.0 + late_minutes(minutes) * 0.05) as f32
}

pub fn speed_mult(minutes: f64) -> f32 {
    (1.0 + late_minutes(minutes) * 0.03).min(1.30) as f32
}

/// Exponent for the late-game XP curve. Raise in steps of `0.1` if level-ups
/// still arrive too often.
const XP_EXPONENT: f64 = 2.4;

/// Global multiplier on every threshold, for one-line tuning.
const XP_SCALE: f64 = 1.0;

/// Costs for levels 1 to 5. These five level-ups introduce the five
/// non-starter weapons, so they stay deliberately cheap.
const EARLY_XP_COSTS: [i32; 5] = [3, 5, 8, 12, 18];

/// Honey needed to advance from `level` to the next level.
///
/// The opening kill drops ten honey, which still produces two level-ups.
/// From level 6 the curve switches to `18 * (level / 5) ^ 2.4`, so level-ups
/// keep slowing down instead of arriving constantly.
pub fn xp_cost(level: i32) -> i32 {
    let level = level.max(1);

    let base = if level <= EARLY_XP_COSTS.len() as i32 {
        EARLY_XP_COSTS[(level - 1) as usize] as f64
    } else {
        18.0 * (level as f64 / 5.0).powf(XP_EXPONENT)
    };

    (base * XP_SCALE).round() as i32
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
        assert_eq!(xp_cost(2), 5);
        assert_eq!(xp_cost(3), 8);
        assert_eq!(xp_cost(4), 12);
        assert_eq!(xp_cost(5), 18);
    }

    #[test]
    fn late_xp_curve_slows_down() {
        assert_eq!(xp_cost(6), 28);
        assert_eq!(xp_cost(10), 95);
        assert_eq!(xp_cost(20), 501);
        assert!(xp_cost(30) > xp_cost(20));
        assert!(xp_cost(40) > xp_cost(30));
        assert!(xp_cost(40) > 2_000);
    }
}
