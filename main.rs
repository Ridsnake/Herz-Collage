#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use image::{DynamicImage, Rgba, RgbaImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

const APP_VERSION: &str = "1.0.0";
const APP_YEAR: &str = "2026";
const APP_AUTHOR: &str = "Michel Schulze";
const APP_GITHUB_URL: &str = "https://github.com/Ridsnake/Herz-Collage";

struct LoadedPhoto {
    img: DynamicImage,
    texture: egui::TextureHandle,
    aspect: f32,
}

struct PendingPhoto {
    img: DynamicImage,
    preview_rgba: Vec<u8>,
    preview_size: [usize; 2],
    aspect: f32,
}

struct Tile {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    is_large: bool,
    photo_idx: Option<usize>,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
}

#[derive(PartialEq, Clone, Copy)]
enum Resolution {
    FullHd169,
    Wqhd169,
    Uhd4k169,
    FullHd916,
    Qhd916,
    Uhd4k916,
}

impl Resolution {
    fn dimensions(self) -> (u32, u32) {
        match self {
            Resolution::FullHd169 => (1920, 1080),
            Resolution::Wqhd169 => (2560, 1440),
            Resolution::Uhd4k169 => (3840, 2160),
            Resolution::FullHd916 => (1080, 1920),
            Resolution::Qhd916 => (1440, 2560),
            Resolution::Uhd4k916 => (2160, 3840),
        }
    }

    fn is_portrait(self) -> bool {
        let (w, h) = self.dimensions();
        h > w
    }

    fn aspect(self) -> f32 {
        let (w, h) = self.dimensions();
        w as f32 / h as f32
    }

