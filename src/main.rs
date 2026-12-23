mod calc;
mod layout;

use calc::{calculate_pack, PackConfig};
use eframe::egui::{self, Color32};
use layout::{draw_visualizer, BoxShape, LayoutConfig, PackPattern};

const WARNING_AMBER: Color32 = Color32::from_rgb(255, 167, 38);

fn handle_cli_flags() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--version" | "-V"))
    {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return true;
    }

    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h"))
    {
        println!("Usage: pack-estimator [--help] [--version]");
        println!("Offline e-vehicle battery pack & motor estimator with 2D cell visualizer.");
        return true;
    }

    false
}

#[derive(Default)]
struct PackApp {
    pack: PackConfig,
    layout: LayoutConfig,
}

impl PackApp {
    fn show_inputs_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("inputs_panel")
            .resizable(true)
            .default_size(310.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.show_pack_controls(ui);
                    ui.separator();
                    self.show_controller_controls(ui);
                    ui.separator();
                    self.show_layout_controls(ui);
                });
            });
    }

    fn show_pack_controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Pack & Motor Inputs");

        ui.horizontal(|ui| {
            if ui.button("13S (48V)").clicked() {
                self.pack.series = 13;
            }
            if ui.button("14S (52V)").clicked() {
                self.pack.series = 14;
            }
            if ui.button("20S (72V)").clicked() {
                self.pack.series = 20;
            }
        });

        ui.separator();

        ui.add(egui::Slider::new(&mut self.pack.series, 1..=30).text("Series (S)"));
        ui.add(egui::Slider::new(&mut self.pack.parallel, 1..=16).text("Parallel (P)"));
        ui.add(
            egui::DragValue::new(&mut self.pack.cell_ah)
                .range(0.5..=20.0)
                .speed(0.1)
                .suffix(" Ah"),
        );
        ui.add(
            egui::DragValue::new(&mut self.pack.cell_nom_v)
                .range(2.0..=5.0)
                .speed(0.05)
                .suffix(" V nom"),
        );
        ui.add(
            egui::DragValue::new(&mut self.pack.cell_cont_a)
                .range(1.0..=100.0)
                .speed(0.5)
                .suffix(" A/cell"),
        );
        ui.add(egui::Slider::new(&mut self.pack.usable_ratio, 0.5..=1.0).text("Usable ratio"));
        ui.add(
            egui::DragValue::new(&mut self.pack.wh_per_km)
                .range(1.0..=500.0)
                .speed(1.0)
                .suffix(" Wh/km"),
        );
        ui.add(egui::Slider::new(&mut self.pack.sag_drop_pct, 0.0..=25.0).text("Sag %"));
    }

    fn show_controller_controls(&mut self, ui: &mut egui::Ui) {
        ui.label("Controller Limits");
        ui.add(
            egui::DragValue::new(&mut self.pack.controller_batt_a)
                .range(0.0..=500.0)
                .speed(1.0)
                .suffix(" A batt"),
        );
        ui.add(
            egui::DragValue::new(&mut self.pack.controller_phase_a)
                .range(0.0..=1000.0)
                .speed(5.0)
                .suffix(" A phase"),
        );
    }

    fn show_layout_controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Enclosure & Cell Fit");

        ui.horizontal(|ui| {
            if ui.button("18650 (18.3mm)").clicked() {
                self.layout.cell_diam_mm = 18.3;
            }
            if ui.button("21700 (21.2mm)").clicked() {
                self.layout.cell_diam_mm = 21.2;
            }
        });

        egui::ComboBox::from_label("Shape")
            .selected_text(format!("{:?}", self.layout.shape))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.layout.shape, BoxShape::Rectangle, "Rectangle");
                ui.selectable_value(
                    &mut self.layout.shape,
                    BoxShape::RoundedRect,
                    "Rounded Rect",
                );
                ui.selectable_value(&mut self.layout.shape, BoxShape::Capsule, "Capsule");
                ui.selectable_value(&mut self.layout.shape, BoxShape::LShape, "L-Shape");
                ui.selectable_value(&mut self.layout.shape, BoxShape::Triangle, "Triangle");
                ui.selectable_value(
                    &mut self.layout.shape,
                    BoxShape::RoundedTriangle,
                    "Rounded Triangle",
                );
            });

        match self.layout.shape {
            BoxShape::RoundedRect => {
                ui.add(
                    egui::DragValue::new(&mut self.layout.corner_radius_mm)
                        .range(0.0..=200.0)
                        .speed(0.5)
                        .suffix(" mm R"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_w_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm W"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_h_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm H"),
                );
            }
            BoxShape::LShape => {
                ui.add(
                    egui::DragValue::new(&mut self.layout.cutout_w_mm)
                        .range(0.0..=1000.0)
                        .speed(1.0)
                        .suffix(" mm cut W"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.cutout_h_mm)
                        .range(0.0..=1000.0)
                        .speed(1.0)
                        .suffix(" mm cut H"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_w_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm W"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_h_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm H"),
                );
            }
            BoxShape::Triangle => {
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_a_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm A (base)"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_b_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm B (right)"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_c_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm C (left)"),
                );
            }
            BoxShape::RoundedTriangle => {
                ui.add(
                    egui::DragValue::new(&mut self.layout.corner_radius_mm)
                        .range(0.0..=200.0)
                        .speed(0.5)
                        .suffix(" mm R"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_a_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm A (base)"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_b_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm B (right)"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.tri_side_c_mm)
                        .range(20.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm C (left)"),
                );
            }
            BoxShape::Rectangle | BoxShape::Capsule => {
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_w_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm W"),
                );
                ui.add(
                    egui::DragValue::new(&mut self.layout.box_h_mm)
                        .range(10.0..=2000.0)
                        .speed(2.0)
                        .suffix(" mm H"),
                );
            }
        }

        ui.add(
            egui::DragValue::new(&mut self.layout.cell_diam_mm)
                .range(5.0..=100.0)
                .speed(0.1)
                .suffix(" mm Ø"),
        );
        ui.add(
            egui::DragValue::new(&mut self.layout.gap_mm)
                .range(0.0..=20.0)
                .speed(0.1)
                .suffix(" mm gap"),
        );

        ui.horizontal(|ui| {
            ui.radio_value(&mut self.layout.pattern, PackPattern::Grid, "Grid");
            ui.radio_value(
                &mut self.layout.pattern,
                PackPattern::HexStaggered,
                "Hex Staggered",
            );
        });

        if matches!(
            self.layout.shape,
            BoxShape::Rectangle | BoxShape::RoundedRect | BoxShape::Capsule | BoxShape::LShape
        ) && ui.button("Swap W / H").clicked()
        {
            std::mem::swap(&mut self.layout.box_w_mm, &mut self.layout.box_h_mm);
        }

        ui.checkbox(
            &mut self.layout.show_wiring,
            "Show wiring (busbars & S-links)",
        );
        ui.add(
            egui::Slider::new(&mut self.layout.visualizer_height_px, 240.0..=1400.0)
                .text("Canvas height (px)"),
        );
    }

    fn show_main_panel(&mut self, ui: &mut egui::Ui, report: &calc::PackReport) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Estimates");

                ui.columns(3, |cols| {
                    cols[0].label(format!("Nominal: {:.1} V", report.nominal_v));
                    cols[0].label(format!(
                        "Full / Cut: {:.1} / {:.1} V",
                        report.full_v, report.cutoff_v
                    ));

                    cols[1].label(format!("Capacity: {:.1} Ah", report.capacity_ah));
                    cols[1].label(format!(
                        "Energy: {:.0} Wh ({:.0} usable)",
                        report.total_wh, report.usable_wh
                    ));

                    cols[2].label(format!("Est. Range: {:.1} km", report.est_range_km));
                    cols[2].label(format!(
                        "Sag Power: {:.2} kW (~{:.1} V)",
                        report.est_batt_kw, report.sag_v
                    ));
                });

                if report.over_cell_rating {
                    ui.colored_label(
                        WARNING_AMBER,
                        format!(
                            "Warning: controller batt limit ({:.0} A) exceeds 85% derated cell rating ({:.0} A).",
                            self.pack.controller_batt_a, report.safe_cell_pack_a
                        ),
                    );
                }

                ui.separator();
                ui.heading("Cell Layout Visualizer");
                draw_visualizer(
                    ui,
                    &mut self.layout,
                    report.total_cells,
                    usize::from(self.pack.parallel),
                );
            });
        });
    }
}

impl eframe::App for PackApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let report = calculate_pack(self.pack);

        self.show_inputs_panel(ui);
        self.show_main_panel(ui, &report);
    }
}

fn main() -> eframe::Result {
    if handle_cli_flags() {
        return Ok(());
    }

    eframe::run_native(
        "Pack Estimator",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(PackApp::default()))),
    )
}
