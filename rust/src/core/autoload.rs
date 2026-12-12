use godot::classes::Node;
use godot::prelude::*;

use super::events::Events;
use super::run_state::RunState;
use super::upgrade_pool::UpgradePool;
use crate::audio::audio_director::AudioDirector;

#[allow(dead_code)]
pub const EVENTS_PATH: &str = "/root/Events";
pub const RUN_STATE_PATH: &str = "/root/RunStateGlobal";
pub const UPGRADE_POOL_PATH: &str = "/root/UpgradePoolGlobal";
#[allow(dead_code)]
pub const AUDIO_DIRECTOR_PATH: &str = "/root/AudioDirectorGlobal";

/// Fetch the Events signal-bus autoload.
#[allow(dead_code)]
pub fn events(from: &Node) -> Gd<Events> {
    from.get_node_as(EVENTS_PATH)
}

/// Fetch the RunState autoload.
pub fn run_state(from: &Node) -> Gd<RunState> {
    from.get_node_as(RUN_STATE_PATH)
}

/// Fetch the UpgradePool autoload.
pub fn upgrade_pool(from: &Node) -> Gd<UpgradePool> {
    from.get_node_as(UPGRADE_POOL_PATH)
}

#[allow(dead_code)]
pub fn audio_director(from: &Node) -> Gd<AudioDirector> {
    from.get_node_as(AUDIO_DIRECTOR_PATH)
}
