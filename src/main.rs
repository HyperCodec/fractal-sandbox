mod settings;

use bevy::prelude::*;

#[derive(Resource)]
struct FractalState {
    time: f32,
}

impl Default for FractalState {
    fn default() -> Self {
        Self { time: 0.0 }
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Fractal Sandbox".into(),
                    ..default()
                }),
                ..default()
            }),
            settings::settings_plugin,
        ))
        .init_resource::<FractalState>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, show_fractal)
        .run();
}

fn setup(
    mut commands: Commands,
) {
    commands.spawn((
        Camera2d::default(),
        Transform::default(),
    ));
}

fn show_fractal(
    settings: Res<settings::Settings>,
    mut state: ResMut<FractalState>,
    time: Res<Time>,
    mut gizmos: Gizmos,
) {
    let dt = time.delta_secs();
    state.time += dt * settings.spin_speed;
    render(&settings, 0, state.time, Vec2::ZERO, 0.0, settings.root_len, &mut gizmos);
}

fn render(
    settings: &settings::Settings,
    cur_depth: usize,
    time: f32,
    start: Vec2,
    start_angle: f32,
    length: f32,
    gizmos: &mut Gizmos,
) {
    if cur_depth > settings.depth {
        return;
    }

    let angle_step = (settings.arc_max - settings.arc_min) / (settings.num_branches as f32);
    for i in 0..settings.num_branches {
        let angle = start_angle + settings.arc_min + time + i as f32 * angle_step;
        let end = start + Vec2::from_angle(angle.rem_euclid(360.0).to_radians()) * length;

        gizmos.line(start.extend(0.0), end.extend(0.0), Color::WHITE);

        render(
            settings,
            cur_depth + 1,
            time,
            end,
            angle,
            length * settings.branch_size_factor,
            gizmos,
        );
    }
}