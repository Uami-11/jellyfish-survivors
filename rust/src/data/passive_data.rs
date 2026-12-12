use godot::classes::{Resource, Texture2D};
use godot::prelude::*;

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

#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct PassiveData {
    base: Base<Resource>,

    #[export]
    pub id: StringName,

    #[export]
    pub display_name: GString,

    #[export]
    pub description: GString,

    #[export]
    pub icon: Option<Gd<Texture2D>>,

    #[export]
    pub stat: PassiveStat,

    #[export]
    #[init(val = 0.10)]
    pub per_level: f32,

    #[export]
    #[init(val = 40)]
    pub weight: i32,
}
