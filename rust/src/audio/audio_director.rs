use std::collections::{HashMap, HashSet};

use godot::classes::{AudioServer, AudioStreamPlayer, INode};
use godot::global::{randf_range, randi_range};
use godot::prelude::*;

use crate::core::autoload;
use crate::data::audio_data::{MusicEntry, SfxEntry};
use crate::data::enemy_data::EnemyTier;

struct VoiceState {
    player: Gd<AudioStreamPlayer>,
    started_at: f64,
    entry_id: String,
}

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct AudioDirector {
    base: Base<Node>,

    #[export]
    pub sfx_entries: Array<Gd<SfxEntry>>,

    #[export]
    pub music_entries: Array<Gd<MusicEntry>>,

    #[export]
    #[init(val = 16)]
    pub sfx_voices: i32,

    #[export]
    #[init(val = false)]
    pub debug_audio: bool,

    sfx_lookup: HashMap<String, Gd<SfxEntry>>,
    music_lookup: HashMap<String, Gd<MusicEntry>>,
    voices: Vec<VoiceState>,
    music_players: Vec<Gd<AudioStreamPlayer>>,
    current_music: String,
    current_music_volume: f32,
    previous_music_volume: f32,
    #[init(val = 0)]
    music_active_slot: i32,
    #[init(val = 0)]
    music_previous_slot: i32,
    #[init(val = false)]
    has_previous_music: bool,
    music_fade_remaining: f32,
    music_fade_total: f32,
    music_fade_in: bool,
    intensity_target: f32,
    intensity: f32,
    intensity_fade_remaining: f32,
    intensity_fade_total: f32,
    duck_db: f32,
    last_sfx_time: HashMap<String, f64>,
    warned_missing: HashSet<String>,
    warned_empty: HashSet<String>,
    last_pickup_time: f64,
    pickup_pitch_step: f32,
    audio_time: f64,
}

#[godot_api]
impl AudioDirector {}

#[godot_api]
impl INode for AudioDirector {
    fn ready(&mut self) {
        self.rebuild_lookups();
        self.create_players();

        let events = autoload::events(&self.base());
        events
            .signals()
            .sfx_requested()
            .connect_other(self, Self::on_sfx_requested);
        events
            .signals()
            .damage_dealt()
            .connect_other(self, Self::on_damage_dealt);
        events
            .signals()
            .music_requested()
            .connect_other(self, Self::on_music_requested);
        events
            .signals()
            .music_intensity()
            .connect_other(self, Self::on_music_intensity);
        events
            .signals()
            .enemy_died()
            .connect_other(self, Self::on_enemy_died);
        events
            .signals()
            .honey_collected()
            .connect_other(self, Self::on_honey_collected);
        events
            .signals()
            .level_up_pending()
            .connect_other(self, Self::on_level_up_pending);
        events
            .signals()
            .upgrade_chosen()
            .connect_other(self, Self::on_upgrade_chosen);
        events
            .signals()
            .player_hurt()
            .connect_other(self, Self::on_player_hurt);
        events
            .signals()
            .player_died()
            .connect_other(self, Self::on_player_died);
        events
            .signals()
            .boss_spawned()
            .connect_other(self, Self::on_boss_spawned);
    }

    fn process(&mut self, delta: f64) {
        self.audio_time += delta;
        let delta = delta as f32;
        self.tick_music(delta);
        self.tick_intensity(delta);
        self.tick_ducking(delta);
    }
}

impl AudioDirector {
    fn rebuild_lookups(&mut self) {
        self.sfx_lookup.clear();
        self.music_lookup.clear();
        for entry in self.sfx_entries.iter_shared() {
            self.sfx_lookup
                .insert(entry.bind().id.to_string(), entry.clone());
        }
        for entry in self.music_entries.iter_shared() {
            self.music_lookup
                .insert(entry.bind().id.to_string(), entry.clone());
        }
    }

    fn create_players(&mut self) {
        let count = self.sfx_voices.max(1) as usize;
        for _ in 0..count {
            let mut player = AudioStreamPlayer::new_alloc();
            player.set_bus(&StringName::from("SFX"));
            self.base_mut().add_child(&player);
            self.voices.push(VoiceState {
                player,
                started_at: 0.0,
                entry_id: String::new(),
            });
        }

        for _ in 0..4 {
            let mut player = AudioStreamPlayer::new_alloc();
            player.set_bus(&StringName::from("Music"));
            player.set_volume_db(-80.0);
            self.base_mut().add_child(&player);
            self.music_players.push(player);
        }
    }

