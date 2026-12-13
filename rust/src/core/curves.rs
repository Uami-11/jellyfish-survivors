pub fn spawn_rate(minutes: f64) -> f64 {
    spawn_rate_with_coefficients(minutes, 0.8, 0.7, 0.06)
}

pub fn spawn_rate_with_coefficients(minutes: f64, base: f64, linear: f64, quadratic: f64) -> f64 {
    let m = minutes.max(0.0);
    base + linear * m + quadratic * m * m
}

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

fn late_minutes(minutes: f64) -> f64 {
    (minutes - 5.0).max(0.0)
}

pub fn late_hp_mult(minutes: f64) -> f32 {
    (1.0 + late_minutes(minutes) * 0.05) as f32
}

pub fn speed_mult(minutes: f64) -> f32 {
    (1.0 + late_minutes(minutes) * 0.03).min(1.30) as f32
}

pub const HP_DOUBLE_TIME: f64 = 180.0;

pub const HP_MID_TIME: f64 = 480.0;

pub const HP_MID_MULTIPLIER: f32 = 1.5;

pub const ENDLESS_HP_INTERVAL: f64 = 300.0;

pub const ENDLESS_HP_MULTIPLIER: f32 = 1.5;

pub fn health_multiplier(elapsed: f64, endless_minutes: f64) -> f32 {
    let mut multiplier = 1.0;

    if elapsed >= HP_DOUBLE_TIME {
        multiplier *= 2.0;
    }
    if elapsed >= HP_MID_TIME {
        multiplier *= HP_MID_MULTIPLIER;
    }

    let stacks = (endless_minutes.max(0.0) * 60.0 / ENDLESS_HP_INTERVAL).floor() as i32;
    multiplier *= ENDLESS_HP_MULTIPLIER.powi(stacks);

    multiplier
}

pub const ENDLESS_GROWTH_PER_MINUTE: f64 = 1.5;

pub fn endless_multiplier(endless_minutes: f64) -> f32 {
    ENDLESS_GROWTH_PER_MINUTE.powf(endless_minutes.max(0.0)) as f32
}

const XP_EXPONENT: f64 = 2.4;

const XP_SCALE: f64 = 1.0;

const EARLY_XP_COSTS: [i32; 5] = [3, 5, 8, 12, 18];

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
        assert!((hp_mult(11.0) - 3.83).abs() < 0.001);
        assert!((hp_mult(20.0) - 8.15).abs() < 0.001);
        assert!((damage_mult(5.0) - 1.4).abs() < 0.001);
        assert_eq!(min_enemies(0.0), 3);
        assert_eq!(min_enemies(20.0), 40);
    }

    #[test]
    fn health_scaling_hits_milestones_and_endless() {
        assert!((health_multiplier(0.0, 0.0) - 1.0).abs() < f32::EPSILON);
        assert!((health_multiplier(179.9, 0.0) - 1.0).abs() < f32::EPSILON);
        assert!((health_multiplier(180.0, 0.0) - 2.0).abs() < f32::EPSILON);
        assert!((health_multiplier(479.9, 0.0) - 2.0).abs() < f32::EPSILON);
        assert!((health_multiplier(480.0, 0.0) - 3.0).abs() < f32::EPSILON);
        assert!((health_multiplier(600.0, 0.0) - 3.0).abs() < f32::EPSILON);
        assert!((health_multiplier(600.0, 4.99) - 3.0).abs() < 0.001);
        assert!((health_multiplier(600.0, 5.0) - 4.5).abs() < 0.001);
        assert!((health_multiplier(600.0, 10.0) - 6.75).abs() < 0.001);
        assert!((health_multiplier(-30.0, -5.0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn endless_multiplier_compounds_per_minute() {
        assert!((endless_multiplier(0.0) - 1.0).abs() < 0.001);
        assert!((endless_multiplier(1.0) - 1.5).abs() < 0.001);
        assert!((endless_multiplier(2.0) - 2.25).abs() < 0.001);
        assert!((endless_multiplier(5.0) - 7.59375).abs() < 0.001);
        assert!((endless_multiplier(-3.0) - 1.0).abs() < f32::EPSILON);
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
