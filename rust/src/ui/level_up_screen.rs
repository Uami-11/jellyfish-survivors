use godot::classes::object::ConnectFlags;
use godot::classes::{Button, Control, IControl, Input, Label, TextureRect, node::ProcessMode};
use godot::global::randi_range;
use godot::prelude::*;

use crate::core::autoload;
use crate::core::upgrade_pool::Choice;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct LevelUpScreen {
    base: Base<Control>,

    #[export]
    card1_button: OnEditor<Gd<Button>>,
    #[export]
    card2_button: OnEditor<Gd<Button>>,
    #[export]
    card3_button: OnEditor<Gd<Button>>,
    #[export]
    card1_icon: OnEditor<Gd<TextureRect>>,
    #[export]
    card2_icon: OnEditor<Gd<TextureRect>>,
    #[export]
    card3_icon: OnEditor<Gd<TextureRect>>,
    #[export]
    card1_title: OnEditor<Gd<Label>>,
    #[export]
    card2_title: OnEditor<Gd<Label>>,
    #[export]
    card3_title: OnEditor<Gd<Label>>,
    #[export]
    card1_subtitle: OnEditor<Gd<Label>>,
    #[export]
    card2_subtitle: OnEditor<Gd<Label>>,
    #[export]
    card3_subtitle: OnEditor<Gd<Label>>,
    #[export]
    card1_description: OnEditor<Gd<Label>>,
    #[export]
    card2_description: OnEditor<Gd<Label>>,
    #[export]
    card3_description: OnEditor<Gd<Label>>,
    #[export]
    countdown_label: OnEditor<Gd<Label>>,

    choices: Vec<Choice>,
    open: bool,
    lockout: f32,
    auto_pick_timer: f32,
    last_countdown_second: i32,
}

#[godot_api]
impl IControl for LevelUpScreen {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.base_mut().set_visible(false);
        let events = autoload::events(&self.base());
        let instance_id = self.base().instance_id();
        events
            .signals()
            .level_up_pending()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move || {
                if let Ok(mut screen) = Gd::<LevelUpScreen>::try_from_instance_id(instance_id) {
                    screen.bind_mut().on_level_up_pending();
                }
            });
        let instance_id = self.base().instance_id();
        events.signals().player_died().connect(move || {
            if let Ok(mut screen) = Gd::<LevelUpScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().on_player_died();
            }
        });

        let instance_id = self.base().instance_id();
        self.card1_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<LevelUpScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().pick(0);
            }
        });
        let instance_id = self.base().instance_id();
        self.card2_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<LevelUpScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().pick(1);
            }
        });
        let instance_id = self.base().instance_id();
        self.card3_button.signals().pressed().connect(move || {
            if let Ok(mut screen) = Gd::<LevelUpScreen>::try_from_instance_id(instance_id) {
                screen.bind_mut().pick(2);
            }
        });
    }

    fn process(&mut self, delta: f64) {
        if !self.open {
            return;
        }

        if !autoload::run_state(&self.base()).bind().is_running() {
            self.close();
            return;
        }

        self.lockout = (self.lockout - delta as f32).max(0.0);
        self.auto_pick_timer = (self.auto_pick_timer - delta as f32).max(0.0);

        let countdown_second = self.auto_pick_timer.ceil() as i32;
        if countdown_second != self.last_countdown_second {
            self.last_countdown_second = countdown_second;
            self.set_countdown(countdown_second);
        }

        if self.auto_pick_timer <= 0.0 && self.lockout <= 0.0 && !self.choices.is_empty() {
            let index = randi_range(0, self.choices.len() as i64 - 1) as usize;
            self.pick(index);
            return;
        }

        if self.lockout > 0.0 {
            return;
        }

        let input = Input::singleton();
        if input.is_action_just_pressed("pick_1") {
            self.pick(0);
        } else if input.is_action_just_pressed("pick_2") {
            self.pick(1);
        } else if input.is_action_just_pressed("pick_3") {
            self.pick(2);
        }
    }
}

impl LevelUpScreen {
    fn on_level_up_pending(&mut self) {
        if self.open || !autoload::run_state(&self.base()).bind().is_running() {
            return;
        }
        self.open = true;
        self.base_mut().set_visible(true);
        self.roll();
    }

