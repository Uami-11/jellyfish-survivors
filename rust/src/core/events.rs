use godot::classes::Node;
use godot::prelude::*;

use crate::data::enemy_data::EnemyData;

/// Signal bus. No logic, no state: just the signals every other system talks through.
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Events {
    base: Base<Node>,
}

#[godot_api]
impl Events {
    #[signal]
    pub fn enemy_died(x: f32, data: Gd<EnemyData>);

    #[signal]
    pub fn honey_collected(amount: i64);

    #[signal]
    pub fn level_up_pending();

    #[signal]
    pub fn upgrade_chosen(upgrade_id: StringName);

    /// The owned weapon set or any weapon level changed. Listeners re-sync.
    #[signal]
    pub fn loadout_changed();

    #[signal]
    pub fn player_hurt(current_hp: f32, max_hp: f32);

    #[signal]
    pub fn player_died();

    #[signal]
    pub fn run_won();

    #[signal]
    pub fn endless_mode_started();

    #[signal]
    pub fn boss_spawned();

    #[signal]
    pub fn overdrive_changed(active: bool);

    #[signal]
    pub fn shake_requested(strength: f32, duration: f32);

    #[signal]
    pub fn damage_dealt(x: f32, amount: f32);

    #[signal]
    pub fn sfx_requested(id: StringName);

    #[signal]
    pub fn music_requested(id: StringName, fade: f32);

    #[signal]
    pub fn music_intensity(target: f32, fade: f32);
}
