use macroquad::prelude::*;
use rudology_render::{DrawCommand, SceneSnapshot};

pub fn default_window_conf(title: &str) -> Conf {
    Conf {
        window_title: title.to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

pub fn draw_scene(scene: &SceneSnapshot) {
    for command in &scene.commands {
        match command {
            DrawCommand::Rect {
                label,
                position,
                size,
                color,
            } => {
                let color = Color::new(color[0], color[1], color[2], color[3]);
                draw_rectangle(position[0], position[1], size[0], size[1], color);

                if let Some(label) = label {
                    draw_text(label, position[0], position[1] - 8.0, 20.0, WHITE);
                }
            }
        }
    }
}
