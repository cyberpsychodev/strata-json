#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui::*;
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
use strata_json::{load, profile};

const MINT: Color32 = Color32::from_rgb(102, 240, 193);
const DIM: Color32 = Color32::from_rgb(160, 178, 201);
const DARK: Color32 = Color32::from_rgb(12, 17, 24);
const CARD: Color32 = Color32::from_rgb(21, 30, 42);
const AMBER: Color32 = Color32::from_rgb(255, 192, 110);

struct App {
    report: Value,
    source: String,
    search: String,
    mode: usize,
    ascending: bool,
    paste: bool,
    input: String,
    status: String,
}
fn demo() -> Value {
    let mut rows = Vec::new();
    for i in 0..1200 {
        let mut row = json!({"active":i%2==0,"channel":"web","event_id":i,"latency_ms":114,"model":"atlas","tokens":128});
        if i % 10 == 0 {
            row["channel"] = Value::Null;
        }
        if i % 23 == 0 {
            row["latency_ms"] = json!("timeout");
        }
        if i % 5 != 0 {
            row["campaign"] = json!("spring")
        }
        if i % 4 != 0 {
            row["score"] = if i % 7 == 0 { Value::Null } else { json!(0.94) }
        }
        rows.push(row)
    }
    profile(&Value::Array(rows).to_string()).unwrap()
}
impl Default for App {
    fn default() -> Self {
        Self {
            report: demo(),
            source: "inference_events.json   /   Example dataset".into(),
            search: String::new(),
            mode: 0,
            ascending: false,
            paste: false,
            input: String::new(),
            status: String::new(),
        }
    }
}
fn num(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}
fn mixed(f: &Value) -> bool {
    f["types"].as_array().is_some_and(|a| a.len() > 1)
}
fn button(ui: &mut Ui, text: &str, primary: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(text)
                .size(14.)
                .color(if primary { DARK } else { Color32::WHITE })
                .strong(),
        )
        .fill(if primary { MINT } else { CARD })
        .corner_radius(7)
        .min_size(vec2(100., 36.)),
    )
    .clicked()
}
fn paint_text(ui: &Ui, pos: Pos2, s: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(pos, Align2::LEFT_CENTER, s, FontId::proportional(size), c);
}
impl App {
    fn replace(&mut self, r: Result<Value, String>, name: String) {
        match r {
            Ok(data) => {
                self.report = data;
                self.source = name;
                self.search.clear();
                self.mode = 0;
                self.status.clear();
                self.paste = false;
                self.input.clear()
            }
            Err(e) => self.status = format!("Import failed: {e}"),
        }
    }
    fn open(&mut self, p: PathBuf) {
        self.replace(
            load(&p),
            p.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        )
    }
    fn export(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("strata-report.json")
            .save_file()
        {
            self.status = match fs::write(&path, serde_json::to_vec_pretty(&self.report).unwrap()) {
                Ok(()) => format!("Saved {}", path.display()),
                Err(e) => format!("Export failed: {e}"),
            };
        }
    }
    fn summary(&self, ui: &mut Ui) {
        let rows = num(&self.report["records"]);
        let fields = self.report["fields"].as_array().unwrap();
        let filled = fields.iter().map(|f| num(&f["filled"])).sum::<u64>() as f64
            / (rows * fields.len() as u64) as f64;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 136.), Sense::hover());
        let p = ui.painter_at(r);
        p.rect_filled(r, 12, Color32::from_rgb(18, 36, 44));
        let center = r.left_center() + vec2(73., 0.);
        p.circle_stroke(center, 46., Stroke::new(7_f32, Color32::from_gray(65)));
        let points = (0..=128)
            .map(|i| {
                center
                    + Vec2::angled(std::f32::consts::TAU * (filled as f32 * i as f32 / 128. - 0.25))
                        * 46.
            })
            .collect();
        p.add(Shape::line(points, Stroke::new(7_f32, MINT)));
        p.text(
            center - vec2(0., 7.),
            Align2::CENTER_CENTER,
            format!("{:.1}%", filled * 100.),
            FontId::proportional(21.),
            Color32::WHITE,
        );
        p.text(
            center + vec2(0., 14.),
            Align2::CENTER_CENTER,
            "FILLED",
            FontId::monospace(11.),
            DIM,
        );
        let dx = (r.width() * 0.19).min(185.);
        for (i, (label, n)) in [
            ("RECORDS", rows as usize),
            ("FIELDS", fields.len()),
            ("MIXED TYPES", fields.iter().filter(|v| mixed(v)).count()),
        ]
        .into_iter()
        .enumerate()
        {
            let pos = r.left_center() + vec2(160. + dx * i as f32, -20.);
            paint_text(ui, pos, label, 12., DIM);
            paint_text(
                ui,
                pos + vec2(0., 32.),
                n,
                29.,
                if i == 2 { AMBER } else { Color32::WHITE },
            )
        }
        let width = r.width() - 270. - 2. * dx;
        for i in 0..27 {
            let j = i as f32;
            let pts = (0..=120)
                .map(|x| {
                    let t = x as f32 / 120.;
                    pos2(
                        r.right() - width * (1. - t),
                        r.bottom() + 8. - t * 78. + (t * 10. + j * 0.084).sin() * 24. - j * 1.6,
                    )
                })
                .collect();
            p.add(Shape::line(
                pts,
                Stroke::new(1_f32, Color32::from_rgba_unmultiplied(90, 240, 190, 100)),
            ));
        }
    }
    fn table(&mut self, ui: &mut Ui) {
        let rows = num(&self.report["records"]);
        let mut fields: Vec<_> = self.report["fields"].as_array().unwrap().iter().collect();
        let total = fields.len();
        let q = self.search.to_lowercase();
        fields.retain(|f| {
            f["name"].as_str().unwrap().to_lowercase().contains(&q)
                && match self.mode {
                    1 => num(&f["filled"]) < rows,
                    2 => mixed(f),
                    _ => true,
                }
        });
        if self.ascending {
            fields.sort_by_key(|f| num(&f["filled"]))
        }
        ui.horizontal(|ui| {
            ui.heading(RichText::new("Field explorer").color(Color32::WHITE));
            ui.label(RichText::new(format!("{} / {}", fields.len(), total)).color(DIM));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    TextEdit::singleline(&mut self.search)
                        .hint_text("Search fields...")
                        .desired_width(165.),
                );
                ui.selectable_value(&mut self.mode, 2, "Mixed");
                ui.selectable_value(&mut self.mode, 1, "Incomplete");
                ui.selectable_value(&mut self.mode, 0, "All fields");
            });
        });
        ui.add_space(14.);
        let w = ui.available_width() - 18.;
        let x = [0.02, 0.27, 0.52, 0.79, 0.89].map(|v| w * v);
        let (r, _) = ui.allocate_exact_size(vec2(w, 38.), Sense::hover());
        ui.painter().rect_filled(r, 6, CARD);
        for (i, s) in ["FIELD NAME", "DATA TYPE", "FILLED", "NULL", "MISSING"]
            .iter()
            .enumerate()
        {
            paint_text(ui, r.left_center() + vec2(x[i], 0.), s, 12., DIM)
        }
        let area = Rect::from_min_size(r.min + vec2(x[2], 0.), vec2(96., 38.));
        if ui
            .interact(area, Id::new("sort"), Sense::click())
            .on_hover_text("Toggle lowest coverage first")
            .clicked()
        {
            self.ascending = !self.ascending;
        }
        paint_text(
            ui,
            r.left_center() + vec2(x[2] + 47., 0.),
            if self.ascending { "↑" } else { "↕" },
            15.,
            MINT,
        );
        if fields.is_empty() {
            ui.label("No fields match these filters.");
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, 48., fields.len(), |ui, range| {
                for i in range {
                    let f = fields[i];
                    let (r, response) = ui.allocate_exact_size(vec2(w, 48.), Sense::hover());
                    let pos = r.left_center();
                    if response.hovered() {
                        ui.painter().rect_filled(r, 4, CARD);
                    }
                    let name = f["name"].as_str().unwrap().escape_debug().to_string();
                    let ts = f["types"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(" / ");
                    let types = if ts.is_empty() { "null" } else { &ts };
                    response.on_hover_text(format!("{name}\n{types} · {} filled", f["filled"]));
                    for (j, s, c) in [
                        (
                            0,
                            if name.is_empty() {
                                "(empty key)"
                            } else {
                                &name
                            },
                            Color32::WHITE,
                        ),
                        (
                            1,
                            types,
                            if mixed(f) {
                                AMBER
                            } else {
                                Color32::from_rgb(155, 187, 255)
                            },
                        ),
                    ] {
                        let rect = Rect::from_min_size(
                            r.min + vec2(x[j], 0.),
                            vec2(x[j + 1] - x[j] - 8., 48.),
                        );
                        ui.painter_at(rect).text(
                            rect.left_center(),
                            Align2::LEFT_CENTER,
                            s,
                            FontId::monospace(14.),
                            c,
                        );
                    }
                    let fraction = num(&f["filled"]) as f32 / rows as f32;
                    let bar = Rect::from_min_size(pos + vec2(x[2], -3.), vec2(0.13 * w, 6.));
                    ui.painter().rect_filled(bar, 3, CARD);
                    ui.painter().rect_filled(
                        Rect::from_min_size(bar.min, vec2(bar.width() * fraction, 6.)),
                        3,
                        MINT,
                    );
                    paint_text(
                        ui,
                        bar.right_center() + vec2(10., 0.),
                        format!("{:.1}%", fraction * 100.),
                        14.,
                        Color32::WHITE,
                    );
                    for (j, k) in [(3, "nulls"), (4, "missing")] {
                        let n = num(&f[k]);
                        paint_text(
                            ui,
                            pos + vec2(x[j], 0.),
                            n,
                            15.,
                            if n == 0 { DIM } else { AMBER },
                        )
                    }
                    ui.painter().line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        Stroke::new(1_f32, CARD),
                    );
                }
            });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.open(path)
        }
        CentralPanel::default()
            .frame(Frame::new().fill(DARK).inner_margin(26))
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = vec2(10., 7.);
                ui.horizontal(|ui| {
                    let (logo, _) = ui.allocate_exact_size(vec2(28., 32.), Sense::hover());
                    for i in 0..3 {
                        let c = logo.center() + vec2(0., i as f32 * 7. - 7.);
                        ui.painter().add(Shape::convex_polygon(
                            vec![
                                c - vec2(13., 0.),
                                c - vec2(0., 6.),
                                c + vec2(13., 0.),
                                c + vec2(0., 6.),
                            ],
                            MINT,
                            Stroke::new(1.5_f32, DARK),
                        ));
                    }
                    ui.label(RichText::new("Strata").size(26.).color(MINT).strong());
                    ui.label(RichText::new("   /   JSON PROFILER").monospace().color(DIM));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, "Open file", true) {
                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                self.open(p)
                            }
                        }
                        if button(ui, "Paste JSON", false) {
                            self.paste = true;
                            self.status.clear()
                        }
                        if button(ui, "Export report", false) {
                            self.export()
                        }
                    });
                });
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.source).size(16.).color(Color32::WHITE));
                });
                ui.add_space(14.);
                self.summary(ui);
                ui.add_space(20.);
                ui.label(
                    RichText::new(if self.status.is_empty() {
                        "Drop JSON or NDJSON here   /   5 MiB max   /   Local processing"
                    } else {
                        &self.status
                    })
                    .color(if self.status.is_empty() { DIM } else { AMBER }),
                );
                ui.add_space(14.);
                self.table(ui);
            });
        if self.paste {
            Window::new("Paste JSON or NDJSON")
                .collapsible(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut self.input)
                            .code_editor()
                            .desired_width(490.)
                            .desired_rows(12),
                    );
                    ui.colored_label(AMBER, &self.status);
                    ui.horizontal(|ui| {
                        if button(ui, "Analyze", true) {
                            self.replace(profile(&self.input), "Pasted records".into())
                        }
                        if button(ui, "Cancel", false) {
                            self.paste = false;
                            self.status.clear()
                        }
                    });
                });
        }
    }
}
fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1070., 815.])
            .with_min_inner_size([780., 520.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Strata | JSON profiler",
        opts,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(Visuals::dark());
            let mut app = App::default();
            if let Some(p) = std::env::args_os().nth(1) {
                app.open(p.into());
            }
            Ok(Box::new(app))
        }),
    )
}
