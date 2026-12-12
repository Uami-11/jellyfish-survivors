use godot::classes::{Resource, Texture2D};
use godot::prelude::*;

/// Stat affected by a passive. Every variant is already read by gameplay, so a
/// new passive only needs a `.tres` file.
#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum PassiveStat {
    #[default]
    Damage = 0,
    Cooldown = 1,
    Area = 2,
    MoveSpeed = 3,
    Magnet = 4,
    MaxHp = 5,
    XpGain = 6,
}

/// Data-driven stat upgrade, authored as a `.tres`.
#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct PassiveData {
    base: Base<Resource>,

    /// Stable key used by the loadout and the upgrade pool.
    #[export]
    pub id: StringName,

    #[export]
    pub display_name: GString,

    /// One short line shown on the upgrade card.
    #[export]
    pub description: GString,

    #[export]
    pub icon: Option<Gd<Texture2D>>,

    #[export]
    pub stat: PassiveStat,

    /// Bonus added by one level, e.g. `0.10` for +10%.
    #[export]
    #[init(val = 0.10)]
    pub per_level: f32,

    /// Relative chance of appearing in a roll.
    #[export]
    #[init(val = 40)]
    pub weight: i32,
}
