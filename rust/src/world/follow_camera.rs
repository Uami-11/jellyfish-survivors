use godot::classes::{Camera2D, ICamera2D};
use godot::prelude::*;

use super::player::Player;

/// Follows the player on x and pins itself to the lane's y.
#[derive(GodotClass)]
#[class(init, base=Camera2D)]
pub struct FollowCamera {
    base: Base<Camera2D>,

    #[export]
    #[init(val = 135.0)]
    lane_y: f32,

    /// Higher values catch up faster. 0 = instant.
    #[export]
    #[init(val = 10.0)]
    follow_speed: f32,

    /// Assign the Player node in the inspector.
    #[export]
    player: OnEditor<Gd<Player>>,
}

#[godot_api]
impl FollowCamera {
    #[func]
    pub fn shake(&mut self, _strength: f32, _duration: f32) {
        // Filled in at the juice stage.
    }
}

#[godot_api]
impl ICamera2D for FollowCamera {
    fn ready(&mut self) {
        // We do our own smoothing; don't let the engine fight us.
        self.base_mut().set_position_smoothing_enabled(false);
    }

    fn process(&mut self, delta: f64) {
        let target_x = self.player.bind().get_x();

        let current = self.base().get_position();
        let t = if self.follow_speed <= 0.0 {
            1.0
        } else {
            1.0 - (-self.follow_speed * delta as f32).exp()
        };
        let x = current.x + (target_x - current.x) * t;
        let lane_y = self.lane_y;
        let position = Vector2::new(x, lane_y).round();

        self.base_mut().set_position(position);
    }
}