    fn label(self) -> &'static str {
        match self {
            Resolution::FullHd169 => "1920 × 1080 (Full HD • 16:9)",
            Resolution::Wqhd169 => "2560 × 1440 (WQHD • 16:9)",
            Resolution::Uhd4k169 => "3840 × 2160 (4K UHD • 16:9)",
            Resolution::FullHd916 => "1080 × 1920 (Handy FHD • 9:16)",
            Resolution::Qhd916 => "1440 × 2560 (Handy QHD • 9:16)",
            Resolution::Uhd4k916 => "2160 × 3840 (Handy 4K • 9:16)",
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum BgStyle {
    Solid,
    Gradient,
    Pattern,
    CustomImage,
}

impl BgStyle {
    fn label(self) -> &'static str {
        match self {
            BgStyle::Solid => "Einfarbig",
            BgStyle::Gradient => "Radialer Farbverlauf",
            BgStyle::Pattern => "Verlauf + Punktmuster",
            BgStyle::CustomImage => "Eigenes Hintergrundbild",
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum ExportFormat {
    Png,
    Jpg,
}

struct HerzApp {
    tiles: Vec<Tile>,
    photos: Vec<LoadedPhoto>,
    bg_style: BgStyle,
    bg_color: [u8; 3],
    bg_color_edge: [u8; 3],
    bg_image: Option<LoadedPhoto>,
    border_width: f32,
    drop_shadow: bool,
    shadow_blur: f32,
    shadow_opacity: f32,
    shadow_offset_y: f32,
    heart_scale_pct: f32,
    vertical_pos_pct: f32,
    show_safe_zones: bool,
    selected_tile: Option<usize>,
    swap_mode: bool,
    resolution: Resolution,
    ui_zoom: f32,
    show_about: bool,
    status_msg: String,
    tx: Sender<Option<PendingPhoto>>,
    rx: Receiver<Option<PendingPhoto>>,
    loading_total: usize,
    loading_done: usize,
}

impl Default for HerzApp {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tiles: build_heart_layout(),
            photos: Vec::new(),
            bg_style: BgStyle::Pattern,
            bg_color: [140, 14, 42],
            bg_color_edge: [65, 5, 18],
            bg_image: None,
            border_width: 3.0,
            drop_shadow: true,
            shadow_blur: 28.0,
            shadow_opacity: 0.65,
            shadow_offset_y: 12.0,
            heart_scale_pct: 82.0,
            vertical_pos_pct: -2.0,
            show_safe_zones: true,
            selected_tile: None,
            swap_mode: false,
            resolution: Resolution::Uhd4k169,
            ui_zoom: 1.0,
            show_about: false,
            status_msg: "Ziehe Fotos ins Fenster oder klicke auf 'Fotos laden'.".to_string(),
            tx,
            rx,
            loading_total: 0,
            loading_done: 0,
        }
    }
}

fn make_tile(x: f32, y: f32, w: f32, h: f32, is_large: bool) -> Tile {
    Tile {
        x,
        y,
        w,
        h,
        is_large,
        photo_idx: None,
        zoom: 1.0,
        pan_x: 0.0,
        pan_y: 0.0,
    }
}

fn build_heart_layout() -> Vec<Tile> {
    vec![
        // Reihe 0 (Obere Bögen: 2 Groß, 4 Klein)
        make_tile(-4.8, 1.0, 1.0, 1.0, false),
        make_tile(-3.8, 0.0, 2.4, 2.0, true),
        make_tile(-1.4, 1.0, 1.0, 1.0, false),
        make_tile( 0.4, 1.0, 1.0, 1.0, false),
        make_tile( 1.4, 0.0, 2.4, 2.0, true),
        make_tile( 3.8, 1.0, 1.0, 1.0, false),

        // Reihe 1 (4 Groß, 1 Klein in der Mitte)
        make_tile(-5.3, 2.0, 2.4, 2.0, true),
        make_tile(-2.9, 2.0, 2.4, 2.0, true),
        make_tile(-0.5, 3.0, 1.0, 1.0, false),
        make_tile( 0.5, 2.0, 2.4, 2.0, true),
        make_tile( 2.9, 2.0, 2.4, 2.0, true),

        // Reihe 2 (4 Groß, 4 Klein)
        make_tile(-6.3, 4.0, 1.0, 1.0, false),
        make_tile(-5.3, 4.0, 2.4, 2.0, true),
        make_tile(-2.9, 4.0, 2.4, 2.0, true),
        make_tile(-0.5, 4.0, 1.0, 1.0, false),
        make_tile(-0.5, 5.0, 1.0, 1.0, false),
        make_tile( 0.5, 4.0, 2.4, 2.0, true),
        make_tile( 2.9, 4.0, 2.4, 2.0, true),
        make_tile( 5.3, 4.0, 1.0, 1.0, false),

        // Reihe 3 (2 Groß, 2 Klein)
        make_tile(-3.4, 6.0, 1.0, 1.0, false),
        make_tile(-2.4, 6.0, 2.4, 2.0, true),
        make_tile( 0.0, 6.0, 2.4, 2.0, true),
        make_tile( 2.4, 6.0, 1.0, 1.0, false),

        // Reihe 4 (3 Klein)
        make_tile(-1.5, 8.0, 1.0, 1.0, false),
        make_tile(-0.5, 8.0, 1.0, 1.0, false),
        make_tile( 0.5, 8.0, 1.0, 1.0, false),

        // Reihe 5 (Herzspitze: 1 Klein)
        make_tile(-0.5, 9.0, 1.0, 1.0, false),
    ]
}

fn compute_uv(img_aspect: f32, tile_aspect: f32, zoom: f32, pan_x: f32, pan_y: f32) -> egui::Rect {
    let (mut uv_w, mut uv_h) = if img_aspect > tile_aspect {
        (tile_aspect / img_aspect, 1.0)
    } else {
        (1.0, img_aspect / tile_aspect)
    };

    let z = zoom.max(1.0);
    uv_w /= z;
    uv_h /= z;

    let max_px = (1.0 - uv_w) * 0.5;
    let max_py = (1.0 - uv_h) * 0.5;
    let cx = 0.5 + pan_x.clamp(-max_px, max_px);
    let cy = 0.5 + pan_y.clamp(-max_py, max_py);

    egui::Rect::from_min_max(
        egui::pos2(cx - uv_w * 0.5, cy - uv_h * 0.5),
        egui::pos2(cx + uv_w * 0.5, cy + uv_h * 0.5),
    )
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).clamp(0.0, 255.0) as u8
}

fn compute_heart_geometry(
    canvas_w: f32,
    canvas_h: f32,
    center_x: f32,
    center_y: f32,
    heart_scale_pct: f32,
    vertical_pos_pct: f32,
) -> (f32, f32, f32) {
    let scale = heart_scale_pct / 100.0;
    let base_unit = (canvas_h / 10.0).min(canvas_w / 12.6);
    let unit = base_unit * scale;
    let origin_x = center_x;
    let origin_y = center_y + (canvas_h * (vertical_pos_pct / 100.0)) - (5.0 * unit);
    (unit, origin_x, origin_y)
}

impl HerzApp {
    fn load_bg_image(&mut self, ctx: &egui::Context, path: PathBuf) {
        if let Ok(img) = image::open(&path) {
            let w = img.width() as f32;
            let h = img.height() as f32;
            let aspect = w / h.max(1.0);
            let preview = img.thumbnail(1280, 1280).to_rgba8();
            let size = [preview.width() as usize, preview.height() as usize];
            let color_img = egui::ColorImage::from_rgba_unmultiplied(size, &preview.into_raw());
            let texture = ctx.load_texture("bg_custom_img", color_img, egui::TextureOptions::LINEAR);
            self.bg_image = Some(LoadedPhoto { img, texture, aspect });
            self.bg_style = BgStyle::CustomImage;
            self.status_msg = "Eigenes Hintergrundbild geladen.".to_string();
        }
    }

