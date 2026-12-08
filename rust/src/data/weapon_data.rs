use godot::classes::Resource;
use godot::prelude::*;

/// Behavior archetypes shared by all weapons. Step 3 only implements `Melee`;
/// the rest log a warning until step 6 fills them in.
#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum WeaponArchetype {
    #[default]
    Melee = 0,
    Projectile = 1,
    Beam = 2,
    Zone = 3,
    Pulse = 4,
}

/// Data-driven description of one weapon, authored as a `.tres`.
#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct WeaponData {
    base: Base<Resource>,

    /// Stable key used by upgrades and the loadout.
    #[export]
    pub id: StringName,

    #[export]
    pub display_name: GString,

    #[export]
    pub archetype: WeaponArchetype,

    #[export]
    #[init(val = 25.0)]
    pub base_damage: f32,

    /// Seconds between attacks at level 1.
    #[export]
    #[init(val = 0.8)]
    pub cooldown: f32,

    /// Reach in pixels. For melee this is how far the swing extends.
    #[export]
    #[init(val = 56.0)]
    pub area: f32,

    /// Pixels the enemy is pushed by a hit.
    #[export]
    #[init(val = 8.0)]
    pub knockback: f32,

    /// Fractional damage increase per level, e.g. `0.10` for +10%.
    #[export]
    #[init(val = 0.10)]
    pub growth_per_level: f32,
}
