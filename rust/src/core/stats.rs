/// Multipliers applied on top of every weapon and run stat. Step 7 recomputes
/// these from meta upgrades and passives; until then everything stays neutral.
///
/// The architecture asks for the full set up front so nothing needs rewiring
/// later. `extra_count` is additive because volleys are whole shots.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub damage: f32,
    pub cooldown: f32,
    pub area: f32,
    pub speed: f32,
    pub extra_count: i32,
    pub magnet: f32,
    pub xp: f32,
    pub gold: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub revive: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            damage: 1.0,
            cooldown: 1.0,
            area: 1.0,
            speed: 1.0,
            extra_count: 0,
            magnet: 1.0,
            xp: 1.0,
            gold: 1.0,
            max_hp: 1.0,
            armor: 1.0,
            revive: 0.0,
        }
    }
}
