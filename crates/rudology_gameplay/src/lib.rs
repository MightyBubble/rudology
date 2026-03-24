use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Health {
    pub const fn new(max: i32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageRequest {
    pub target: Entity,
    pub amount: i32,
}

#[derive(Resource, Debug, Default)]
pub struct DamageQueue(pub Vec<DamageRequest>);

pub fn install(world: &mut World, schedule: &mut Schedule) {
    if !world.contains_resource::<DamageQueue>() {
        world.insert_resource(DamageQueue::default());
    }

    schedule.add_systems(apply_damage_system);
}

pub fn queue_damage(world: &mut World, target: Entity, amount: i32) {
    world
        .resource_mut::<DamageQueue>()
        .0
        .push(DamageRequest { target, amount });
}

fn apply_damage_system(mut queue: ResMut<DamageQueue>, mut query: Query<&mut Health>) {
    let pending = std::mem::take(&mut queue.0);
    for request in pending {
        if let Ok(mut health) = query.get_mut(request.target) {
            health.current = (health.current - request.amount).max(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_damage_is_applied() {
        let mut world = World::new();
        let mut schedule = Schedule::default();

        install(&mut world, &mut schedule);

        let target = world.spawn(Health::new(10)).id();
        queue_damage(&mut world, target, 3);
        schedule.run(&mut world);

        let health = world.get::<Health>(target).unwrap();
        assert_eq!(health.current, 7);
    }
}
