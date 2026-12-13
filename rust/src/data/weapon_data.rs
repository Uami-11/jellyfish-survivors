use godot::classes::{Resource, SpriteFrames, Texture2D};
use godot::prelude::*;

#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum WeaponArchetype {
    #[default]
    Melee = 0,
    Projectile = 1,
    Beam = 2,
    Strike = 3,
    Pulse = 4,
}

#[derive(GodotConvert, Var, Export, Clone, Copy, Eq, PartialEq, Debug, Default)]
#[godot(via = i64)]
#[repr(i64)]
pub enum Aim {
    #[default]
    Facing = 0,
    BothSides = 1,
    Nearest = 2,
    RandomInView = 3,
    SelfCentered = 4,
}

#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct WeaponData {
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
    pub archetype: WeaponArchetype,

    #[export]
    pub aim: Aim,

    #[export]
    #[init(val = 25.0)]
    pub base_damage: f32,

    #[export]
    #[init(val = 0.8)]
    pub cooldown: f32,

    #[export]
    #[init(val = 56.0)]
    pub area: f32,

    #[export]
    #[init(val = 8.0)]
    pub knockback: f32,

    #[export]
    #[init(val = 0.12)]
    pub growth_per_level: f32,

    #[export]
    pub sprite_frames: OnEditor<Gd<SpriteFrames>>,

    #[export]
    #[init(val = StringName::from("default"))]
    pub anim: StringName,

    #[export]
    #[init(val = 0.0)]
    pub anim_fps: f32,

    #[export]
    #[init(val = 1.0)]
    pub visual_scale: f32,

    /// Render order for this weapon's visuals (projectiles). Higher draws on
    /// top; `0` keeps the default layer behind the player's attack effects.
    #[export]
    #[init(val = 0)]
    pub z_index: i32,

    #[export]
    #[init(val = 1)]
    pub count: i32,

    #[export]
    #[init(val = 0)]
    pub count_every: i32,

    #[export]
    #[init(val = 0)]
    pub pierce: i32,

    #[export]
    #[init(val = 0)]
    pub pierce_every: i32,

    #[export]
    #[init(val = 0)]
    pub area_every: i32,

    #[export]
    #[init(val = 240.0)]
    pub speed: f32,

    #[export]
    #[init(val = 2.0)]
    pub lifetime: f32,

    #[export]
    #[init(val = 0.0)]
    pub volley_gap: f32,

    #[export]
    #[init(val = 0)]
    pub hit_frame: i32,

    #[export]
    pub fire_sfx: StringName,
}
