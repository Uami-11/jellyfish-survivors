use godot::classes::{AnimatedSprite2D, IAnimatedSprite2D, SpriteFrames};
use godot::prelude::*;

use crate::enemies::enemy_manager::{EnemyManager, KnockbackMode};

/// Half-width used when a projectile checks for contact. The lane is 1D, so
/// this is just a small tolerance around the moving x position.
const HIT_HALF_WIDTH: f32 = 4.0;

/// A projectile owns its movement and its hit list; the weapon only configures
/// it and adds it to the projectile layer.
#[derive(GodotClass)]
#[class(init, base=AnimatedSprite2D)]
pub struct Projectile {
    base: Base<AnimatedSprite2D>,

    manager: Option<Gd<EnemyManager>>,

    #[init(val = 0.0)]
    x: f32,

    #[init(val = 0.0)]
    world_y: f32,

    #[init(val = 1.0)]
    dir: f32,

    #[init(val = 0.0)]
    speed: f32,

    #[init(val = 0.0)]
    damage: f32,

    #[init(val = 0.0)]
    knockback: f32,

    #[init(val = 0)]
    pierce: i32,

    #[init(val = 0.0)]
    lifetime: f32,

    #[init(val = false)]
    dead: bool,

    hit_ids: Vec<i64>,
}

#[godot_api]
impl Projectile {
    #[allow(clippy::too_many_arguments)]
    pub fn setup(
        &mut self,
        manager: Gd<EnemyManager>,
        frames: Gd<SpriteFrames>,
        anim: StringName,
        anim_fps: f32,
        visual_scale: f32,
        world_position: Vector2,
        dir: f32,
        speed: f32,
        damage: f32,
        pierce: i32,
        lifetime: f32,
        knockback: f32,
    ) {
        let base_speed = frames.get_animation_speed(&anim);

        {
            let mut base = self.base_mut();
            base.set_sprite_frames(&frames);
            base.set_animation(&anim);
            base.set_centered(true);
            base.set_scale(Vector2::splat(visual_scale));
            base.set_flip_h(dir < 0.0);
            if anim_fps > 0.0 && base_speed > 0.0 {
                base.set_speed_scale(anim_fps / base_speed as f32);
            }
            base.play();
        }

        self.manager = Some(manager);
        self.x = world_position.x;
        self.world_y = world_position.y;
        self.dir = if dir < 0.0 { -1.0 } else { 1.0 };
        self.speed = speed;
        self.damage = damage;
        self.pierce = pierce.max(0);
        self.lifetime = lifetime;
        self.knockback = knockback;
        self.dead = false;
        self.hit_ids.clear();
    }
}

#[godot_api]
impl IAnimatedSprite2D for Projectile {
    fn ready(&mut self) {
        self.apply_transform();
    }

    fn process(&mut self, delta: f64) {
        if self.dead {
            return;
        }

        if self.lifetime > 0.0 {
            self.lifetime -= delta as f32;
            if self.lifetime <= 0.0 {
                self.despawn();
                return;
            }
        }

        let old_x = self.x;
        self.x += self.dir * self.speed * delta as f32;
        self.apply_transform();

        let Some(mut manager) = self.manager.clone() else {
            return;
        };

        // Sweep from the previous position so a fast projectile cannot tunnel
        // through an enemy between frames.
        let lo = old_x.min(self.x) - HIT_HALF_WIDTH;
        let hi = old_x.max(self.x) + HIT_HALF_WIDTH;
        let cap = (self.pierce + 1).max(1) as usize;

        let hits = manager.bind_mut().damage_in_range_unique(
            lo,
            hi,
            self.damage,
            KnockbackMode::Direction(self.dir),
            self.knockback,
            &mut self.hit_ids,
            cap,
        );

        if hits > 0 && self.hit_ids.len() >= cap {
            self.despawn();
        }
    }
}

impl Projectile {
    fn apply_transform(&mut self) {
        let position = Vector2::new(self.x.round(), self.world_y.round());
        self.base_mut().set_global_position(position);
    }

    fn despawn(&mut self) {
        self.dead = true;
        self.base_mut().queue_free();
    }
}
