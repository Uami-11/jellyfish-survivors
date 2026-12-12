use godot::classes::{Node2D, PackedScene};
use godot::prelude::*;

use crate::core::autoload;
use crate::world::pickup::Pickup;
use crate::world::player::Player;

const BASE_RADIUS: f32 = 40.0;
const MERGE_DISTANCE: f32 = 6.0;
const COLLECT_DISTANCE: f32 = 6.0;
const MAX_PICKUPS: usize = 150;

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct PickupManager {
    base: Base<Node2D>,
    pickups: Vec<Gd<Pickup>>,

    #[export]
    player: OnEditor<Gd<Player>>,

    #[export]
    pickup_scene: OnEditor<Gd<PackedScene>>,
}

#[godot_api]
impl PickupManager {
    pub fn spawn_honey(&mut self, x: f32, value: i32) {
        if value <= 0 {
            return;
        }
        if let Some(index) = self.pickups.iter().position(|pickup| {
            let pickup = pickup.bind();
            pickup.is_idle() && (pickup.get_x() - x).abs() <= MERGE_DISTANCE
        }) {
            self.pickups[index].bind_mut().add_value(value);
            return;
        }

        if self.pickups.len() >= MAX_PICKUPS {
            if let Some(index) = self
                .pickups
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    let da = (a.bind().get_x() - x).abs();
                    let db = (b.bind().get_x() - x).abs();
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(index, _)| index)
            {
                let mut old_pickup = self.pickups.remove(index);
                let carried_value = old_pickup.bind().get_value();
                old_pickup.queue_free();
                self.spawn_honey(x, value.saturating_add(carried_value));
                return;
            }
        }

        let Some(node) = self.pickup_scene.instantiate() else {
            godot_error!("PickupManager: could not instantiate pickup scene");
            return;
        };
        let Ok(mut pickup) = node.try_cast::<Pickup>() else {
            godot_error!("PickupManager: pickup scene root must be Pickup");
            return;
        };
        pickup.bind_mut().setup(x, value);
        self.base_mut().add_child(&pickup);
        self.pickups.push(pickup);
    }
}

#[godot_api]
impl INode2D for PickupManager {
    fn ready(&mut self) {
        let events = autoload::events(&self.base());
        let instance_id = self.base().instance_id();
        events.signals().enemy_died().connect(move |x, data| {
            if let Ok(mut manager) = Gd::<PickupManager>::try_from_instance_id(instance_id) {
                manager.bind_mut().on_enemy_died(x, data);
            }
        });
    }

    fn process(&mut self, delta: f64) {
        let (player_x, dead, radius) = {
            let player = self.player.bind();
            let stats = autoload::run_state(&self.base()).bind().stats();
            (player.get_x(), player.is_dead(), BASE_RADIUS * stats.magnet)
        };
        if dead {
            return;
        }

        let mut collected = Vec::new();
        for pickup in &mut self.pickups {
            let (x, idle) = {
                let pickup = pickup.bind();
                (pickup.get_x(), pickup.is_idle())
            };
            if idle && (x - player_x).abs() <= radius {
                pickup.bind_mut().attract();
            }
            pickup.bind_mut().tick_attracted(delta as f32, player_x);
            if (pickup.bind().get_x() - player_x).abs() <= COLLECT_DISTANCE {
                collected.push(pickup.clone());
            }
        }

        for pickup in collected {
            let id = pickup.instance_id();
            if let Some(index) = self
                .pickups
                .iter()
                .position(|active| active.instance_id() == id)
            {
                let mut pickup = self.pickups.remove(index);
                let value = pickup.bind().get_value();
                autoload::events(&self.base())
                    .signals()
                    .honey_collected()
                    .emit(value as i64);
                pickup.queue_free();
            }
        }
    }
}

impl PickupManager {
    fn on_enemy_died(&mut self, x: f32, data: Gd<crate::data::enemy_data::EnemyData>) {
        self.spawn_honey(x, data.bind().honey_value);
    }
}
