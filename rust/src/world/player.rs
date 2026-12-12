use godot::classes::{Input, Node2D, Sprite2D};
use godot::prelude::*;

use crate::core::autoload;

/// How long the player is invulnerable and flashing after a hit.
const IFRAME_DURATION: f32 = 0.5;

/// The player is a single point on the lane's x axis.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Player {
    base: Base<Node2D>,

    #[export]
    #[init(val = 220.0)]
    move_speed: f32,

    #[init(val = -1)]
    facing: i32,

    #[export]
    #[init(val = 100.0)]
    max_hp: f32,

    #[init(val = 100.0)]
    current_hp: f32,

    /// `max_hp * Stats.max_hp`, recomputed when the loadout changes.
    #[init(val = 100.0)]
    effective_max_hp: f32,

    #[export]
    #[init(val = 16.0)]
    pub half_width: f32,

    #[init(val = 0.0)]
    iframes: f32,

    #[init(val = false)]
    dead: bool,

    #[export]
    sprite: OnEditor<Gd<Sprite2D>>,
}

#[godot_api]
impl Player {
    #[func]
    pub fn get_x(&self) -> f32 {
        self.base().get_position().x
    }

    #[func]
    pub fn get_facing(&self) -> i32 {
        self.facing
    }

    #[func]
    pub fn get_hp(&self) -> f32 {
        self.current_hp
    }

    #[func]
    pub fn is_dead(&self) -> bool {
        self.dead
    }

    #[func]
    pub fn take_damage(&mut self, amount: f32) {
        if self.dead || self.iframes > 0.0 {
            return;
        }

        self.current_hp = (self.current_hp - amount).max(0.0);
        self.iframes = IFRAME_DURATION;

        let events = autoload::events(&self.base());
        events
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);

        if self.current_hp <= 0.0 {
            // Set this before emitting so a re-entrant hit can't emit twice.
            self.dead = true;
            events.signals().player_died().emit();
        }
    }

    /// Encounter rewards restore the player completely without reviving them.
    pub fn heal_full(&mut self) {
        if self.dead {
            return;
        }
        self.current_hp = self.effective_max_hp;
        self.iframes = 0.0;
        self.sprite.set_modulate(Color::WHITE);
        autoload::events(&self.base())
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);
    }
}

#[godot_api]
impl INode2D for Player {
    fn ready(&mut self) {
        self.effective_max_hp = self.max_hp;
        self.current_hp = self.effective_max_hp;
        self.apply_facing();

        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .loadout_changed()
            .connect(move || {
                if let Ok(mut player) = Gd::<Player>::try_from_instance_id(instance_id) {
                    player.bind_mut().on_loadout_changed();
                }
            });
    }

    fn process(&mut self, delta: f64) {
        // Copy stats once per frame; weapons and pickups read their own.
        let speed = autoload::run_state(&self.base()).bind().stats().speed;

        if !self.dead {
            let axis = Input::singleton().get_axis("move_left", "move_right");

            if axis > 0.0 {
                self.facing = 1;
            } else if axis < 0.0 {
                self.facing = -1;
            }

            if axis != 0.0 {
                let mut pos = self.base().get_position();
                pos.x += axis * self.move_speed * speed * delta as f32;
                self.base_mut().set_position(pos);
            }

            self.apply_facing();
        }

        self.tick_iframes(delta);
    }
}

impl Player {
    /// Max-HP passives raise the cap and heal by the increase, so a Max HP
    /// pick is never a dead card.
    fn on_loadout_changed(&mut self) {
        let stats = autoload::run_state(&self.base()).bind().stats();
        let new_max = self.max_hp * stats.max_hp;
        let difference = new_max - self.effective_max_hp;
        self.effective_max_hp = new_max;

        if !self.dead && difference != 0.0 {
            self.current_hp = (self.current_hp + difference).clamp(0.0, self.effective_max_hp);
        }
    }

    fn apply_facing(&mut self) {
        let flip = self.facing < 0;
        self.sprite.set_flip_h(flip);
    }

    fn tick_iframes(&mut self, delta: f64) {
        if self.iframes <= 0.0 {
            return;
        }

        self.iframes = (self.iframes - delta as f32).max(0.0);

        if self.iframes > 0.0 {
            let alpha = if ((self.iframes * 20.0) as i32) % 2 == 0 {
                0.35
            } else {
                1.0
            };
            self.sprite
                .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, alpha));
        } else {
            self.sprite.set_modulate(Color::WHITE);
        }
    }
}