    fn start_loading_files(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        self.loading_total += paths.len();
        self.status_msg = format!("Lade Fotos im Hintergrund (0/{})...", self.loading_total);

        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            for path in paths {
                let result = image::open(&path).ok().map(|img| {
                    let w = img.width() as f32;
                    let h = img.height() as f32;
                    let aspect = w / h.max(1.0);
                    let preview = img.thumbnail(800, 800).to_rgba8();
                    let preview_size = [preview.width() as usize, preview.height() as usize];
                    let preview_rgba = preview.into_raw();
                    PendingPhoto {
                        img,
                        preview_rgba,
                        preview_size,
                        aspect,
                    }
                });
                let _ = tx.send(result);
                ctx_clone.request_repaint();
            }
        });
    }

    fn poll_loaded_photos(&mut self, ctx: &egui::Context) {
        while let Ok(item) = self.rx.try_recv() {
            self.loading_done += 1;

            if let Some(p) = item {
                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                    p.preview_size,
                    &p.preview_rgba,
                );
                let tex_name = format!("photo_{}", self.photos.len());
                let texture = ctx.load_texture(tex_name, color_img, egui::TextureOptions::LINEAR);

                let photo_idx = self.photos.len();
                self.photos.push(LoadedPhoto {
                    img: p.img,
                    texture,
                    aspect: p.aspect,
                });

                let prefer_large = p.aspect >= 1.1;
                let target = self
                    .tiles
                    .iter()
                    .position(|t| t.photo_idx.is_none() && t.is_large == prefer_large)
                    .or_else(|| self.tiles.iter().position(|t| t.photo_idx.is_none()));

                if let Some(tile_idx) = target {
                    self.tiles[tile_idx].photo_idx = Some(photo_idx);
                    self.tiles[tile_idx].zoom = 1.0;
                    self.tiles[tile_idx].pan_x = 0.0;
                    self.tiles[tile_idx].pan_y = 0.0;
                }
            }

            if self.loading_done >= self.loading_total {
                self.status_msg = format!("Fertig! {} Foto(s) geladen.", self.photos.len());
                self.loading_total = 0;
                self.loading_done = 0;
            } else {
                self.status_msg = format!(
                    "Lade Fotos im Hintergrund ({}/{})...",
                    self.loading_done, self.loading_total
                );
            }
        }
    }

    fn fill_empty_tiles(&mut self) {
        if self.photos.is_empty() {
            self.status_msg = "Bitte zuerst mindestens ein Foto laden.".to_string();
            return;
        }
        let mut cursor = 0;
        let mut filled = 0;
        for tile in &mut self.tiles {
            if tile.photo_idx.is_none() {
                tile.photo_idx = Some(cursor % self.photos.len());
                tile.zoom = 1.0;
                tile.pan_x = 0.0;
                tile.pan_y = 0.0;
                cursor += 1;
                filled += 1;
            }
        }
        self.status_msg = format!("{} leere Felder automatisch aufgefüllt.", filled);
    }

    fn render_background(&self, out_w: u32, out_h: u32) -> RgbaImage {
        if self.bg_style == BgStyle::CustomImage {
            if let Some(bg_photo) = &self.bg_image {
                let target_aspect = out_w as f32 / out_h as f32;
                let uv = compute_uv(bg_photo.aspect, target_aspect, 1.0, 0.0, 0.0);
                let sw = bg_photo.img.width() as f32;
                let sh = bg_photo.img.height() as f32;
                let cx = (uv.min.x * sw).round().clamp(0.0, sw - 1.0) as u32;
                let cy = (uv.min.y * sh).round().clamp(0.0, sh - 1.0) as u32;
                let cw = ((uv.width() * sw).round() as u32).clamp(1, bg_photo.img.width() - cx);
                let ch = ((uv.height() * sh).round() as u32).clamp(1, bg_photo.img.height() - cy);
                let cropped = bg_photo.img.crop_imm(cx, cy, cw, ch);
                return cropped
                    .resize_exact(out_w, out_h, image::imageops::FilterType::Lanczos3)
                    .to_rgba8();
            }
        }

        if self.bg_style == BgStyle::Solid {
            return RgbaImage::from_pixel(
                out_w,
                out_h,
                Rgba([self.bg_color[0], self.bg_color[1], self.bg_color[2], 255]),
            );
        }

        let mut canvas = RgbaImage::new(out_w, out_h);
        let cx = out_w as f32 * 0.5;
        let cy = out_h as f32 * 0.5;
        let max_dist = (cx * cx + cy * cy).sqrt();
        let min_dim = out_w.min(out_h) as f32;
        let spacing = (min_dim / 34.0).max(16.0);
        let dot_r = spacing * 0.14;
        let with_pattern = self.bg_style == BgStyle::Pattern;

        for y in 0..out_h {
            let dy = y as f32 - cy;
            let py = (y as f32 % spacing) - spacing * 0.5;
            for x in 0..out_w {
                let dx = x as f32 - cx;
                let dist = (dx * dx + dy * dy).sqrt();
                let t = (dist / max_dist).clamp(0.0, 1.0);

                let mut r = lerp_u8(self.bg_color[0], self.bg_color_edge[0], t);
                let mut g = lerp_u8(self.bg_color[1], self.bg_color_edge[1], t);
                let mut b = lerp_u8(self.bg_color[2], self.bg_color_edge[2], t);

                if with_pattern {
                    let px = (x as f32 % spacing) - spacing * 0.5;
                    let d_dot = (px * px + py * py).sqrt();
                    if d_dot < dot_r {
                        let edge_fade = ((dist / max_dist) * 1.25).clamp(0.15, 1.0);
                        let alpha = 0.14 * edge_fade;
                        r = lerp_u8(r, 255, alpha);
                        g = lerp_u8(g, 255, alpha);
                        b = lerp_u8(b, 255, alpha);
                    }
                }

                canvas.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        canvas
    }

    fn export_wallpaper(&mut self, format: ExportFormat) {
        let (default_name, filter_label, exts): (&str, &str, &[&str]) = match format {
            ExportFormat::Png => ("herz-wallpaper.png", "PNG-Bild (verlustfrei)", &["png"]),
            ExportFormat::Jpg => ("herz-wallpaper.jpg", "JPEG-Bild (95% Qualität)", &["jpg", "jpeg"]),
        };

        let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter(filter_label, exts)
            .save_file()
        else {
            return;
        };

        let (out_w, out_h) = self.resolution.dimensions();
        let mut canvas = self.render_background(out_w, out_h);

        let scale = out_w.min(out_h) as f32 / 720.0;
        let (unit, origin_x, origin_y) = compute_heart_geometry(
            out_w as f32,
            out_h as f32,
            out_w as f32 * 0.5,
            out_h as f32 * 0.5,
            self.heart_scale_pct,
            self.vertical_pos_pct,
        );
        let border_px = (self.border_width * scale).round() as i32;

        if self.drop_shadow && self.shadow_opacity > 0.01 {
            let sw = (out_w / 4).max(1);
            let sh = (out_h / 4).max(1);
            let mut shadow_small = RgbaImage::from_pixel(sw, sh, Rgba([0, 0, 0, 0]));
            let alpha = (self.shadow_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            let shadow_col = Rgba([0, 0, 0, alpha]);
            let off_y = (self.shadow_offset_y * scale) / 4.0;

            for tile in &self.tiles {
                let x1 = (((origin_x + tile.x * unit) / 4.0).round() as i32).clamp(0, sw as i32);
                let y1 = (((origin_y + tile.y * unit) / 4.0 + off_y).round() as i32).clamp(0, sh as i32);
                let x2 = (((origin_x + (tile.x + tile.w) * unit) / 4.0).round() as i32).clamp(0, sw as i32);
                let y2 = (((origin_y + (tile.y + tile.h) * unit) / 4.0 + off_y).round() as i32).clamp(0, sh as i32);
                for y in y1..y2 {
                    for x in x1..x2 {
                        shadow_small.put_pixel(x as u32, y as u32, shadow_col);
                    }
                }
            }

            let sigma = ((self.shadow_blur * scale) / 4.0).max(0.5);
            let blurred_small = image::imageops::blur(&shadow_small, sigma);
            let shadow_full = image::imageops::resize(
                &blurred_small,
                out_w,
                out_h,
                image::imageops::FilterType::Triangle,
            );
            image::imageops::overlay(&mut canvas, &shadow_full, 0, 0);
        }

        for tile in &self.tiles {
            let rx = (origin_x + tile.x * unit).round() as i32;
            let ry = (origin_y + tile.y * unit).round() as i32;
            let rx2 = (origin_x + (tile.x + tile.w) * unit).round() as i32;
            let ry2 = (origin_y + (tile.y + tile.h) * unit).round() as i32;
            let rw = (rx2 - rx).max(1) as u32;
            let rh = (ry2 - ry).max(1) as u32;

            if let Some(p_idx) = tile.photo_idx {
                if let Some(photo) = self.photos.get(p_idx) {
                    let tile_aspect = rw as f32 / rh as f32;
                    let uv = compute_uv(photo.aspect, tile_aspect, tile.zoom, tile.pan_x, tile.pan_y);

                    let sw = photo.img.width() as f32;
                    let sh = photo.img.height() as f32;
                    let crop_x = (uv.min.x * sw).round().clamp(0.0, sw - 1.0) as u32;
                    let crop_y = (uv.min.y * sh).round().clamp(0.0, sh - 1.0) as u32;
                    let crop_w = ((uv.width() * sw).round() as u32).clamp(1, photo.img.width() - crop_x);
                    let crop_h = ((uv.height() * sh).round() as u32).clamp(1, photo.img.height() - crop_y);

                    let cropped = photo.img.crop_imm(crop_x, crop_y, crop_w, crop_h);
                    let resized = cropped.resize_exact(rw, rh, image::imageops::FilterType::Lanczos3);
                    image::imageops::overlay(&mut canvas, &resized, rx as i64, ry as i64);
                }
            } else {
                let placeholder = RgbaImage::from_pixel(rw, rh, Rgba([50, 50, 58, 255]));
                image::imageops::overlay(&mut canvas, &placeholder, rx as i64, ry as i64);
            }

            if border_px > 0 {
                let white = Rgba([255, 255, 255, 255]);
                for y in ry..ry2 {
                    if y < 0 || y >= out_h as i32 { continue; }
                    for x in rx..rx2 {
                        if x < 0 || x >= out_w as i32 { continue; }
                        let on_edge = x < rx + border_px
                            || x >= rx2 - border_px
                            || y < ry + border_px
                            || y >= ry2 - border_px;
                        if on_edge {
                            canvas.put_pixel(x as u32, y as u32, white);
                        }
                    }
                }
            }
        }

        let save_res: Result<(), String> = match format {
            ExportFormat::Png => canvas.save(&path).map_err(|e| e.to_string()),
            ExportFormat::Jpg => {
                let rgb = DynamicImage::ImageRgba8(canvas).to_rgb8();
                File::create(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|file| {
                        let mut writer = BufWriter::new(file);
                        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, 95);
                        enc.encode_image(&rgb).map_err(|e| e.to_string())
                    })
            }
        };

        match save_res {
            Ok(_) => self.status_msg = format!("Gespeichert: {}", path.display()),
            Err(e) => self.status_msg = format!("Fehler beim Speichern: {}", e),
        }
    }
}

impl eframe::App for HerzApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // UI-Zoomfaktor anwenden
        ctx.set_zoom_factor(self.ui_zoom);

        self.poll_loaded_photos(ctx);

        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.start_loading_files(ctx, dropped);
        }

        // Untere Status- & Info-Leiste
        egui::TopBottomPanel::bottom("footer")
            .exact_height(30.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.horizontal(|ui| {
    ui.spacing_mut().item_spacing.x = 4.0;
    ui.label("Made with");
    ui.label(egui::RichText::new("❤").color(egui::Color32::from_rgb(230, 55, 80)));
    ui.label(format!("by {}", APP_AUTHOR));
});

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("ℹ Info").clicked() {
                            self.show_about = !self.show_about;
                        }
                        ui.separator();

                        // UI-Skalierung (Zoomfaktoren)
                        egui::ComboBox::from_id_salt("ui_zoom_combo")
                            .width(72.0)
                            .selected_text(format!("{}%", (self.ui_zoom * 100.0).round() as i32))
                            .show_ui(ui, |ui| {
                                for &(val, lbl) in &[
                                    (0.80_f32, "80%"),
                                    (0.90_f32, "90%"),
                                    (1.00_f32, "100%"),
                                    (1.15_f32, "115%"),
                                    (1.30_f32, "130%"),
                                    (1.50_f32, "150%"),
                                ] {
                                    ui.selectable_value(&mut self.ui_zoom, val, lbl);
                                }
                            });
                        ui.label("UI-Zoom:");
                    });
                });
            });

        // Rechte Seitenleiste mit allen Menüs & Reglern
        egui::SidePanel::right("sidebar")
            .resizable(true)
            .default_width(305.0)
            .width_range(260.0..=420.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(8.0);
                    ui.heading("Herz-Wallpaper-Studio");
                    ui.label("Native Rust-Version (16:9 & 9:16)");
                    ui.separator();

                    ui.add_space(6.0);
                    if ui.button("📂 Fotos laden...").clicked() {
                        if let Some(files) = rfd::FileDialog::new()
                            .add_filter("Bilder", &["png", "jpg", "jpeg", "webp"])
                            .pick_files()
                        {
                            self.start_loading_files(ctx, files);
                        }
                    }

                    if self.loading_total > 0 {
                        let progress = self.loading_done as f32 / self.loading_total as f32;
                        ui.add(egui::ProgressBar::new(progress).show_percentage());
                    }

                    ui.horizontal(|ui| {
                        if ui.button("✨ Leere auffüllen").clicked() {
                            self.fill_empty_tiles();
                        }
                        if ui.button("🗑 Alle leeren").clicked() {
                            for t in &mut self.tiles {
                                t.photo_idx = None;
                                t.zoom = 1.0;
                                t.pan_x = 0.0;
                                t.pan_y = 0.0;
                            }
                            self.status_msg = "Alle Felder geleert.".to_string();
                        }
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.strong("HINTERGRUND");
                    egui::ComboBox::from_label("Stil")
                        .selected_text(self.bg_style.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.bg_style, BgStyle::Solid, BgStyle::Solid.label());
                            ui.selectable_value(&mut self.bg_style, BgStyle::Gradient, BgStyle::Gradient.label());
                            ui.selectable_value(&mut self.bg_style, BgStyle::Pattern, BgStyle::Pattern.label());
                            ui.selectable_value(&mut self.bg_style, BgStyle::CustomImage, BgStyle::CustomImage.label());
                        });

                    if self.bg_style == BgStyle::CustomImage {
                        if ui.button("🖼 Hintergrundbild wählen...").clicked() {
                            if let Some(file) = rfd::FileDialog::new()
                                .add_filter("Bilder", &["png", "jpg", "jpeg", "webp"])
                                .pick_file()
                            {
                                self.load_bg_image(ctx, file);
                            }
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.label("Farbe Mitte:");
                            ui.color_edit_button_srgb(&mut self.bg_color);
                        });
                        if self.bg_style == BgStyle::Gradient || self.bg_style == BgStyle::Pattern {
                            ui.horizontal(|ui| {
                                ui.label("Farbe Rand:");
                                ui.color_edit_button_srgb(&mut self.bg_color_edge);
                            });
                        }
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.strong("RAHMEN & DROP SHADOW");
                    ui.add(egui::Slider::new(&mut self.border_width, 0.0..=8.0).text("Rahmen"));
                    ui.checkbox(&mut self.drop_shadow, "Drop Shadow hinter Collage");
                    if self.drop_shadow {
                        ui.add(egui::Slider::new(&mut self.shadow_blur, 4.0..=60.0).text("Weichheit"));
                        ui.add(egui::Slider::new(&mut self.shadow_opacity, 0.1..=1.0).text("Stärke"));
                        ui.add(egui::Slider::new(&mut self.shadow_offset_y, 0.0..=30.0).text("Versatz Y"));
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    if let Some(idx) = self.selected_tile {
                        let typ = if self.tiles[idx].is_large { "Groß (4:3)" } else { "Klein (1:1)" };
                        ui.strong(format!("FELD #{} ({})", idx + 1, typ));
                        ui.add(egui::Slider::new(&mut self.tiles[idx].zoom, 1.0..=3.5).text("Zoom"));

                        let swap_btn = ui.selectable_label(self.swap_mode, "🔄 Mit anderem Feld tauschen");
                        if swap_btn.clicked() {
                            self.swap_mode = !self.swap_mode;
                        }
                        if self.swap_mode {
                            ui.small("Klicke jetzt das Zielfeld im Herz an.");
                        }
                        if ui.button("Ausschnitt zurücksetzen").clicked() {
                            self.tiles[idx].zoom = 1.0;
                            self.tiles[idx].pan_x = 0.0;
                            self.tiles[idx].pan_y = 0.0;
                        }
                    } else {
                        ui.small("Tipp: Klicke ein Feld an, ziehe das Bild mit der Maus oder zoome per Mausrad.");
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.strong("AUFLÖSUNG & FORMAT");
                    egui::ComboBox::from_id_salt("res_combo")
                        .width(265.0)
                        .selected_text(self.resolution.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.resolution, Resolution::FullHd169, Resolution::FullHd169.label());
                            ui.selectable_value(&mut self.resolution, Resolution::Wqhd169, Resolution::Wqhd169.label());
                            ui.selectable_value(&mut self.resolution, Resolution::Uhd4k169, Resolution::Uhd4k169.label());
                            ui.separator();
                            ui.selectable_value(&mut self.resolution, Resolution::FullHd916, Resolution::FullHd916.label());
                            ui.selectable_value(&mut self.resolution, Resolution::Qhd916, Resolution::Qhd916.label());
                            ui.selectable_value(&mut self.resolution, Resolution::Uhd4k916, Resolution::Uhd4k916.label());
                        });

                    ui.add_space(8.0);
                    ui.strong("POSITION & GRÖSSE");
                    ui.add(
                        egui::Slider::new(&mut self.heart_scale_pct, 40.0..=100.0)
                            .suffix("%")
                            .text("Herz-Größe"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.vertical_pos_pct, -25.0..=25.0)
                            .suffix("%")
                            .text("Vertikale Position"),
                    );
                    if self.resolution.is_portrait() {
                        ui.small("Leicht positiv (+5% bis +10%) lässt Platz für die Sperrbildschirm-Uhr.");
                    } else {
                        ui.small("Leicht negativ (-2%) lässt Platz für die Windows-Taskleiste.");
                    }

                    ui.add_space(4.0);
                    let guide_label = if self.resolution.is_portrait() {
                        "Sperrbildschirm-Zone anzeigen (nur Vorschau)"
                    } else {
                        "Taskleiste & Icon-Zone anzeigen (nur Vorschau)"
                    };
                    ui.checkbox(&mut self.show_safe_zones, guide_label);

                    ui.add_space(10.0);
                    ui.separator();
                    ui.strong("WALLPAPER EXPORTIEREN");
                    ui.add_space(4.0);
                    if ui
                        .add_sized([265.0, 32.0], egui::Button::new("💾 Als PNG speichern (Verlustfrei)"))
                        .clicked()
                    {
                        self.export_wallpaper(ExportFormat::Png);
                    }
                    ui.add_space(4.0);
                    if ui
                        .add_sized([265.0, 30.0], egui::Button::new("🖼 Als JPG speichern (95% Qualität)"))
                        .clicked()
                    {
                        self.export_wallpaper(ExportFormat::Jpg);
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.small(&self.status_msg);
                });
            });

        // Hauptbereich mit Vorschau (links)
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_rect_before_wrap().shrink(20.0);
            let target_aspect = self.resolution.aspect();

            let (canvas_w, canvas_h) = if avail.width() / avail.height() > target_aspect {
                (avail.height() * target_aspect, avail.height())
            } else {
                (avail.width(), avail.width() / target_aspect)
            };

            let canvas_rect = egui::Rect::from_center_size(
                avail.center(),
                egui::vec2(canvas_w, canvas_h),
            );

            let painter = ui.painter_at(canvas_rect);

            if self.bg_style == BgStyle::CustomImage {
                if let Some(bg_photo) = &self.bg_image {
                    let uv = compute_uv(bg_photo.aspect, target_aspect, 1.0, 0.0, 0.0);
                    painter.image(bg_photo.texture.id(), canvas_rect, uv, egui::Color32::WHITE);
                } else {
                    painter.rect_filled(canvas_rect, 4.0, egui::Color32::from_rgb(35, 35, 42));
                }
            } else {
                let bg = egui::Color32::from_rgb(self.bg_color[0], self.bg_color[1], self.bg_color[2]);
                painter.rect_filled(canvas_rect, 4.0, bg);
                if self.bg_style == BgStyle::Pattern {
                    let step = (canvas_w.min(canvas_h) / 26.0).max(12.0);
                    let mut y = canvas_rect.top() + step * 0.5;
                    while y < canvas_rect.bottom() {
                        let mut x = canvas_rect.left() + step * 0.5;
                        while x < canvas_rect.right() {
                            painter.circle_filled(
                                egui::pos2(x, y),
                                step * 0.11,
                                egui::Color32::from_white_alpha(26),
                            );
                            x += step;
                        }
                        y += step;
                    }
                }
            }

            let preview_scale = canvas_w.min(canvas_h) / 720.0;
            let (unit, origin_x, origin_y) = compute_heart_geometry(
                canvas_w,
                canvas_h,
                canvas_rect.center().x,
                canvas_rect.center().y,
                self.heart_scale_pct,
                self.vertical_pos_pct,
            );

            if self.drop_shadow && self.shadow_opacity > 0.01 {
                let layers = 5;
                let base_blur = self.shadow_blur * preview_scale * 0.55;
                let off_y = self.shadow_offset_y * preview_scale;
                for l in (1..=layers).rev() {
                    let frac = l as f32 / layers as f32;
                    let expand = base_blur * frac;
                    let alpha = ((self.shadow_opacity / layers as f32) * 180.0 * (1.15 - frac * 0.5))
                        .clamp(0.0, 255.0) as u8;
                    let col = egui::Color32::from_black_alpha(alpha);
                    for tile in &self.tiles {
                        let r = egui::Rect::from_min_max(
                            egui::pos2(
                                (origin_x + tile.x * unit).round() - expand,
                                (origin_y + tile.y * unit).round() + off_y - expand,
                            ),
                            egui::pos2(
                                (origin_x + (tile.x + tile.w) * unit).round() + expand,
                                (origin_y + (tile.y + tile.h) * unit).round() + off_y + expand,
                            ),
                        );
                        painter.rect_filled(r, expand * 0.4, col);
                    }
                }
            }

            let mut clicked_idx = None;

            for (i, tile) in self.tiles.iter_mut().enumerate() {
                let rect = egui::Rect::from_min_max(
                    egui::pos2(
                        (origin_x + tile.x * unit).round(),
                        (origin_y + tile.y * unit).round(),
                    ),
                    egui::pos2(
                        (origin_x + (tile.x + tile.w) * unit).round(),
                        (origin_y + (tile.y + tile.h) * unit).round(),
                    ),
                );

                let response = ui.interact(rect, ui.id().with(i), egui::Sense::click_and_drag());
                if response.clicked() {
                    clicked_idx = Some(i);
                }

                if response.dragged() && tile.photo_idx.is_some() {
                    let delta = response.drag_delta();
                    tile.pan_x -= delta.x / (rect.width() * tile.zoom);
                    tile.pan_y -= delta.y / (rect.height() * tile.zoom);
                }

                if response.hovered() && tile.photo_idx.is_some() {
                    let scroll = ctx.input(|inp| inp.smooth_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        tile.zoom = (tile.zoom + scroll * 0.003).clamp(1.0, 3.5);
                    }
                }

                let is_selected = self.selected_tile == Some(i);

                if let Some(p_idx) = tile.photo_idx {
                    if let Some(photo) = self.photos.get(p_idx) {
                        let tile_aspect = rect.width() / rect.height();
                        let uv = compute_uv(photo.aspect, tile_aspect, tile.zoom, tile.pan_x, tile.pan_y);
                        painter.image(photo.texture.id(), rect, uv, egui::Color32::WHITE);
                    }
                } else {
                    let fill = if tile.is_large {
                        egui::Color32::from_rgb(45, 45, 52)
                    } else {
                        egui::Color32::from_rgb(60, 60, 70)
                    };
                    painter.rect_filled(rect, 0.0, fill);
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", i + 1),
                        egui::FontId::proportional((unit * 0.35).max(8.0)),
                        egui::Color32::LIGHT_GRAY,
                    );
                }

                painter.rect_stroke(
                    rect,
                    0.0,
                    egui::Stroke::new(
                        if is_selected { self.border_width + 2.0 } else { self.border_width },
                        if is_selected { egui::Color32::YELLOW } else { egui::Color32::WHITE },
                    ),
                );
            }

            if self.show_safe_zones {
                if self.resolution.is_portrait() {
                    let clock_y = canvas_rect.top() + canvas_h * 0.16;
                    painter.text(
                        egui::pos2(canvas_rect.center().x, clock_y),
                        egui::Align2::CENTER_CENTER,
                        "14:30",
                        egui::FontId::proportional(canvas_w * 0.17),
                        egui::Color32::from_white_alpha(150),
                    );
                    painter.text(
                        egui::pos2(canvas_rect.center().x, clock_y + canvas_w * 0.12),
                        egui::Align2::CENTER_CENTER,
                        "Freitag, 11. Dezember",
                        egui::FontId::proportional(canvas_w * 0.045),
                        egui::Color32::from_white_alpha(130),
                    );
                    let bar_w = canvas_w * 0.36;
                    let bar_h = (canvas_h * 0.008).max(3.0);
                    let bar_rect = egui::Rect::from_center_size(
                        egui::pos2(canvas_rect.center().x, canvas_rect.bottom() - canvas_h * 0.025),
                        egui::vec2(bar_w, bar_h),
                    );
                    painter.rect_filled(bar_rect, bar_h * 0.5, egui::Color32::from_white_alpha(160));
                } else {
                    let tb_h = canvas_h * 0.045;
                    let tb_rect = egui::Rect::from_min_max(
                        egui::pos2(canvas_rect.left(), canvas_rect.bottom() - tb_h),
                        canvas_rect.max,
                    );
                    painter.rect_filled(tb_rect, 0.0, egui::Color32::from_black_alpha(135));
                    painter.line_segment(
                        [tb_rect.left_top(), tb_rect.right_top()],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(110)),
                    );
                    painter.text(
                        tb_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Windows-Taskleiste (Vorschau)",
                        egui::FontId::proportional((tb_h * 0.48).max(9.0)),
                        egui::Color32::from_white_alpha(170),
                    );

                    let icon_w = canvas_w * 0.09;
                    let icon_rect = egui::Rect::from_min_max(
                        canvas_rect.min,
                        egui::pos2(canvas_rect.left() + icon_w, canvas_rect.bottom() - tb_h),
                    );
                    painter.rect_filled(icon_rect, 0.0, egui::Color32::from_black_alpha(55));
                    painter.line_segment(
                        [icon_rect.right_top(), icon_rect.right_bottom()],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(80)),
                    );
                }
            }

            if let Some(idx) = clicked_idx {
                if self.swap_mode {
                    if let Some(src) = self.selected_tile {
                        if src != idx {
                            let tmp_photo = self.tiles[src].photo_idx;
                            self.tiles[src].photo_idx = self.tiles[idx].photo_idx;
                            self.tiles[idx].photo_idx = tmp_photo;
                            self.status_msg = format!("Feld #{} und #{} getauscht.", src + 1, idx + 1);
                        }
                    }
                    self.swap_mode = false;
                    self.selected_tile = Some(idx);
                } else {
                    self.selected_tile = Some(idx);
                }
            }
        });

        // Info-Dialog ("Über die App")
        if self.show_about {
            let mut open = true;
            egui::Window::new("Über Herz-Wallpaper-Studio")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.heading("Herz-Wallpaper-Studio");
                    ui.label(format!("Version: v{}", APP_VERSION));
                    ui.separator();
                    ui.label(format!("Entwickler: {}", APP_AUTHOR));
                    ui.label(format!("Jahr: {}", APP_YEAR));
                    ui.label("Programmiersprache: Rust (eframe / egui)");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("GitHub:");
                        ui.hyperlink_to("Ridsnake/Herz-Collage", APP_GITHUB_URL);
                    });
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if ui.button("Schließen").clicked() {
                            self.show_about = false;
                        }
                    });
                });
            if !open {
                self.show_about = false;
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 860.0])
            .with_title("Herz-Wallpaper-Studio"),
        ..Default::default()
    };

    eframe::run_native(
        "Herz-Wallpaper-Studio",
        options,
        Box::new(|_cc| Ok(Box::new(HerzApp::default()))),
    )
}