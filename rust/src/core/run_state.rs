use godot::prelude::*;

use super::stats::Stats;

/// XP required for the first level-up. Placeholder; the real curve comes later.
const FIRST_XP_TO_NEXT: i32 = 5;

/// Per-run state. GameWorld owns the lifetime: reset() at run start, tick() every frame.
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct RunState {
    #[init(val = 0.0)]
    elapsed_time: f64,
    #[init(val = 1)]
    level: i32,
    #[init(val = 0)]
    current_xp: i32,
    #[init(val = FIRST_XP_TO_NEXT)]
    xp_to_next: i32,
    #[init(val = 0)]
    honey_total: i32,
    #[init(val = 0)]
    gold_run: i32,
    #[init(val = 0)]
    pending_level_ups: i32,
    #[init(val = 0)]
    kill_count: i32,
}

#[godot_api]
impl RunState {
    #[func]
    pub fn reset(&mut self) {
        self.elapsed_time = 0.0;
        self.level = 1;
        self.current_xp = 0;
        self.xp_to_next = FIRST_XP_TO_NEXT;
        self.honey_total = 0;
        self.gold_run = 0;
        self.pending_level_ups = 0;
        self.kill_count = 0;
    }

    #[func]
    pub fn tick(&mut self, delta: f64) {
        self.elapsed_time += delta;
    }

    #[func]
    pub fn register_kill(&mut self) {
        self.kill_count += 1;
    }

    #[func]
    pub fn get_elapsed_time(&self) -> f64 {
        self.elapsed_time
    }

    #[func]
    pub fn get_level(&self) -> i32 {
        self.level
    }

    #[func]
    pub fn get_current_xp(&self) -> i32 {
        self.current_xp
    }

    #[func]
    pub fn get_xp_to_next(&self) -> i32 {
        self.xp_to_next
    }

    #[func]
    pub fn get_honey_total(&self) -> i32 {
        self.honey_total
    }

    #[func]
    pub fn get_gold_run(&self) -> i32 {
        self.gold_run
    }

    #[func]
    pub fn get_pending_level_ups(&self) -> i32 {
        self.pending_level_ups
    }

    #[func]
    pub fn get_kill_count(&self) -> i32 {
        self.kill_count
    }
}

impl RunState {
    /// Computed multipliers. Step 7 recomputes this from upgrades; for now the
    /// neutral values keep every weapon at its base numbers.
    pub fn stats(&self) -> Stats {
        Stats::default()
    }
}
