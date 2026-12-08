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
}
