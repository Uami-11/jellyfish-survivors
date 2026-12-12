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
    pub fn gold_collected(amount: i64);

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
    pub fn boss_spawned();

    #[signal]
    pub fn overdrive_changed(active: bool);
}
