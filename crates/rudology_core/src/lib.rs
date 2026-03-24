use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamId(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneId(pub u16);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormationIndex(pub u16);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

impl Velocity {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape2d {
    Rect,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Renderable {
    pub shape: Shape2d,
    pub size: [f32; 2],
    pub color: [f32; 4],
}

impl Renderable {
    pub const fn solid_rect(size: [f32; 2], color: [f32; 4]) -> Self {
        Self {
            shape: Shape2d::Rect,
            size,
            color,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct TickClock {
    pub tick: u64,
    pub delta_seconds: f32,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct WorldSpace {
    pub width: f32,
    pub height: f32,
}

impl Default for WorldSpace {
    fn default() -> Self {
        Self {
            width: 2400.0,
            height: 1400.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorSpec<'a> {
    pub name: &'a str,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub team: u8,
    pub lane: u16,
    pub formation_index: u16,
}

pub struct SimulationApp {
    world: World,
    schedule: Schedule,
}

impl Default for SimulationApp {
    fn default() -> Self {
        Self::new()
    }
}

impl SimulationApp {
    pub fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(TickClock::default());
        world.insert_resource(WorldSpace::default());

        let mut schedule = Schedule::default();
        schedule.add_systems(apply_velocity_system);

        Self { world, schedule }
    }

    pub fn configure<F>(&mut self, configure: F)
    where
        F: FnOnce(&mut World, &mut Schedule),
    {
        configure(&mut self.world, &mut self.schedule);
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn set_world_space(&mut self, width: f32, height: f32) {
        self.world.insert_resource(WorldSpace { width, height });
    }

    pub fn spawn_actor(&mut self, spec: ActorSpec<'_>) -> Entity {
        self.world
            .spawn((
                DisplayName(spec.name.to_owned()),
                TeamId(spec.team),
                LaneId(spec.lane),
                FormationIndex(spec.formation_index),
                Position::new(spec.position[0], spec.position[1]),
                Velocity::new(spec.velocity[0], spec.velocity[1]),
                Renderable::solid_rect(spec.size, spec.color),
            ))
            .id()
    }

    pub fn tick(&mut self, delta_seconds: f32) {
        let mut clock = self.world.resource_mut::<TickClock>();
        clock.tick += 1;
        clock.delta_seconds = delta_seconds.max(0.0);
        drop(clock);

        self.schedule.run(&mut self.world);
    }
}

fn apply_velocity_system(clock: Res<TickClock>, mut query: Query<(&mut Position, &Velocity)>) {
    let dt = clock.delta_seconds;
    for (mut position, velocity) in &mut query {
        position.x += velocity.x * dt;
        position.y += velocity.y * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_moves_entities_forward() {
        let mut app = SimulationApp::new();
        let entity = app.spawn_actor(ActorSpec {
            name: "runner",
            position: [0.0, 0.0],
            velocity: [4.0, 0.0],
            size: [16.0, 16.0],
            color: [1.0, 1.0, 1.0, 1.0],
            team: 0,
            lane: 0,
            formation_index: 0,
        });

        app.tick(0.5);

        let position = app.world.get::<Position>(entity).unwrap();
        assert_eq!(*position, Position::new(2.0, 0.0));
    }
}
