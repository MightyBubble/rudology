use bevy_ecs::world::World;
use rudology_core::{Position, Renderable, WorldSpace};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadInstance {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneSnapshot {
    pub world_size: [f32; 2],
    pub clear_color: [f32; 4],
    pub quads: Vec<QuadInstance>,
}

pub fn snapshot_from_world(world: &mut World) -> SceneSnapshot {
    let world_size = world
        .get_resource::<WorldSpace>()
        .map(|space| [space.width, space.height])
        .unwrap_or([2400.0, 1400.0]);

    let mut query = world.query::<(&Position, &Renderable)>();
    let mut quads = Vec::new();

    for (position, renderable) in query.iter(world) {
        quads.push(QuadInstance {
            position: [position.x, position.y],
            size: renderable.size,
            color: renderable.color,
        });
    }

    SceneSnapshot {
        world_size,
        clear_color: [0.05, 0.06, 0.08, 1.0],
        quads,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rudology_core::{ActorSpec, SimulationApp};

    #[test]
    fn snapshot_includes_renderable_entities() {
        let mut app = SimulationApp::new();
        app.spawn_actor(ActorSpec {
            name: "box",
            position: [8.0, 12.0],
            velocity: [0.0, 0.0],
            size: [32.0, 16.0],
            color: [0.5, 0.25, 0.75, 1.0],
            team: 0,
            lane: 0,
            formation_index: 0,
        });

        let snapshot = snapshot_from_world(app.world_mut());
        assert_eq!(snapshot.quads.len(), 1);
    }
}
