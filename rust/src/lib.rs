use godot::prelude::*;

mod core;
mod data;
mod enemies;
mod world;

struct GodotRust;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRust {}
