use godot::prelude::*;

mod core;
mod world;

struct GodotRust;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRust {}
