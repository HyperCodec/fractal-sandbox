use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

#[derive(Resource)]
pub struct Settings {
    pub depth: usize,
    pub arc_min: f32,
    pub arc_max: f32,
    pub num_branches: usize,
    pub root_len: f32,
    pub branch_size_factor: f32,
    pub spin_speed: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            depth: 4,
            arc_min: 0.0,
            arc_max: 360.0,
            num_branches: 3,
            root_len: 100.0,
            branch_size_factor: 0.7,
            spin_speed: 1.0,
        }
    }
}

pub fn settings_plugin(app: &mut App) {
    app
        .add_plugins(EguiPlugin::default())
        .init_resource::<Settings>()
        .add_systems(EguiPrimaryContextPass, handle_ui);
}

fn handle_ui(
    mut settings: ResMut<Settings>,
    mut contexts: EguiContexts,
) -> Result {
    egui::Window::new("Fractal Settings").show(contexts.ctx_mut()?, |ui| {
        ui.label("Depth");
        ui.add(egui::DragValue::new(&mut settings.depth).range(1..=usize::MAX));
        ui.label("Arc Min");
        ui.add(egui::Slider::new(&mut settings.arc_min, 0.0..=360.0));
        ui.label("Arc Max");
        ui.add(egui::Slider::new(&mut settings.arc_max, 0.0..=360.0));
        ui.label("Number of Branches");
        ui.add(egui::DragValue::new(&mut settings.num_branches).range(1..=usize::MAX));
        ui.label("Root Length");
        ui.add(egui::DragValue::new(&mut settings.root_len));
        ui.label("Branch Size Factor");
        ui.add(egui::Slider::new(&mut settings.branch_size_factor, 1e-10..=1.0));
        ui.label("Spin Speed");
        ui.add(egui::DragValue::new(&mut settings.spin_speed).speed(0.1));
    });

    Ok(())
}