use godot::classes::Node;
use godot::prelude::*;

use super::events::Events;
use super::run_state::RunState;

#[allow(dead_code)]
pub const EVENTS_PATH: &str = "/root/Events";
pub const RUN_STATE_PATH: &str = "/root/RunStateGlobal";

/// Fetch the Events signal-bus autoload.
#[allow(dead_code)]
pub fn events(from: &Node) -> Gd<Events> {
    from.get_node_as(EVENTS_PATH)
}

/// Fetch the RunState autoload.
pub fn run_state(from: &Node) -> Gd<RunState> {
    from.get_node_as(RUN_STATE_PATH)
}
