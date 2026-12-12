use godot::prelude::*;

mod audio;
mod core;
mod data;
mod enemies;
mod ui;
mod weapons;
mod world;

struct GodotRust;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRust {}