    fn roll(&mut self) {
        // The pool builds every card before returning, so no RunState borrow is
        // alive when the UI is touched below.
        let choices = autoload::upgrade_pool(&self.base()).bind().roll();
        if choices.is_empty() {
            godot_error!("LevelUpScreen: upgrade pool rolled no choices");
            self.close();
            return;
        }

        let ids: Vec<String> = choices
            .iter()
            .map(|choice| format!("{} ({:?})", choice.id, choice.kind))
            .collect();
        godot_print!("upgrade roll: {}", ids.join(" | "));

        self.choices = choices;
        self.lockout = 0.3;
        self.auto_pick_timer = 5.0;
        self.last_countdown_second = 5;
        self.set_countdown(5);

        for index in 0..3 {
            if index < self.choices.len() {
                self.set_card(index);
            } else {
                self.clear_card(index);
            }
        }
    }

    fn set_card(&mut self, index: usize) {
        let Some(choice) = self.choices.get(index).cloned() else {
            return;
        };

        let (icon, title, subtitle, description) = self.card_widgets(index);
        icon.set_texture(choice.icon.as_ref());
        title.set_text(choice.title.as_str());
        subtitle.set_text(choice.subtitle.as_str());
        description.set_text(choice.description.as_str());

        let color = if choice.is_new {
            Color::from_rgb(1.0, 0.85, 0.25)
        } else {
            Color::WHITE
        };
        icon.set_modulate(Color::WHITE);
        title.set_modulate(color);
        subtitle.set_modulate(color);
    }

    fn clear_card(&mut self, index: usize) {
        let (icon, title, subtitle, description) = self.card_widgets(index);
        icon.set_texture(Gd::null_arg());
        icon.set_modulate(Color::WHITE);
        title.set_text("");
        title.set_modulate(Color::WHITE);
        subtitle.set_text("");
        subtitle.set_modulate(Color::WHITE);
        description.set_text("");
    }

    fn card_widgets(
        &mut self,
        index: usize,
    ) -> (
        &mut Gd<TextureRect>,
        &mut Gd<Label>,
        &mut Gd<Label>,
        &mut Gd<Label>,
    ) {
        match index {
            0 => (
                &mut self.card1_icon,
                &mut self.card1_title,
                &mut self.card1_subtitle,
                &mut self.card1_description,
            ),
            1 => (
                &mut self.card2_icon,
                &mut self.card2_title,
                &mut self.card2_subtitle,
                &mut self.card2_description,
            ),
            _ => (
                &mut self.card3_icon,
                &mut self.card3_title,
                &mut self.card3_subtitle,
                &mut self.card3_description,
            ),
        }
    }

    fn pick(&mut self, index: usize) {
        if !self.open || self.lockout > 0.0 || index >= self.choices.len() {
            return;
        }

        let choice = self.choices[index].clone();

        // apply_choice mutates RunState and recomputes Stats without emitting.
        autoload::upgrade_pool(&self.base())
            .bind_mut()
            .apply_choice(&choice);

        // All state changes are done and borrows dropped, so the sync listeners
        // can safely read RunState.
        let events = autoload::events(&self.base());
        let id = StringName::from(choice.id.as_str());
        events.signals().upgrade_chosen().emit(&id);
        events.signals().loadout_changed().emit();

        let mut state = autoload::run_state(&self.base());
        let (pending, running) = {
            let mut state = state.bind_mut();
            state.consume_level_up();
            (state.get_pending_level_ups(), state.is_running())
        };

        if pending > 0 && running {
            self.roll();
        } else {
            self.close();
        }
    }

    fn on_player_died(&mut self) {
        self.close();
    }

    fn close(&mut self) {
        self.open = false;
        self.choices.clear();
        self.lockout = 0.0;
        self.auto_pick_timer = 0.0;
        self.last_countdown_second = 0;
        self.base_mut().set_visible(false);
        self.set_countdown(0);
    }

    fn set_countdown(&mut self, seconds: i32) {
        let text = if seconds > 0 {
            format!("Randomly selecting in {seconds}...")
        } else {
            String::new()
        };
        self.countdown_label.set_text(&text);
    }
}
