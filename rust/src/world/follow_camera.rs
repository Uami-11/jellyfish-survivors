use godot::classes::{Camera2D, ICamera2D};
use godot::global::randi_range;
use godot::prelude::*;

use super::player::Player;
use crate::core::autoload;

/// Locks to the player's x (whole pixels) and eases a look-ahead offset in the
/// facing direction. Only the offset is smoothed, and both parts are rounded
/// separately, so the player's screen position always moves in whole pixels.
#[derive(GodotClass)]
#[class(init, base=Camera2D)]
pub struct FollowCamera {
    base: Base<Camera2D>,

    #[export]
    #[init(val = 135.0)]
    lane_y: f32,

    /// How far the camera pushes ahead in the facing direction. 0 = locked on player.
    #[export]
    #[init(val = 40.0)]
    lead_distance: f32,

    /// How quickly the lead eases toward the facing side. 0 = instant.
    #[export]
    #[init(val = 6.0)]
    lead_speed: f32,

    /// Assign the Player node in the inspector.
    #[export]
    player: OnEditor<Gd<Player>>,

    #[export]
    #[init(val = true)]
    shake_enabled: bool,

    #[export]
    #[init(val = 8.0)]
    max_amplitude: f32,

    #[export]
    #[init(val = 30.0)]
    shake_rate: f32,

    #[export]
    #[init(val = 0.5)]
    y_scale: f32,

    #[export]
    #[init(val = 3.0)]
    player_hurt_shake_strength: f32,

    #[export]
    #[init(val = 0.2)]
    player_hurt_shake_duration: f32,

    #[export]
    #[init(val = 6.0)]
    boss_spawn_shake_strength: f32,

    #[export]
    #[init(val = 0.9)]
    boss_spawn_shake_duration: f32,

    #[export]
    #[init(val = 8.0)]
    player_death_shake_strength: f32,

    #[export]
    #[init(val = 0.7)]
    player_death_shake_duration: f32,

    /// Current eased look-ahead offset (not exported).
    lead: f32,

    shake_amplitude: f32,
    shake_remaining: f32,
    shake_total: f32,
    shake_tick: f32,
}

#[godot_api]
impl FollowCamera {
    #[func]
    pub fn shake(&mut self, strength: f32, duration: f32) {
        if !self.shake_enabled || strength <= self.shake_amplitude || duration <= 0.0 {
            return;
        }

        self.shake_amplitude = strength.min(self.max_amplitude.max(0.0));
        self.shake_total = duration;
        self.shake_remaining = duration;
        self.shake_tick = 0.0;
    }

    #[func]
    pub fn clear_shake(&mut self) {
        self.shake_amplitude = 0.0;
        self.shake_remaining = 0.0;
        self.shake_total = 0.0;
        self.shake_tick = 0.0;
        self.base_mut().set_offset(Vector2::ZERO);
    }
}

#[godot_api]
impl ICamera2D for FollowCamera {
    fn ready(&mut self) {
        let events = autoload::events(&self.base());
        events
            .signals()
            .shake_requested()
            .connect_other(self, Self::on_shake_requested);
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
        events
            .signals()
            .level_up_pending()
            .connect_other(self, Self::on_level_up_pending);
    }

    fn process(&mut self, delta: f64) {
        self.shake_enabled = crate::core::autoload::settings(&self.base())
            .bind()
            .is_screen_shake_enabled();
        if !self.shake_enabled {
            self.clear_shake();
        }
        self.tick_shake(delta as f32);

        // Borrow the player in a small block so bind() ends before we touch self.
        let (player_x, facing) = {
            let player = self.player.bind();
            (player.get_x(), player.get_facing() as f32)
        };

        let target_lead = facing * self.lead_distance;
        let t = if self.lead_speed <= 0.0 {
            1.0
        } else {
            1.0 - (-self.lead_speed * delta as f32).exp()
        };
        self.lead += (target_lead - self.lead) * t;

        // Round the two parts separately: the player's screen offset
        // is then -round(lead), which only changes in whole-pixel steps.
        let x = player_x.round() + self.lead.round();
        let y = self.lane_y.round();

        self.base_mut().set_position(Vector2::new(x, y));
    }
}

impl FollowCamera {
    fn on_shake_requested(&mut self, strength: f32, duration: f32) {
        self.shake(strength, duration);
    }

    fn on_player_hurt(&mut self, _current_hp: f32, _max_hp: f32) {
        self.shake(
            self.player_hurt_shake_strength,
            self.player_hurt_shake_duration,
        );
    }

    fn on_player_died(&mut self) {
        self.shake(
            self.player_death_shake_strength,
            self.player_death_shake_duration,
        );
    }

    fn on_boss_spawned(&mut self) {
        self.shake(
            self.boss_spawn_shake_strength,
            self.boss_spawn_shake_duration,
        );
    }

    fn on_level_up_pending(&mut self) {
        self.clear_shake();
    }

    fn tick_shake(&mut self, delta: f32) {
        if self.shake_remaining <= 0.0 || self.shake_amplitude <= 0.0 {
            self.base_mut().set_offset(Vector2::ZERO);
            return;
        }

        let old_remaining = self.shake_remaining;
        self.shake_remaining = (self.shake_remaining - delta).max(0.0);
        if self.shake_remaining <= 0.0 {
            self.clear_shake();
            return;
        }

        self.shake_amplitude *= self.shake_remaining / old_remaining.max(0.0001);
        self.shake_tick -= delta;
        let interval = 1.0 / self.shake_rate.max(1.0);
        if self.shake_tick <= 0.0 {
            self.shake_tick += interval;
            let amplitude = self.shake_amplitude.round() as i64;
            let x = randi_range(-amplitude, amplitude) as f32;
            let y = randi_range(
                -(amplitude as f32 * self.y_scale).round() as i64,
                (amplitude as f32 * self.y_scale).round() as i64,
            ) as f32;
            self.base_mut()
                .set_offset(Vector2::new(x.round(), y.round()));
        }
    }
}
