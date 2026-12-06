use godot::classes::Node2D;
use godot::prelude::*;

use crate::core::autoload;

/// Top-level gameplay glue. Later steps hang spawning, waves and win/lose logic off this.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct GameWorld {
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for GameWorld {
    fn ready(&mut self) {
        autoload::run_state(&self.base()).bind_mut().reset();
    }

    fn process(&mut self, delta: f64) {
        autoload::run_state(&self.base()).bind_mut().tick(delta);
    }
}
