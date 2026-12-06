use godot::classes::{Camera2D, ICamera2D};
use godot::prelude::*;

use super::player::Player;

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

    /// Current eased look-ahead offset (not exported).
    lead: f32,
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
    fn process(&mut self, delta: f64) {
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
