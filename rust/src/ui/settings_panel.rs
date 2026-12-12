use godot::classes::{Button, Control, HSlider, IControl, Label, node::ProcessMode};
use godot::prelude::*;

use crate::core::autoload;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct SettingsPanel {
    base: Base<Control>,

    #[export]
    screen_shake_toggle: OnEditor<Gd<Button>>,
    #[export]
    music_slider: OnEditor<Gd<HSlider>>,
    #[export]
    sfx_slider: OnEditor<Gd<HSlider>>,
    #[export]
    music_value: OnEditor<Gd<Label>>,
    #[export]
    sfx_value: OnEditor<Gd<Label>>,
    #[export]
    back_button: OnEditor<Gd<Button>>,
}

#[godot_api]
impl SettingsPanel {
    pub fn is_open(&self) -> bool {
        self.base().is_visible()
    }

    #[signal]
    pub fn closed();
}

#[godot_api]
impl IControl for SettingsPanel {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.base_mut().set_visible(false);
        self.sync_from_settings();

        let instance_id = self.base().instance_id();
        self.screen_shake_toggle
            .signals()
            .pressed()
            .connect(move || {
                if let Ok(mut panel) = Gd::<SettingsPanel>::try_from_instance_id(instance_id) {
                    panel.bind_mut().toggle_shake();
                }
            });

        let instance_id = self.base().instance_id();
        self.music_slider
            .signals()
            .value_changed()
            .connect(move |value| {
                if let Ok(mut panel) = Gd::<SettingsPanel>::try_from_instance_id(instance_id) {
                    panel.bind_mut().set_music(value as f32);
                }
            });

        let instance_id = self.base().instance_id();
        self.sfx_slider
            .signals()
            .value_changed()
            .connect(move |value| {
                if let Ok(mut panel) = Gd::<SettingsPanel>::try_from_instance_id(instance_id) {
                    panel.bind_mut().set_sfx(value as f32);
                }
            });

        let instance_id = self.base().instance_id();
        self.back_button.signals().pressed().connect(move || {
            if let Ok(mut panel) = Gd::<SettingsPanel>::try_from_instance_id(instance_id) {
                panel.bind_mut().close();
            }
        });
    }
}

impl SettingsPanel {
    pub fn open(&mut self) {
        self.sync_from_settings();
        self.base_mut().set_visible(true);
        self.back_button.grab_focus();
    }

    pub fn close(&mut self) {
        self.hide();
        self.signals().closed().emit();
    }

    pub fn hide(&mut self) {
        self.base_mut().set_visible(false);
    }

    fn sync_from_settings(&mut self) {
        let settings = autoload::settings(&self.base());
        let settings = settings.bind();
        let shake = settings.is_screen_shake_enabled();
        let music = settings.get_music_volume();
        let sfx = settings.get_sfx_volume();
        drop(settings);

        self.set_shake_button(shake);
        self.music_slider.set_value(music as f64);
        self.sfx_slider.set_value(sfx as f64);
        self.update_labels(music, sfx);
    }

    fn set_shake(&mut self, enabled: bool) {
        autoload::settings(&self.base())
            .bind_mut()
            .set_screen_shake_enabled(enabled);
        self.set_shake_button(enabled);
    }

    fn toggle_shake(&mut self) {
        let enabled = !autoload::settings(&self.base())
            .bind()
            .is_screen_shake_enabled();
        self.set_shake(enabled);
    }

    fn set_shake_button(&mut self, enabled: bool) {
        self.screen_shake_toggle
            .set_text(if enabled { "ON" } else { "OFF" });
        self.screen_shake_toggle.set_modulate(if enabled {
            Color::from_rgb(0.35, 1.0, 0.35)
        } else {
            Color::from_rgb(1.0, 0.35, 0.35)
        });
    }

    fn set_music(&mut self, volume: f32) {
        autoload::settings(&self.base())
            .bind_mut()
            .set_music_volume(volume);
        self.update_labels(
            volume,
            autoload::settings(&self.base()).bind().get_sfx_volume(),
        );
    }

    fn set_sfx(&mut self, volume: f32) {
        autoload::settings(&self.base())
            .bind_mut()
            .set_sfx_volume(volume);
        self.update_labels(
            autoload::settings(&self.base()).bind().get_music_volume(),
            volume,
        );
    }

    fn update_labels(&mut self, music: f32, sfx: f32) {
        self.music_value
            .set_text(&format!("{}%", (music * 100.0).round() as i32));
        self.sfx_value
            .set_text(&format!("{}%", (sfx * 100.0).round() as i32));
    }
}
