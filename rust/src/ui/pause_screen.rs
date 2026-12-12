use godot::classes::{Button, Control, IControl, Input, node::ProcessMode};
use godot::prelude::*;

use crate::ui::settings_panel::SettingsPanel;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct PauseScreen {
    base: Base<Control>,

    #[export]
    resume_button: OnEditor<Gd<Button>>,
    #[export]
    settings_button: OnEditor<Gd<Button>>,
    #[export]
    menu_button: OnEditor<Gd<Button>>,
    #[export]
    settings_panel: OnEditor<Gd<SettingsPanel>>,

    open: bool,
}

#[godot_api]
impl IControl for PauseScreen {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.base_mut().set_visible(false);

        let instance_id = self.base().instance_id();
        self.resume_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().close();
            }
        });
        let instance_id = self.base().instance_id();
        self.settings_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().open_settings();
            }
        });
        let instance_id = self.base().instance_id();
        self.menu_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().go_to_menu();
            }
        });

        let instance_id = self.base().instance_id();
        self.resume_button
            .signals()
            .mouse_entered()
            .connect(move || {
                if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().resume_button.grab_focus();
                }
            });
        let instance_id = self.base().instance_id();
        self.settings_button
            .signals()
            .mouse_entered()
            .connect(move || {
                if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().settings_button.grab_focus();
                }
            });
        let instance_id = self.base().instance_id();
        self.menu_button.signals().mouse_entered().connect(move || {
            if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().menu_button.grab_focus();
            }
        });

        let instance_id = self.base().instance_id();
        self.settings_panel.signals().closed().connect(move || {
            if let Ok(mut screen) = Gd::<PauseScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().settings_closed();
            }
        });
    }

    fn process(&mut self, _delta: f64) {
        if !crate::core::autoload::run_state(&self.base())
            .bind()
            .is_running()
        {
            return;
        }
        if Input::singleton().is_action_just_pressed("pause") {
            if self.settings_panel.bind().is_open() {
                self.settings_panel.bind_mut().hide();
                self.settings_closed();
            } else if self.open {
                self.close();
            } else {
                self.open();
            }
        }
    }
}

impl PauseScreen {
    fn open(&mut self) {
        self.open = true;
        self.base_mut().set_visible(true);
        self.base().get_tree().set_pause(true);
        self.resume_button.grab_focus();
    }

    fn close(&mut self) {
        self.open = false;
        self.settings_panel.bind_mut().hide();
        self.base_mut().set_visible(false);
        self.base().get_tree().set_pause(false);
    }

    fn open_settings(&mut self) {
        self.settings_panel.bind_mut().open();
    }

    fn settings_closed(&mut self) {
        self.resume_button.grab_focus();
    }

    fn go_to_menu(&mut self) {
        self.base().get_tree().set_pause(false);
        self.base()
            .get_tree()
            .change_scene_to_file("res://scenes/main_menu.tscn");
    }
}
