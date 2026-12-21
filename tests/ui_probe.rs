use eframe::egui::{self, Align, Color32, FontFamily, Layout, Margin, RichText, Stroke, Vec2};
use std::sync::Arc;

fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto_thai".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansThai-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "noto_thai_bold".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansThai-Bold.ttf"
        ))),
    );
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let mut prop = fonts.families.remove(&FontFamily::Proportional).unwrap_or_default();
    prop.retain(|name| name != "noto_thai" && name != "phosphor");
    prop.insert(0, "noto_thai".to_owned());
    prop.push("phosphor".to_owned());
    fonts.families.insert(FontFamily::Proportional, prop);
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    if !mono.iter().any(|n| n == "noto_thai") {
        mono.push("noto_thai".to_owned());
    }
    let mut bold_list = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    bold_list.insert(0, "noto_thai_bold".to_owned());
    fonts.families.insert(FontFamily::Name("bold".into()), bold_list);
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(Color32::from_rgb(244, 244, 245));
    visuals.panel_fill = Color32::from_rgb(10, 10, 11);
    visuals.window_fill = Color32::from_rgb(21, 21, 23);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals.clone();
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    });
}

#[test]
fn probe_lyrics_row() {
    let ctx = egui::Context::default();
    setup(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 900.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |root| {
        let ctx = root.ctx().clone();
        egui::Modal::new(egui::Id::unique("lyrics_modal"))
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(21, 21, 23))
                    .inner_margin(Margin::same(20)),
            )
            .show(&ctx, |ui| {
                ui.set_width(580.0);
                ui.label(RichText::new("พบ 18 รายการ — เลือกเนื้อเพลงที่ต้องการ").size(12.0).color(Color32::from_rgb(199, 244, 100)));
                egui::ScrollArea::vertical()
                    .id_salt("lyrics_results_scroll")
                    .max_height(360.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let resp = egui::Frame::new()
                            .fill(Color32::from_rgb(28, 28, 32))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let main_w = (ui.available_width() - 178.0).max(140.0);
                                    let inner = ui.allocate_ui_with_layout(
                                        Vec2::new(main_w, 56.0),
                                        Layout::top_down(Align::Min),
                                        |ui| {
                                            let a = ui.add(
                                                egui::Label::new(RichText::new("Song Title ภาษาไทย").size(13.0).color(Color32::from_rgb(244,244,245)))
                                                    .truncate(),
                                            );
                                            println!("title label rect: {:?}", a.rect);
                                            let b = ui.add(
                                                egui::Label::new(RichText::new("Artist · Album · 3:45").size(11.0).color(Color32::from_rgb(161,161,170)))
                                                    .truncate(),
                                            );
                                            println!("meta label rect: {:?}", b.rect);
                                            let c = ui.label(RichText::new("ซิงค์ 48 บรรทัด · #41916463").size(10.5).color(Color32::from_rgb(113,113,122)));
                                            println!("detail label rect: {:?}", c.rect);
                                        },
                                    );
                                    println!("main area response rect: {:?}", inner.response.rect);
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label("btn");
                                        ui.label("badge");
                                    });
                                });
                            });
                        println!("row frame rect: {:?}", resp.response.rect);
                    });
            });
    });
    out.textures_delta.clear();
    let mut text_rects = Vec::new();
    for cs in &out.shapes {
        collect(&cs.shape, &mut text_rects);
    }
    for (t, r) in &text_rects {
        println!("shape text {t:?} rect {r:?}");
    }
}

fn collect(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
    match shape {
        egui::epaint::Shape::Text(t) => out.push((t.galley.text().to_string(), t.visual_bounding_rect())),
        egui::epaint::Shape::Vec(v) => {
            for s in v {
                collect(s, out);
            }
        }
        _ => {}
    }
}
