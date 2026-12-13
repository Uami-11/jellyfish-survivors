use godot::classes::object::ConnectFlags;
use godot::classes::{
    AnimatedSprite2D, Area2D, CollisionShape2D, IArea2D, Input, RectangleShape2D,
};
use godot::prelude::*;

use crate::core::autoload;

const IFRAME_DURATION: f32 = 0.5;

#[derive(GodotClass)]
#[class(init, base=Area2D)]
pub struct Player {
    base: Base<Area2D>,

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

    #[init(val = 100.0)]
    effective_max_hp: f32,

    #[init(val = 1.0)]
    health_multiplier_applied: f32,

    #[export]
    #[init(val = 16.0)]
    pub half_width: f32,

    #[init(val = 0.0)]
    iframes: f32,

    #[init(val = false)]
    dead: bool,

    #[init(val = 5)]
    next_level_heal: i32,

    #[export]
    sprite: OnEditor<Gd<AnimatedSprite2D>>,

    #[export]
    hitbox: OnEditor<Gd<CollisionShape2D>>,

    #[export]
    #[init(val = 28.0)]
    health_bar_width: f32,

    #[export]
    #[init(val = 2.0)]
    health_bar_height: f32,

    #[export]
    #[init(val = -24.0)]
    health_bar_y: f32,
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
        self.base_mut().queue_redraw();

        let events = autoload::events(&self.base());
        events
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);

        if self.current_hp <= 0.0 {
            self.dead = true;
            events.signals().player_died().emit();
        }
    }

    pub fn heal_full(&mut self) {
        if self.dead {
            return;
        }
        self.current_hp = self.effective_max_hp;
        self.iframes = 0.0;
        self.sprite.set_modulate(Color::WHITE);
        self.base_mut().queue_redraw();
        autoload::events(&self.base())
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);
    }

    pub fn heal_max_hp_fraction(&mut self, fraction: f32) {
        if self.dead {
            return;
        }
        let fraction = fraction.clamp(0.0, 1.0);
        if fraction <= 0.0 {
            return;
        }
        self.current_hp =
            (self.current_hp + self.effective_max_hp * fraction).min(self.effective_max_hp);
        self.iframes = 0.0;
        self.sprite.set_modulate(Color::WHITE);
        self.base_mut().queue_redraw();
        autoload::events(&self.base())
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);
    }
}

#[godot_api]
impl IArea2D for Player {
    fn ready(&mut self) {
        self.effective_max_hp = self.max_hp;
        self.current_hp = self.effective_max_hp;
        self.update_hitbox_width();
        self.apply_facing();
        self.set_animation("idle");
        self.sprite.play();
        self.base_mut().queue_redraw();

        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .loadout_changed()
            .connect(move || {
                if let Ok(mut player) = Gd::<Player>::try_from_instance_id(instance_id) {
                    player.bind_mut().on_loadout_changed();
                }
            });

        let instance_id = self.base().instance_id();
        autoload::events(&self.base())
            .signals()
            .level_up_pending()
            .builder()
            .flags(ConnectFlags::DEFERRED)
            .connect(move || {
                if let Ok(mut player) = Gd::<Player>::try_from_instance_id(instance_id) {
                    player.bind_mut().on_level_up_pending();
                }
            });
    }

    fn draw(&mut self) {
        let width = self.health_bar_width.max(1.0);
        let height = self.health_bar_height.max(1.0);
        let ratio = (self.current_hp / self.effective_max_hp.max(0.001)).clamp(0.0, 1.0);
        let x = -width * 0.5;
        let y = self.health_bar_y;

        self.base_mut().draw_rect(
            Rect2::new(Vector2::new(x, y), Vector2::new(width, height)),
            Color::from_rgba(0.05, 0.08, 0.05, 0.95),
        );
        if ratio > 0.0 {
            self.base_mut().draw_rect(
                Rect2::new(Vector2::new(x, y), Vector2::new(width * ratio, height)),
                Color::from_rgba(0.15, 0.9, 0.25, 1.0),
            );
        }
    }

    fn process(&mut self, delta: f64) {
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
                self.set_animation("walk");
            } else {
                self.set_animation("idle");
            }

            self.apply_facing();
        } else {
            self.set_animation("idle");
        }

        self.tick_iframes(delta);
        self.sync_health_scaling();
    }
}

impl Player {
    fn on_level_up_pending(&mut self) {
        let level = autoload::run_state(&self.base()).bind().get_level();
        while level >= self.next_level_heal {
            self.heal_current_hp_fraction(0.5);
            self.next_level_heal += 5;
        }
        self.heal_current_hp_fraction(0.2);
    }

    fn heal_current_hp_fraction(&mut self, fraction: f32) {
        if self.dead || self.current_hp <= 0.0 {
            return;
        }

        self.current_hp =
            (self.current_hp + self.current_hp * fraction.max(0.0)).min(self.effective_max_hp);
        self.iframes = 0.0;
        self.sprite.set_modulate(Color::WHITE);
        self.base_mut().queue_redraw();
        autoload::events(&self.base())
            .signals()
            .player_hurt()
            .emit(self.current_hp, self.effective_max_hp);
    }

    fn update_hitbox_width(&mut self) {
        let Some(shape) = self.hitbox.get_shape() else {
            godot_error!("Player: hitbox has no shape; using half_width fallback");
            return;
        };

        let Ok(rectangle) = shape.try_cast::<RectangleShape2D>() else {
            godot_error!("Player: hitbox must use a RectangleShape2D; using half_width fallback");
            return;
        };

        let scale = self.hitbox.get_global_transform().scale().x.abs();
        self.half_width = rectangle.get_size().x * scale * 0.5;
    }

    fn set_animation(&mut self, name: &str) {
        let animation = StringName::from(name);
        if self.sprite.get_animation() != animation {
            self.sprite.set_animation(&animation);
            self.sprite.play();
        } else if !self.sprite.is_playing() {
            self.sprite.play();
        }
    }

    fn on_loadout_changed(&mut self) {
        let new_max = self.scaled_max_hp();
        let difference = new_max - self.effective_max_hp;
        self.effective_max_hp = new_max;

        if !self.dead && difference != 0.0 {
            self.current_hp = (self.current_hp + difference).clamp(0.0, self.effective_max_hp);
            self.base_mut().queue_redraw();
        }
    }

    fn scaled_max_hp(&self) -> f32 {
        let state = autoload::run_state(&self.base());
        let state = state.bind();
        self.max_hp * state.stats().max_hp * state.health_multiplier()
    }

    fn sync_health_scaling(&mut self) {
        if self.dead {
            return;
        }

        let multiplier = autoload::run_state(&self.base()).bind().health_multiplier();
        let applied = self.health_multiplier_applied;
        if multiplier == applied {
            return;
        }

        self.health_multiplier_applied = multiplier;
        self.effective_max_hp = self.scaled_max_hp();

        if multiplier > applied {
            let factor = multiplier / applied;
            self.current_hp = (self.current_hp * factor).min(self.effective_max_hp);
            godot_print!(
                "Player: health scaling {}x -> {:.0}/{:.0}",
                multiplier,
                self.current_hp,
                self.effective_max_hp
            );
        } else {
            self.current_hp = self.current_hp.min(self.effective_max_hp);
        }

        self.base_mut().queue_redraw();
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
