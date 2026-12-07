use godot::classes::object::ConnectFlags;
use godot::classes::{Button, Control, IControl, Input, Label, node::ProcessMode};
use godot::global::randi_range;
use godot::prelude::*;

use crate::core::autoload;
use crate::core::stub_upgrades::{StubUpgrade, roll_stub_choices};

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
    card1_title: OnEditor<Gd<Label>>,
    #[export]
    card2_title: OnEditor<Gd<Label>>,
    #[export]
    card3_title: OnEditor<Gd<Label>>,
    #[export]
    card1_description: OnEditor<Gd<Label>>,
    #[export]
    card2_description: OnEditor<Gd<Label>>,
    #[export]
    card3_description: OnEditor<Gd<Label>>,
    #[export]
    countdown_label: OnEditor<Gd<Label>>,

    choices: [StubUpgrade; 3],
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
        events
            .signals()
            .level_up_pending()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect_other_mut(self, Self::on_level_up_pending);
        events
            .signals()
            .player_died()
            .connect_other(self, Self::on_player_died);

        self.card1_button
            .signals()
            .pressed()
            .connect_other(self, |screen| screen.pick(0));
        self.card2_button
            .signals()
            .pressed()
            .connect_other(self, |screen| screen.pick(1));
        self.card3_button
            .signals()
            .pressed()
            .connect_other(self, |screen| screen.pick(2));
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

        if self.auto_pick_timer <= 0.0 && self.lockout <= 0.0 {
            self.pick(randi_range(0, 2) as usize);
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
        self.choices = roll_stub_choices();
        self.lockout = 0.3;
        self.auto_pick_timer = 5.0;
        self.last_countdown_second = 5;
        self.set_countdown(5);
        let labels = [
            (&mut self.card1_title, &mut self.card1_description),
            (&mut self.card2_title, &mut self.card2_description),
            (&mut self.card3_title, &mut self.card3_description),
        ];
        for (choice, (title, description)) in self.choices.iter().zip(labels) {
            title.set_text(choice.title());
            description.set_text(choice.description());
        }
    }

    fn pick(&mut self, index: usize) {
        if !self.open || self.lockout > 0.0 || index >= self.choices.len() {
            return;
        }
        let choice = self.choices[index];
        autoload::events(&self.base())
            .signals()
            .upgrade_chosen()
            .emit(&choice.id());
        let mut state = autoload::run_state(&self.base());
        let (pending, running) = {
            let mut state = state.bind_mut();
            state.apply_stub_upgrade(choice);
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
