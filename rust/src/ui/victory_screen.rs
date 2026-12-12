use godot::classes::object::ConnectFlags;
use godot::classes::{Button, Control, IControl, Label, TextureRect, node::ProcessMode};
use godot::prelude::*;

use crate::core::autoload;
use crate::ui::util::format_elapsed_time;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct VictoryScreen {
    base: Base<Control>,

    #[export]
    boss_sprite: OnEditor<Gd<TextureRect>>,
    #[export]
    message_label: OnEditor<Gd<Label>>,
    #[export]
    time_label: OnEditor<Gd<Label>>,
    #[export]
    level_label: OnEditor<Gd<Label>>,
    #[export]
    kills_label: OnEditor<Gd<Label>>,
    #[export]
    endless_button: OnEditor<Gd<Button>>,
    #[export]
    menu_button: OnEditor<Gd<Button>>,
}

#[godot_api]
impl IControl for VictoryScreen {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.base_mut().set_visible(false);

        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .run_won()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move || {
                if let Ok(mut screen) = Gd::<VictoryScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().show_victory();
                }
            });

        let instance_id = self.base().instance_id();
        self.endless_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<VictoryScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().start_endless_mode();
            }
        });

        let instance_id = self.base().instance_id();
        self.menu_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<VictoryScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().go_to_menu();
            }
        });

        let instance_id = self.base().instance_id();
        self.endless_button
            .signals()
            .mouse_entered()
            .connect(move || {
                if let Ok(mut screen) = Gd::<VictoryScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().endless_button.grab_focus();
                }
            });

        let instance_id = self.base().instance_id();
        self.menu_button.signals().mouse_entered().connect(move || {
            if let Ok(mut screen) = Gd::<VictoryScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().menu_button.grab_focus();
            }
        });
    }
}

impl VictoryScreen {
    fn show_victory(&mut self) {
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

        self.endless_button.set_disabled(false);
        self.menu_button.set_disabled(false);
        self.base_mut().set_visible(true);
        self.endless_button.grab_focus();
        self.base().get_tree().set_pause(true);
    }

    fn start_endless_mode(&mut self) {
        autoload::events(&self.base())
            .signals()
            .endless_mode_started()
            .emit();
        self.base().get_tree().set_pause(false);
        self.base_mut().set_visible(false);
    }

    fn go_to_menu(&mut self) {
        self.base().get_tree().set_pause(false);
        self.base()
            .get_tree()
            .change_scene_to_file("res://scenes/main_menu.tscn");
    }
}