    fn on_sfx_requested(&mut self, id: StringName) {
        self.play_sfx(&id);
    }

    fn on_damage_dealt(&mut self, _x: f32, _amount: f32) {
        self.request_sfx("hit");
    }

    fn on_music_requested(&mut self, id: StringName, fade: f32) {
        self.play_music(&id, fade);
    }

    fn on_music_intensity(&mut self, target: f32, fade: f32) {
        self.intensity_target = target.clamp(0.0, 1.0);
        self.intensity_fade_total = fade.max(0.0);
        self.intensity_fade_remaining = self.intensity_fade_total;
    }

    fn on_enemy_died(&mut self, _x: f32, data: Gd<crate::data::enemy_data::EnemyData>) {
        let tier = data.bind().tier;
        let id = match tier {
            EnemyTier::Normal => "enemy_die",
            EnemyTier::MiniBoss => "miniboss_die",
            EnemyTier::Boss => {
                self.on_music_intensity(0.0, 0.5);
                self.play_music(&StringName::from("world"), 0.75);
                "boss_die"
            }
        };
        self.request_sfx(id);
    }

    fn on_honey_collected(&mut self, _amount: i64) {
        self.request_sfx("pickup");
    }

    fn on_level_up_pending(&mut self) {
        self.request_sfx("level_up");
    }

    fn on_upgrade_chosen(&mut self, _id: StringName) {
        self.request_sfx("upgrade_pick");
    }

    fn on_player_hurt(&mut self, _current: f32, _max: f32) {
        self.request_sfx("player_hurt");
    }

    fn on_player_died(&mut self) {
        self.request_sfx("player_death");
        self.music_fade_remaining = 1.0;
        self.music_fade_total = 1.0;
        self.music_fade_in = false;
    }

    fn on_boss_spawned(&mut self) {
        self.request_sfx("boss_warning");
        self.play_music(&StringName::from("boss"), 1.0);
    }

    fn request_sfx(&mut self, id: &str) {
        self.play_sfx(&StringName::from(id));
    }

