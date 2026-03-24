use bevy_ecs::world::World;
use rudology_core::{DisplayName, Position, Renderable, Shape2d};

#[derive(Debug, Clone, PartialEq)]
pub struct SceneSnapshot {
    pub commands: Vec<DrawCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    Rect {
        label: Option<String>,
        position: [f32; 2],
        size: [f32; 2],
        color: [f32; 4],
    },
}

pub fn snapshot_from_world(world: &mut World) -> SceneSnapshot {
    let mut query = world.query::<(Option<&DisplayName>, &Position, &Renderable)>();
    let mut commands = Vec::new();

    for (label, position, renderable) in query.iter(world) {
        match renderable.shape {
            Shape2d::Rect => commands.push(DrawCommand::Rect {
                label: label.map(|value| value.0.clone()),
                position: [position.x, position.y],
                size: renderable.size,
                color: renderable.color,
            }),
        }
    }

    SceneSnapshot { commands }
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
        });

        let snapshot = snapshot_from_world(app.world_mut());
        assert_eq!(snapshot.commands.len(), 1);
    }
}
