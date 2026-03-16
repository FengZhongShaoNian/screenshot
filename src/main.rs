mod font;

use crate::font::setup_chinese_fonts;
use eframe::egui;
use eframe::egui::{pos2, vec2, Align2, Color32, ColorImage, CursorIcon, FontId, Key, Pos2, Rect, Response, Sense, Ui, ViewportCommand, Widget};
use std::env;
use std::ops::Div;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use xcap::image::{GenericImageView, RgbaImage};
use xcap::Monitor;

fn take_screenshot() -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let monitors = Monitor::all()?;
    let monitor = monitors
        .into_iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .expect("No primary monitor found");

    let start = Instant::now();
    let image = monitor.capture_image()?;
    println!(
        "Time to record region of size {}x{}: {:?}",
        image.width(),
        image.height(),
        start.elapsed()
    );
    Ok(image)
}

fn main() {
    println!("Usage: screenshot /path/to/save/image.png");

    let path = env::args_os().skip(1).next().unwrap();
    println!("path: {:?}", path);

    let screenshot = take_screenshot().expect("截图失败");
    screenshot.save("screenshot.png").unwrap();
    let mut native_options = eframe::NativeOptions::default();
    let window_builder_hook = Box::new(|builder: egui::ViewportBuilder| {
        builder
            .with_decorations(false)
            .with_fullscreen(true)
            .with_transparent(true)
    });
    native_options.window_builder = Some(window_builder_hook);
    eframe::run_native(
        "site.nullable.Screenshot",
        native_options,
        Box::new(|cc| Ok(Box::new(ScreenshotApp::new(cc, Arc::new(screenshot), path.into())))),
    )
    .unwrap();
}

struct ScreenshotApp {
    screenshot: Arc<RgbaImage>,
    texture_handle: Option<egui::TextureHandle>,
    region_selector: RegionSelector
}

impl ScreenshotApp {
    fn new(cc: &eframe::CreationContext<'_>, screenshot: Arc<RgbaImage>, save_path: PathBuf) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        setup_chinese_fonts(&cc.egui_ctx);
        Self {
            screenshot: screenshot.clone(),
            texture_handle: None,
            region_selector: RegionSelector::new(screenshot.clone(), save_path)
        }
    }
}

impl eframe::App for ScreenshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let painter = ui.painter();

            if self.texture_handle.is_none() {
                let color_image = Arc::new(ColorImage::from_rgba_premultiplied(
                    [
                        self.screenshot.width() as usize,
                        self.screenshot.height() as usize,
                    ],
                    self.screenshot.as_raw(),
                ));
                let texture_handle = painter.ctx().load_texture(
                    "screenshot-image",
                    egui::ImageData::Color(color_image),
                    Default::default(),
                );
                self.texture_handle = Some(texture_handle);
            }
            let scale_factor = ui.ctx().pixels_per_point();
            println!("scale_factor: {}", scale_factor);
            let physical_size = egui::vec2(
                self.screenshot.width() as f32,
                self.screenshot.height() as f32,
            );
            let logical_size = physical_size.div(scale_factor);
            println!(
                "physical_size: width={}, height={}",
                physical_size.x, physical_size.y
            );
            if let Some(texture) = self.texture_handle.as_mut() {
                painter.image(
                    texture.id(),
                    Rect::from_min_size(pos2(0., 0.), logical_size),
                    Rect::from_two_pos(pos2(0., 0.), pos2(1., 1.)),
                    Color32::WHITE,
                );
                ui.add(&mut self.region_selector);
            }
        });
    }
}

pub struct RegionSelector {
    drag_started_pos: Option<Pos2>,
    save_path: PathBuf,
    original_image: Arc<RgbaImage>,
    selected_region: Rect,
}
impl RegionSelector {
    pub fn new(original_image: Arc<RgbaImage>, save_path: PathBuf) -> Self {
        Self {
            drag_started_pos: None,
            original_image,
            save_path,
            selected_region: Rect::ZERO,
        }
    }