    fn play_sfx(&mut self, id: &StringName) {
        let key = id.to_string();
        if self.debug_audio {
            godot_print!("SFX requested: {key}");
        }

        let Some(entry) = self.sfx_lookup.get(&key).cloned() else {
            if self.warned_missing.insert(key.clone()) {
                godot_warn!("AudioDirector: no SfxEntry for \"{key}\"");
            }
            return;
        };

        let entry_ref = entry.bind();
        if entry_ref.streams.is_empty() {
            if self.warned_empty.insert(key.clone()) {
                godot_print!("AudioDirector: SFX \"{key}\" has no stream");
            }
            return;
        }

        let now = self.audio_time;
        let elapsed = self
            .last_sfx_time
            .get(&key)
            .map_or(f64::MAX, |last| now - last);
        if elapsed < entry_ref.min_interval as f64 {
            return;
        }

        let active_count = self
            .voices
            .iter()
            .filter(|voice| voice.entry_id == key && voice.player.is_playing())
            .count();
        if active_count >= entry_ref.max_voices.max(1) as usize {
            return;
        }

        let index = self
            .voices
            .iter()
            .position(|voice| !voice.player.is_playing())
            .or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| a.started_at.total_cmp(&b.started_at))
                    .map(|(index, _)| index)
            });
        let Some(index) = index else {
            return;
        };

        let Some(stream) = entry_ref
            .streams
            .get(randi_range(0, entry_ref.streams.len() as i64 - 1) as usize)
        else {
            return;
        };
        let mut pitch = 1.0
            + randf_range(
                -entry_ref.pitch_variance as f64,
                entry_ref.pitch_variance as f64,
            );
        if key == "pickup" {
            if elapsed < 0.3 {
                self.pickup_pitch_step = (self.pickup_pitch_step + 0.04).min(0.3);
            } else {
                self.pickup_pitch_step = 0.0;
            }
            pitch += self.pickup_pitch_step as f64;
            self.last_pickup_time = now;
        }

        let voice = &mut self.voices[index];
        voice.player.set_stream(&stream);
        voice.player.set_volume_db(entry_ref.volume_db);
        voice.player.set_pitch_scale(pitch as f32);
        voice.player.play();
        voice.started_at = now;
        voice.entry_id = key.clone();
        self.last_sfx_time.insert(key, now);
    }

    fn play_music(&mut self, id: &StringName, fade: f32) {
        let key = id.to_string();
        if self.debug_audio {
            godot_print!("Music requested: {key}");
        }
        if self.current_music == key {
            return;
        }
        let Some(entry) = self.music_lookup.get(&key).cloned() else {
            if self.warned_missing.insert(format!("music:{key}")) {
                godot_warn!("AudioDirector: no MusicEntry for \"{key}\"");
            }
            return;
        };

        let new_slot = if self.current_music.is_empty() {
            self.music_active_slot
        } else if self.music_active_slot == 0 {
            2
        } else {
            0
        };
        let old_slot = self.music_active_slot;
        self.music_previous_slot = old_slot;
        self.has_previous_music = !self.current_music.is_empty();
        self.previous_music_volume = self.current_music_volume;

        for index in new_slot..new_slot + 2 {
            self.music_players[index as usize].stop();
            self.music_players[index as usize].set_volume_db(-80.0);
        }
        for (index, stream) in entry.bind().layers.iter_shared().enumerate().take(2) {
            self.music_players[new_slot as usize + index].set_stream(&stream);
            self.music_players[new_slot as usize + index].play();
        }
        self.music_active_slot = new_slot;
        self.current_music = key;
        self.current_music_volume = entry.bind().volume_db;
        self.music_fade_total = fade.max(0.0);
        self.music_fade_remaining = self.music_fade_total;
        self.music_fade_in = true;
        if self.music_fade_total <= 0.0 {
            self.set_music_volumes(1.0);
        }
    }

    fn tick_music(&mut self, delta: f32) {
        if self.music_fade_remaining <= 0.0 {
            return;
        }
        self.music_fade_remaining = (self.music_fade_remaining - delta).max(0.0);
        let remaining_ratio = self.music_fade_remaining / self.music_fade_total.max(0.001);
        let progress = if self.music_fade_in {
            1.0 - remaining_ratio
        } else {
            remaining_ratio
        };
        self.set_music_volumes(progress);
        if self.music_fade_remaining <= 0.0 && !self.music_fade_in {
            for player in &mut self.music_players {
                player.stop();
            }
        } else if self.music_fade_remaining <= 0.0 {
            if self.has_previous_music {
                for index in self.music_previous_slot..self.music_previous_slot + 2 {
                    self.music_players[index as usize].stop();
                }
                self.has_previous_music = false;
            }
        }
    }

    fn set_music_volumes(&mut self, progress: f32) {
        let fade_db = if progress <= 0.001 {
            -80.0
        } else {
            progress.clamp(0.0, 1.0).log10() * 20.0
        };
        let old_progress = (1.0 - progress).clamp(0.0, 1.0);
        let old_fade_db = if old_progress <= 0.001 {
            -80.0
        } else {
            old_progress.log10() * 20.0
        };
        let current = self.music_active_slot as usize;
        self.music_players[current].set_volume_db(self.current_music_volume + fade_db);
        self.music_players[current + 1].set_volume_db(-80.0 + 80.0 * self.intensity + fade_db);

        if self.has_previous_music {
            let previous = self.music_previous_slot as usize;
            self.music_players[previous].set_volume_db(self.previous_music_volume + old_fade_db);
            self.music_players[previous + 1]
                .set_volume_db(-80.0 + 80.0 * self.intensity + old_fade_db);
        }
    }

    fn tick_intensity(&mut self, delta: f32) {
        if self.intensity_fade_remaining <= 0.0 {
            self.intensity = self.intensity_target;
        } else {
            self.intensity_fade_remaining = (self.intensity_fade_remaining - delta).max(0.0);
            let t = 1.0 - self.intensity_fade_remaining / self.intensity_fade_total.max(0.001);
            self.intensity += (self.intensity_target - self.intensity) * t.clamp(0.0, 1.0);
        }
        if self.music_fade_remaining <= 0.0 {
            self.set_music_volumes(1.0);
        }
    }

    fn tick_ducking(&mut self, delta: f32) {
        let target = if self.base().get_tree().is_paused() {
            -8.0
        } else {
            0.0
        };
        let t = (delta * 8.0).min(1.0);
        self.duck_db += (target - self.duck_db) * t;
        let mut audio_server = AudioServer::singleton();
        let index = audio_server.get_bus_index(&StringName::from("Music"));
        if index >= 0 {
            audio_server.set_bus_volume_db(index, self.duck_db);
        }
    }
}
