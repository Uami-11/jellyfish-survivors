use godot::classes::{Control, IControl, Label, ProgressBar};
use godot::prelude::*;

use crate::core::autoload;
use crate::ui::util::format_elapsed_time;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct Hud {
    base: Base<Control>,

    #[export]
    bar: OnEditor<Gd<ProgressBar>>,
    #[export]
    level_label: OnEditor<Gd<Label>>,
    #[export]
    kill_label: OnEditor<Gd<Label>>,
    #[export]
    timer_label: OnEditor<Gd<Label>>,

    last_xp: i32,
    last_max: i32,
    last_level: i32,
    last_kills: i32,
    last_second: i32,
}

#[godot_api]
impl IControl for Hud {
    fn process(&mut self, _delta: f64) {
        let state = autoload::run_state(&self.base());
        let state = state.bind();
        let xp = state.get_current_xp();
        let max = state.get_xp_to_next();
        let level = state.get_level();
        let kills = state.get_kill_count();
        let second = state.get_elapsed_time().floor() as i32;

        if xp != self.last_xp || max != self.last_max {
            self.bar.set_max(max as f64);
            self.bar.set_value(xp as f64);
            self.last_xp = xp;
            self.last_max = max;
        }
        if level != self.last_level {
            let text = format!("LV {level}");
            self.level_label.set_text(&text);
            self.last_level = level;
        }
        if kills != self.last_kills {
            let text = format!("KILLS {kills}");
            self.kill_label.set_text(&text);
            self.last_kills = kills;
        }
        if second != self.last_second {
            let text = format_elapsed_time(second as f64);
            self.timer_label.set_text(&text);
            self.last_second = second;
        }
    }
}
