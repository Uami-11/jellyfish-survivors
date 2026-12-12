use godot::classes::{Button, Control, IControl, Os};
use godot::prelude::*;

use crate::core::autoload;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct MainMenu {
    base: Base<Control>,

    #[export]
    game_scene: OnEditor<Gd<PackedScene>>,
    #[export]
    play_button: OnEditor<Gd<Button>>,
    #[export]
    quit_button: OnEditor<Gd<Button>>,
}

#[godot_api]
impl IControl for MainMenu {
    fn ready(&mut self) {
        autoload::events(&self.base())
            .signals()
            .music_requested()
            .emit(&StringName::from("menu"), 0.5);

        let instance_id = self.base().instance_id();
        self.play_button.signals().pressed().connect(move || {
            if let Ok(mut menu) = Gd::<MainMenu>::try_from_instance_id(instance_id) {
                menu.bind_mut().on_play_pressed();
            }
        });
        let instance_id = self.base().instance_id();
        self.quit_button.signals().pressed().connect(move || {
            if let Ok(mut menu) = Gd::<MainMenu>::try_from_instance_id(instance_id) {
                menu.bind_mut().on_quit_pressed();
            }
        });

        let instance_id = self.base().instance_id();
        self.play_button.signals().mouse_entered().connect(move || {
            if let Ok(mut menu) = Gd::<MainMenu>::try_from_instance_id(instance_id) {
                menu.bind_mut().on_button_hover(true);
            }
        });
        let instance_id = self.base().instance_id();
        self.quit_button.signals().mouse_entered().connect(move || {
            if let Ok(mut menu) = Gd::<MainMenu>::try_from_instance_id(instance_id) {
                menu.bind_mut().on_button_hover(false);
            }
        });

        self.play_button.grab_focus();

        if Os::singleton().has_feature("web") {
            self.quit_button.set_visible(false);
        }
    }
}

impl MainMenu {
    fn on_play_pressed(&mut self) {
        self.base()
            .get_tree()
            .change_scene_to_packed(&*self.game_scene);
    }

    fn on_quit_pressed(&mut self) {
        self.base().get_tree().quit();
    }

    fn on_button_hover(&mut self, play: bool) {
        if play {
            self.play_button.grab_focus();
        } else {
            self.quit_button.grab_focus();
        }
    }
}
