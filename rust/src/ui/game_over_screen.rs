use godot::classes::object::ConnectFlags;
use godot::classes::{Button, Control, Engine, IControl, Label, node::ProcessMode};
use godot::prelude::*;

use crate::core::autoload;
use crate::ui::util::format_elapsed_time;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct GameOverScreen {
    base: Base<Control>,

    #[export]
    time_label: OnEditor<Gd<Label>>,
    #[export]
    level_label: OnEditor<Gd<Label>>,
    #[export]
    kills_label: OnEditor<Gd<Label>>,
    #[export]
    retry_button: OnEditor<Gd<Button>>,
    #[export]
    menu_button: OnEditor<Gd<Button>>,

    waiting: bool,
    delay: f32,
    button_lockout: f32,
}

#[godot_api]
impl IControl for GameOverScreen {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.base_mut().set_visible(false);

        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .player_died()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move || {
                if let Ok(mut screen) = Gd::<GameOverScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().on_player_died();
                }
            });

        let instance_id = self.base().instance_id();
        self.retry_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<GameOverScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().on_retry_pressed();
            }
        });
        let instance_id = self.base().instance_id();
        self.menu_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<GameOverScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().on_menu_pressed();
            }
        });

        let instance_id = self.base().instance_id();
        self.retry_button
            .signals()
            .mouse_entered()
            .connect(move || {
                if let Ok(mut screen) = Gd::<GameOverScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().on_button_hover(true);
                }
            });
        let instance_id = self.base().instance_id();
        self.menu_button.signals().mouse_entered().connect(move || {
            if let Ok(mut screen) = Gd::<GameOverScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().on_button_hover(false);
            }
        });
    }

    fn process(&mut self, delta: f64) {
        let delta = delta as f32;

        if self.waiting {
            self.delay -= delta;
            if self.delay <= 0.0 {
                self.show_results();
            }
            return;
        }

        if !self.base().is_visible() {
            return;
        }

        if self.button_lockout > 0.0 {
            self.button_lockout = (self.button_lockout - delta).max(0.0);
            if self.button_lockout <= 0.0 {
                self.retry_button.set_disabled(false);
                self.menu_button.set_disabled(false);
                self.retry_button.grab_focus();
            }
        }
    }
}

impl GameOverScreen {
    fn on_player_died(&mut self) {
        if self.waiting || self.base().is_visible() {
            return;
        }
        self.waiting = true;
        self.delay = 1.0;
    }

    fn show_results(&mut self) {
        self.waiting = false;

        let state = autoload::run_state(&self.base());
        let state = state.bind();
        self.time_label.set_text(&format!(
            "TIME  {}",
            format_elapsed_time(state.get_elapsed_time())
        ));
        self.level_label
            .set_text(&format!("LEVEL  {}", state.get_level()));
        self.kills_label
            .set_text(&format!("KILLS  {}", state.get_kill_count()));

        self.retry_button.set_disabled(true);
        self.menu_button.set_disabled(true);
        self.button_lockout = 0.5;
        self.base_mut().set_visible(true);
        self.base().get_tree().set_pause(true);
    }

    fn unpause(&mut self) {
        self.base().get_tree().set_pause(false);
        Engine::singleton().set_time_scale(1.0);
    }

    fn on_retry_pressed(&mut self) {
        self.unpause();
        self.base().get_tree().reload_current_scene();
    }

    fn on_menu_pressed(&mut self) {
        self.unpause();
        self.base()
            .get_tree()
            .change_scene_to_file("res://scenes/main_menu.tscn");
    }

    fn on_button_hover(&mut self, retry: bool) {
        if self.button_lockout > 0.0 {
            return;
        }

        if retry {
            self.retry_button.grab_focus();
        } else {
            self.menu_button.grab_focus();
        }
    }
}
