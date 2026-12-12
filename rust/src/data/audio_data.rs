use godot::classes::{AudioStream, Resource};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct SfxEntry {
    base: Base<Resource>,

    #[export]
    pub id: StringName,

    #[export]
    pub streams: Array<Gd<AudioStream>>,

    #[export]
    #[init(val = 0.0)]
    pub volume_db: f32,

    #[export]
    #[init(val = 0.08)]
    pub pitch_variance: f32,

    #[export]
    #[init(val = 0.0)]
    pub min_interval: f32,

    #[export]
    #[init(val = 3)]
    pub max_voices: i32,
}

#[derive(GodotClass)]
#[class(init, base=Resource)]
pub struct MusicEntry {
    base: Base<Resource>,

    #[export]
    pub id: StringName,

    #[export]
    pub layers: Array<Gd<AudioStream>>,

    #[export]
    #[init(val = 0.0)]
    pub volume_db: f32,
}
