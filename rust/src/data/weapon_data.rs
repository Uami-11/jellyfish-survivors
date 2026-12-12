use godot::classes::{Resource, SpriteFrames, Texture2D};
use godot::prelude::*;

/// Behavior archetypes shared by all weapons.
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

/// How a weapon picks the direction or position of its shots.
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

    /// One short line shown on the upgrade card.
    #[export]
    pub description: GString,

    /// Optional card icon. Empty falls back to the first frame of `anim`.
    #[export]
    pub icon: Option<Gd<Texture2D>>,

    #[export]
    pub archetype: WeaponArchetype,

    #[export]
    pub aim: Aim,

    #[export]
    #[init(val = 25.0)]
    pub base_damage: f32,

    /// Seconds between attacks at level 1.
    #[export]
    #[init(val = 0.8)]
    pub cooldown: f32,

    /// Reach in pixels. For melee this is how far the swing extends; for
    /// pulses and strikes it is the hit radius.
    #[export]
    #[init(val = 56.0)]
    pub area: f32,

    /// Pixels the enemy is pushed by a hit.
    #[export]
    #[init(val = 8.0)]
    pub knockback: f32,

    /// Fractional damage increase per level, e.g. `0.12` for +12%.
    #[export]
    #[init(val = 0.12)]
    pub growth_per_level: f32,

    /// Frames used by the visual. Projectiles and one-shot effects share this.
    #[export]
    pub sprite_frames: OnEditor<Gd<SpriteFrames>>,

    /// Animation name inside `sprite_frames`.
    #[export]
    #[init(val = StringName::from("default"))]
    pub anim: StringName,

    /// Animation playback rate. Zero keeps the SpriteFrames animation speed.
    #[export]
    #[init(val = 0.0)]
    pub anim_fps: f32,

    /// Extra visual multiplier on top of the area-driven sizing.
    #[export]
    #[init(val = 1.0)]
    pub visual_scale: f32,

    /// Shots fired per attack before `Stats.extra_count` is added.
    #[export]
    #[init(val = 1)]
    pub count: i32,

    /// One extra shot every N weapon levels. `0` disables the milestone.
    #[export]
    #[init(val = 0)]
    pub count_every: i32,

    /// Extra enemies a projectile can hit beyond the first.
    #[export]
    #[init(val = 0)]
    pub pierce: i32,

    /// One extra pierce every N weapon levels. `0` disables the milestone.
    #[export]
    #[init(val = 0)]
    pub pierce_every: i32,

    /// +15% area every N weapon levels. `0` disables the milestone.
    #[export]
    #[init(val = 0)]
    pub area_every: i32,

    /// Projectile speed in pixels per second.
    #[export]
    #[init(val = 240.0)]
    pub speed: f32,

    /// Projectile lifetime in seconds.
    #[export]
    #[init(val = 2.0)]
    pub lifetime: f32,

    /// Seconds between shots in a multi-shot volley.
    #[export]
    #[init(val = 0.0)]
    pub volley_gap: f32,

    /// Animation frame at which a non-projectile hit lands.
    #[export]
    #[init(val = 0)]
    pub hit_frame: i32,

    #[export]
    pub fire_sfx: StringName,
}