    pub fn unselected_region(
        &mut self,
        screen_region: Rect,
        selected_region: Rect,
    ) -> Vec<Rect>{
        if selected_region == Rect::ZERO {
            vec![screen_region]
        }else {
            // ---------------------------------
            // |          top                  |
            // |_______________________________|
            // |      |                 |      |
            // | left | selected_region | right|
            // |      |                 |      |
            // |-------------------------------|
            // |        bottom                 |
            // |--------------------------------

            let region_left = Rect::from_min_size(
                pos2(0., selected_region.top()),
                vec2(selected_region.left(), selected_region.height())
            );
            let region_top = Rect::from_min_size(
                pos2(0., 0.),
                vec2(screen_region.width(), selected_region.top())
            );
            let region_right = Rect::from_min_size(
                pos2(selected_region.right(), selected_region.top()),
                vec2(screen_region.width() - selected_region.right(), selected_region.height())
            );
            let region_bottom = Rect::from_min_size(
                pos2(0., selected_region.bottom()),
                vec2(screen_region.width(), screen_region.height() - selected_region.bottom())
            );

            let mut regions = Vec::new();
            regions.push(region_left);
            regions.push(region_top);
            regions.push(region_right);
            regions.push(region_bottom);
            regions
        }
    }
}

impl Widget for &mut RegionSelector {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        let available_size = ui.available_size();
        let response = ui.allocate_rect(
            Rect::from_min_size(pos2(0.0, 0.0), available_size),
            Sense::drag(),
        );
        let screen_region = Rect::from_min_size(pos2(0., 0.), available_size);
        println!("screen_region: {:?}", screen_region);
        if response.drag_started() {
            self.selected_region = Rect::ZERO;
        }
        if response.dragged() {
            let drag_started_pos = ui.ctx().input(|input|input.pointer.press_origin().unwrap());
            self.drag_started_pos = Some(drag_started_pos);
            let pointer_pos = ui.ctx().input(|input| input.pointer.interact_pos().unwrap());
            let selected_region = Rect::from_two_pos(drag_started_pos, pointer_pos);
            self.selected_region = selected_region;
            println!("selecting... current selected region: (x={},y={},width={},height={}", selected_region.left(), selected_region.top(), selected_region.width(), selected_region.height());
        }else if response.drag_stopped() {
            let pointer_pos = ui.ctx().input(|input| input.pointer.interact_pos().unwrap());
            let selected_region = Rect::from_two_pos(self.drag_started_pos.unwrap(), pointer_pos);
            self.selected_region = selected_region;
            println!("final selected region: (x={},y={},width={},height={}", selected_region.left(), selected_region.top(), selected_region.width(), selected_region.height());
        }

        let painter = ui.painter();
        let unselected_regions = self.unselected_region(screen_region, self.selected_region);
        for unselected_region in unselected_regions {
            painter.rect_filled(unselected_region, 0.0, Color32::from_black_alpha(200));
        }

        if self.selected_region == Rect::ZERO {
            let center_pos = screen_region.center();
            painter.text(center_pos, Align2::CENTER_CENTER, "拖拽鼠标以选择区域，选中区域后按回车键确认截图。按Esc键退出", FontId::proportional(40.), Color32::WHITE);
        }

        if ui.ctx().input(|input| {
            input.key_pressed(Key::Escape)
        }){
            println!("Abort. exiting...");
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }

        if ui.ctx().input(|input| {
            input.key_pressed(Key::Enter)
        }){
            let original_image = self.original_image.clone();
            let scale_factor = ui.ctx().pixels_per_point();
            let selected_region = self.selected_region;
            let physical_region = selected_region * scale_factor;
            let x = physical_region.left().round() as u32;
            let y = physical_region.top().round() as u32;
            let mut width = physical_region.width().round() as u32;
            if width > original_image.width() {
                width = original_image.width();
            }
            let mut height = physical_region.height().round() as u32;
            if height > original_image.height() {
                height = original_image.height();
            }
            let save_path = self.save_path.clone();
            let sub_image = original_image.view(x, y, width, height);
            let sub_image = sub_image.to_image();
            sub_image.save(save_path).unwrap();
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }

        response
    }
}
