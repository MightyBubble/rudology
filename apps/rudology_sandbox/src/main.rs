use macroquad::prelude::*;
use rudology_core::{ActorSpec, SimulationApp};
use rudology_gameplay::{Health, install as install_gameplay, queue_damage};
use rudology_host_macroquad::{default_window_conf, draw_scene};
use rudology_render::snapshot_from_world;

fn window_conf() -> Conf {
    default_window_conf("Rudology Sandbox")
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = SimulationApp::new();
    app.configure(install_gameplay);

    let actor = app.spawn_actor(ActorSpec {
        name: "prototype-runner",
        position: [120.0, 160.0],
        velocity: [80.0, 24.0],
        size: [56.0, 56.0],
        color: [0.29, 0.56, 0.95, 1.0],
    });
    app.world_mut().entity_mut(actor).insert(Health::new(100));

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Space) {
            queue_damage(app.world_mut(), actor, 5);
        }

        let delta_seconds = get_frame_time().min(1.0 / 20.0);
        app.tick(delta_seconds);

        clear_background(Color::from_rgba(16, 18, 24, 255));

        let snapshot = snapshot_from_world(app.world_mut());
        draw_scene(&snapshot);

        let health = app
            .world()
            .get::<Health>(actor)
            .map_or(0, |value| value.current);

        draw_text("Rudology vertical slice", 24.0, 36.0, 32.0, WHITE);
        draw_text("Space: apply 5 damage", 24.0, 64.0, 24.0, LIGHTGRAY);
        draw_text("Esc: exit", 24.0, 88.0, 24.0, LIGHTGRAY);
        draw_text(&format!("Health: {health}"), 24.0, 124.0, 28.0, YELLOW);

        next_frame().await;
    }
}
