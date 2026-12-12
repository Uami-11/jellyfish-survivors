use godot::classes::{AudioServer, Node};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Settings {
    base: Base<Node>,

    #[init(val = true)]
    screen_shake_enabled: bool,
    #[init(val = 0.5)]
    music_volume: f32,
    #[init(val = 0.5)]
    sfx_volume: f32,
}

#[godot_api]
impl Settings {
    #[func]
    pub fn is_screen_shake_enabled(&self) -> bool {
        self.screen_shake_enabled
    }

    #[func]
    pub fn set_screen_shake_enabled(&mut self, enabled: bool) {
        self.screen_shake_enabled = enabled;
    }

    #[func]
    pub fn get_music_volume(&self) -> f32 {
        self.music_volume
    }

    #[func]
    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume.clamp(0.0, 1.0);
        Self::set_bus_volume("Music", self.music_volume);
    }

    #[func]
    pub fn get_sfx_volume(&self) -> f32 {
        self.sfx_volume
    }

    #[func]
    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.sfx_volume = volume.clamp(0.0, 1.0);
        Self::set_bus_volume("SFX", self.sfx_volume);
    }
}

#[godot_api]
impl INode for Settings {
    fn ready(&mut self) {
        Self::set_bus_volume("Music", self.music_volume);
        Self::set_bus_volume("SFX", self.sfx_volume);
    }
}

impl Settings {
    fn set_bus_volume(bus_name: &str, volume: f32) {
        let mut audio_server = AudioServer::singleton();
        let index = audio_server.get_bus_index(&StringName::from(bus_name));
        if index < 0 {
            return;
        }
        let db = if volume <= 0.001 {
            -80.0
        } else {
            volume.log10() * 20.0
        };
        audio_server.set_bus_volume_db(index, db);
    }
}
