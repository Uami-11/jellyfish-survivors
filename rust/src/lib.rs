use godot::prelude::*;

mod core;
mod data;
mod enemies;
mod weapons;
mod world;

struct GodotRust;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRust {}
