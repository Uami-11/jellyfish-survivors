use godot::classes::object::ConnectFlags;
use godot::classes::{Button, Control, IControl, Input, Label, node::ProcessMode};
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

    choices: [StubUpgrade; 3],
    open: bool,
    lockout: f32,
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
        self.lockout = (self.lockout - delta as f32).max(0.0);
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
        self.base().get_tree().set_pause(true);
        self.roll();
    }

    fn roll(&mut self) {
        self.choices = roll_stub_choices();
        self.lockout = 0.3;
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
            self.open = false;
            self.base_mut().set_visible(false);
            self.base().get_tree().set_pause(false);
        }
    }
}
