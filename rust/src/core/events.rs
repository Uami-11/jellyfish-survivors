use godot::classes::Node;
use godot::prelude::*;

/// Signal bus. No logic, no state: just the signals every other system talks through.
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Events {
    base: Base<Node>,
}

#[godot_api]
impl Events {
    #[signal]
    fn enemy_died(x: f32, enemy_id: i64);

    #[signal]
    fn honey_collected(amount: i64);

    #[signal]
    fn gold_collected(amount: i64);

    #[signal]
    fn level_up_pending();

    #[signal]
    fn upgrade_chosen(upgrade_id: StringName);

    #[signal]
    fn player_hurt(current_hp: f32, max_hp: f32);

    #[signal]
    fn player_died();

    #[signal]
    fn boss_spawned();

    #[signal]
    fn overdrive_changed(active: bool);
}
