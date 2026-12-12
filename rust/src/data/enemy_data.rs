use godot::classes::{Resource, Texture2D};
use godot::prelude::*;

/// Behavior archetypes. Step 2 only needs the basic walker; later steps add
/// variants here and every `match` over it will point at the code to update.
#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum EnemyBehavior {
    #[default]
    Walker = 0,
    Charger = 1,
    BeamBoss = 2,
}

#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum EnemyTier {
    #[default]
    Normal = 0,
    MiniBoss = 1,
    Boss = 2,
}

/// Data-driven description of one enemy type, authored as a `.tres`.
#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct EnemyData {
    base: Base<Resource>,

    /// Stable key passed through the `enemy_died` signal.
    #[export]
    pub id: StringName,

    #[export]
    pub display_name: GString,

    #[export]
    pub max_hp: f32,

    #[export]
    pub speed: f32,

    #[export]
    pub contact_damage: f32,

    #[export]
    pub half_width: f32,

    /// XP awarded in step 4; declared now so the `.tres` files don't change.
    #[export]
    pub honey_value: i32,

    #[export]
    #[init(val = 1.0)]
    pub threat_cost: f32,

    #[export]
    #[init(val = 1.0)]
    pub spawn_weight: f32,

    #[export]
    #[init(val = 0.0)]
    pub unlock_time: f64,

    /// Placeholder until real art exists; applied to the enemy sprite if set.
    #[export]
    pub texture: Option<Gd<Texture2D>>,

    #[export]
    pub behavior: EnemyBehavior,

    #[export]
    pub tier: EnemyTier,

    #[export]
    #[init(val = 0.0)]
    pub knockback_resist: f32,

    #[export]
    #[init(val = 0.0)]
    pub y_jitter: f32,

    #[export]
    #[init(val = 1)]
    pub pack_min: i32,

    #[export]
    #[init(val = 1)]
    pub pack_max: i32,

    #[export_group(name = "Charger")]
    #[export]
    #[init(val = 90.0)]
    pub enter_speed: f32,

    #[export]
    #[init(val = 150.0)]
    pub stage_distance: f32,

    #[export]
    #[init(val = 1.0)]
    pub rev_time: f32,

    #[export]
    #[init(val = 380.0)]
    pub dash_speed: f32,

    #[export]
    #[init(val = 340.0)]
    pub dash_distance: f32,

    #[export]
    #[init(val = 30.0)]
    pub dash_damage: f32,

    #[export]
    #[init(val = 0.4)]
    pub turn_pause: f32,

    #[export_group(name = "Boss")]
    #[export]
    #[init(val = 130.0)]
    pub preferred_range: f32,

    #[export]
    #[init(val = 1.2)]
    pub attack_gap: f32,

    #[export]
    #[init(val = 170.0)]
    pub sweep_reach: f32,

    #[export]
    #[init(val = 1.0)]
    pub sweep_telegraph: f32,

    #[export]
    #[init(val = 15.0)]
    pub sweep_damage: f32,

    #[export]
    #[init(val = 3)]
    pub column_count: i32,

    #[export]
    #[init(val = 48.0)]
    pub column_spacing: f32,

    #[export]
    #[init(val = 20.0)]
    pub column_width: f32,

    #[export]
    #[init(val = 0.9)]
    pub column_telegraph: f32,

    #[export]
    #[init(val = 25.0)]
    pub column_damage: f32,
}
