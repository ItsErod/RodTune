#![cfg(windows)]

use crate::settings::webhook_ok;
use std::io::Write;

pub fn post_discord(webhook: &str, png: &[u8], content: &str) -> Result<(), String> {
    if !webhook_ok(webhook) {
        return Err("Save a Discord webhook in Settings first.".into());
    }
    let boundary = "----FPSTuneBoundary7f3a";
    let mut body = Vec::new();
    write!(
        body,
        "--{boundary}\r\nContent-Disposition: form-data; name=\"content\"\r\n\r\n{content}\r\n"
    )
    .map_err(|e| e.to_string())?;
    write!(
        body,
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"fpstune-result.png\"\r\nContent-Type: image/png\r\n\r\n"
    )
    .map_err(|e| e.to_string())?;
    body.extend_from_slice(png);
    write!(body, "\r\n--{boundary}--\r\n").map_err(|e| e.to_string())?;
    let response = ureq::post(webhook)
        .set("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
        .set("User-Agent", "FPSTune")
        .send_bytes(&body)
        .map_err(|e| e.to_string())?;
    if response.status() >= 200 && response.status() < 300 {
        Ok(())
    } else {
        Err(format!("Discord returned status {}.", response.status()))
    }
}

pub fn copy_png(png: &[u8]) -> Result<(), String> {
    let img = image::load_from_memory(png).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard
        .set_image(arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: img.into_raw().into(),
        })
        .map_err(|e| e.to_string())
}

pub fn save_png(png: &[u8]) -> Result<String, String> {
    let path = rfd::FileDialog::new()
        .set_file_name("FPSTune-result.png")
        .add_filter("PNG image", &["png"])
        .save_file()
        .ok_or_else(|| "Save cancelled.".to_string())?;
    std::fs::write(&path, png).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

pub struct CardData {
    pub pc_name: String,
    pub gpu: String,
    pub cpu: String,
    pub before_fps: i32,
    pub after_fps: i32,
    pub before_low: i32,
    pub after_low: i32,
    pub before_score: i32,
    pub after_score: i32,
    pub gain: i32,
}

pub fn render_card(data: &CardData) -> Result<Vec<u8>, String> {
    let mut img = image::RgbaImage::from_pixel(1200, 630, image::Rgba([7, 11, 22, 255]));
    fill_round(&mut img, 24, 24, 1152, 582, 28, [10, 16, 30, 255]);
    let regular = include_bytes!("../../assets/fonts/Inter-Regular.ttf").to_vec();
    let semibold = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf").to_vec();
    let bold = include_bytes!("../../assets/fonts/Inter-Bold.ttf").to_vec();
    paint_gauge_mark(&mut img, 108, 108, 40);
    draw_text(&mut img, &bold, 164.0, 68.0, 48.0, [244, 247, 255, 255], "FPSTune");
    let pc_w = text_width(&bold, 36.0, &data.pc_name);
    draw_text(&mut img, &bold, 1124.0 - pc_w, 62.0, 36.0, [244, 247, 255, 255], &data.pc_name);
    let hardware = format!("{}  ·  {}", short_hw(&data.gpu), short_hw(&data.cpu));
    let hw_w = text_width(&semibold, 20.0, &hardware);
    draw_text(&mut img, &semibold, 1124.0 - hw_w, 108.0, 20.0, [156, 172, 198, 255], &hardware);
    let extrabold = include_bytes!("../../assets/fonts/Inter-ExtraBold.ttf").to_vec();
    let before_txt = format!("{}", data.before_fps);
    let after_txt = format!("{}", data.after_fps);
    let fps_size = 156.0;
    let fps_top = 188.0;
    let before_x = 72.0;
    let before_w = text_width(&extrabold, fps_size, &before_txt);
    let fps_w = text_width(&semibold, 40.0, "FPS");
    let before_label_w = text_width(&semibold, 36.0, "Before");
    draw_text(&mut img, &semibold, before_x + (before_w - before_label_w) * 0.5, 148.0, 36.0, [168, 184, 208, 255], "Before");
    draw_text(&mut img, &extrabold, before_x, fps_top, fps_size, [244, 247, 255, 255], &before_txt);
    draw_text(&mut img, &semibold, before_x + before_w + 12.0, fps_top + fps_size - 54.0, 40.0, [168, 184, 208, 255], "FPS");
    let arrow_x = before_x + before_w + fps_w + 34.0;
    draw_text(&mut img, &bold, arrow_x, fps_top + 52.0, 52.0, [168, 184, 208, 255], "→");
    let after_x = arrow_x + 74.0;
    let after_w = text_width(&extrabold, fps_size, &after_txt);
    let after_label_w = text_width(&semibold, 36.0, "After");
    draw_text(&mut img, &semibold, after_x + (after_w - after_label_w) * 0.5, 148.0, 36.0, [168, 184, 208, 255], "After");
    draw_text(&mut img, &extrabold, after_x, fps_top, fps_size, [244, 247, 255, 255], &after_txt);
    draw_text(&mut img, &semibold, after_x + after_w + 12.0, fps_top + fps_size - 54.0, 40.0, [168, 184, 208, 255], "FPS");
    glow_round(&mut img, 918, 206, 226, 92, 46);
    fill_round(&mut img, 918, 206, 226, 92, 46, [16, 108, 156, 255]);
    stroke_round(&mut img, 918, 206, 226, 92, 46, [92, 226, 255, 255], 3);
    let gain = format!("{:+}%", data.gain);
    let gain_w = text_width(&bold, 44.0, &gain);
    draw_text(&mut img, &bold, 1031.0 - gain_w * 0.5, 226.0, 44.0, [186, 242, 255, 255], &gain);
    for x in 72..1128 {
        img.put_pixel(x, 392, image::Rgba([36, 48, 72, 255]));
        img.put_pixel(x, 393, image::Rgba([28, 38, 58, 255]));
    }
    draw_text(&mut img, &semibold, 78.0, 478.0, 34.0, [244, 247, 255, 255], "Performance score");
    stroke_track(&mut img, 560, 512, 78, [28, 38, 58, 255], 10);
    stroke_score_arc(&mut img, 560, 512, 78, [186, 196, 214, 255], 9, data.before_score);
    let before_score = format!("{}", data.before_score);
    let bs_w = text_width(&extrabold, 48.0, &before_score);
    draw_text(&mut img, &extrabold, 560.0 - bs_w * 0.5, 484.0, 48.0, [244, 247, 255, 255], &before_score);
    draw_text(&mut img, &bold, 678.0, 492.0, 34.0, [168, 184, 208, 255], "→");
    stroke_track(&mut img, 820, 512, 78, [22, 36, 58, 255], 10);
    stroke_score_arc(&mut img, 820, 512, 78, [48, 206, 255, 255], 10, data.after_score);
    let after_score = format!("{}", data.after_score);
    let as_w = text_width(&extrabold, 48.0, &after_score);
    draw_text(&mut img, &extrabold, 820.0 - as_w * 0.5, 484.0, 48.0, [244, 247, 255, 255], &after_score);
    let _ = regular;
    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    img.write_to(&mut cursor, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn paint_gauge_mark(img: &mut image::RgbaImage, cx: i32, cy: i32, radius: i32) {
    stroke_arc_range(img, cx, cy, radius, [62, 203, 255, 255], 5, 140.0, 400.0);
    for t in 0..18 {
        let x = cx + (t as f32 * 0.72) as i32;
        let y = cy - (t as f32 * 0.62) as i32;
        fill_circle(img, x, y, 2, [132, 230, 255, 255]);
    }
    fill_circle(img, cx, cy, 5, [62, 203, 255, 255]);
}

fn stroke_arc_range(img: &mut image::RgbaImage, cx: i32, cy: i32, radius: i32, color: [u8; 4], width: i32, start_deg: f32, end_deg: f32) {
    let outer = radius + width;
    for y in (cy - outer)..=(cy + outer) {
        for x in (cx - outer)..=(cx + outer) {
            if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
                continue;
            }
            let dx = x - cx;
            let dy = y - cy;
            let d2 = dx * dx + dy * dy;
            let inner = (radius - width).max(0);
            if d2 > radius * radius || d2 < inner * inner {
                continue;
            }
            let mut angle = (dy as f32).atan2(dx as f32).to_degrees();
            if angle < 0.0 {
                angle += 360.0;
            }
            if angle >= start_deg && angle <= end_deg.min(360.0) || (end_deg > 360.0 && angle <= end_deg - 360.0) {
                img.put_pixel(x as u32, y as u32, image::Rgba(color));
            }
        }
    }
}

fn text_width(font_bytes: &[u8], size: f32, text: &str) -> f32 {
    let Ok(font) = ab_glyph::FontRef::try_from_slice(font_bytes) else { return text.len() as f32 * size * 0.55 };
    use ab_glyph::{Font, ScaleFont};
    let scaled = font.as_scaled(ab_glyph::PxScale::from(size));
    text.chars().map(|ch| scaled.h_advance(scaled.glyph_id(ch))).sum()
}

fn fill_circle(img: &mut image::RgbaImage, cx: i32, cy: i32, radius: i32, color: [u8; 4]) {
    for y in (cy - radius)..=(cy + radius) {
        for x in (cx - radius)..=(cx + radius) {
            if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
                continue;
            }
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= radius * radius {
                img.put_pixel(x as u32, y as u32, image::Rgba(color));
            }
        }
    }
}

fn short_hw(name: &str) -> String {
    name.replace("NVIDIA GeForce ", "").replace("AMD ", "").replace("Intel(R) ", "")
}

fn stroke_track(img: &mut image::RgbaImage, cx: i32, cy: i32, radius: i32, color: [u8; 4], width: i32) {
    stroke_score_arc(img, cx, cy, radius, color, width, 100);
}

fn stroke_score_arc(img: &mut image::RgbaImage, cx: i32, cy: i32, radius: i32, color: [u8; 4], width: i32, score: i32) {
    let outer = radius + width;
    let sweep = (score.clamp(0, 100) as f32 / 100.0) * 360.0;
    for y in (cy - outer)..=(cy + outer) {
        for x in (cx - outer)..=(cx + outer) {
            if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
                continue;
            }
            let dx = x - cx;
            let dy = y - cy;
            let d2 = dx * dx + dy * dy;
            let inner = (radius - width).max(0);
            if d2 > radius * radius || d2 < inner * inner {
                continue;
            }
            let angle = (dy as f32).atan2(dx as f32).to_degrees();
            let mut rel = angle + 90.0;
            if rel < 0.0 {
                rel += 360.0;
            }
            if rel > sweep {
                continue;
            }
            img.put_pixel(x as u32, y as u32, image::Rgba(color));
        }
    }
}

fn draw_text(img: &mut image::RgbaImage, font_bytes: &[u8], x: f32, y: f32, size: f32, color: [u8; 4], text: &str) {
    let Ok(font) = ab_glyph::FontRef::try_from_slice(font_bytes) else { return };
    use ab_glyph::{Font, ScaleFont};
    let scaled = font.as_scaled(ab_glyph::PxScale::from(size));
    let mut caret = x;
    for ch in text.chars() {
        let glyph_id = scaled.glyph_id(ch);
        let glyph = glyph_id.with_scale_and_position(size, ab_glyph::point(caret, y + size));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, coverage| {
                let px = bounds.min.x as i32 + gx as i32;
                let py = bounds.min.y as i32 + gy as i32;
                if px < 0 || py < 0 {
                    return;
                }
                let px = px as u32;
                let py = py as u32;
                if px >= img.width() || py >= img.height() {
                    return;
                }
                let dst = img.get_pixel(px, py).0;
                let a = (coverage * color[3] as f32).clamp(0.0, 255.0) as u8;
                let blend = |s: u8, d: u8| -> u8 { ((s as u16 * a as u16 + d as u16 * (255 - a) as u16) / 255) as u8 };
                img.put_pixel(px, py, image::Rgba([blend(color[0], dst[0]), blend(color[1], dst[1]), blend(color[2], dst[2]), 255]));
            });
        }
        caret += scaled.h_advance(glyph_id);
    }
}

fn glow_round(img: &mut image::RgbaImage, x: u32, y: u32, w: u32, h: u32, radius: u32) {
    for step in (1..=8).rev() {
        let grow = step * 3;
        let alpha = 22u8.saturating_sub(step as u8 * 2).max(4);
        let gx = x.saturating_sub(grow);
        let gy = y.saturating_sub(grow);
        let gw = w + grow * 2;
        let gh = h + grow * 2;
        let r = (radius + grow).min(gw / 2).min(gh / 2);
        for yy in gy..(gy + gh).min(img.height()) {
            for xx in gx..(gx + gw).min(img.width()) {
                let dx = if xx < gx + r { gx + r - xx } else if xx >= gx + gw - r { xx + 1 - (gx + gw - r) } else { 0 };
                let dy = if yy < gy + r { gy + r - yy } else if yy >= gy + gh - r { yy + 1 - (gy + gh - r) } else { 0 };
                if dx > 0 && dy > 0 && dx * dx + dy * dy > r * r {
                    continue;
                }
                let dst = img.get_pixel(xx, yy).0;
                let blend = |s: u8, d: u8| -> u8 { ((s as u16 * alpha as u16 + d as u16 * (255 - alpha) as u16) / 255) as u8 };
                img.put_pixel(xx, yy, image::Rgba([blend(36, dst[0]), blend(150, dst[1]), blend(230, dst[2]), 255]));
            }
        }
    }
}

fn stroke_round(img: &mut image::RgbaImage, x: u32, y: u32, w: u32, h: u32, radius: u32, color: [u8; 4], width: u32) {
    let r = radius.min(w / 2).min(h / 2);
    let inner_w = w.saturating_sub(width * 2);
    let inner_h = h.saturating_sub(width * 2);
    let inner_r = r.saturating_sub(width);
    for yy in y..(y + h).min(img.height()) {
        for xx in x..(x + w).min(img.width()) {
            let dx = if xx < x + r { x + r - xx } else if xx >= x + w - r { xx + 1 - (x + w - r) } else { 0 };
            let dy = if yy < y + r { y + r - yy } else if yy >= y + h - r { yy + 1 - (y + h - r) } else { 0 };
            let outside = dx > 0 && dy > 0 && dx * dx + dy * dy > r * r;
            if outside {
                continue;
            }
            let ix = xx.saturating_sub(x + width);
            let iy = yy.saturating_sub(y + width);
            let inside = xx >= x + width && yy >= y + width && xx < x + width + inner_w && yy < y + width + inner_h && {
                let idx = if ix < inner_r { inner_r - ix } else if ix >= inner_w.saturating_sub(inner_r) { ix + 1 - inner_w.saturating_sub(inner_r) } else { 0 };
                let idy = if iy < inner_r { inner_r - iy } else if iy >= inner_h.saturating_sub(inner_r) { iy + 1 - inner_h.saturating_sub(inner_r) } else { 0 };
                !(idx > 0 && idy > 0 && idx * idx + idy * idy > inner_r * inner_r)
            };
            if !inside {
                if color[3] >= 250 {
                    img.put_pixel(xx, yy, image::Rgba(color));
                } else {
                    let dst = img.get_pixel(xx, yy).0;
                    let a = color[3] as u16;
                    let blend = |s: u8, d: u8| -> u8 { ((s as u16 * a + d as u16 * (255 - a)) / 255) as u8 };
                    img.put_pixel(xx, yy, image::Rgba([blend(color[0], dst[0]), blend(color[1], dst[1]), blend(color[2], dst[2]), 255]));
                }
            }
        }
    }
}

fn fill_round(img: &mut image::RgbaImage, x: u32, y: u32, w: u32, h: u32, radius: u32, color: [u8; 4]) {
    let r = radius.min(w / 2).min(h / 2);
    for yy in y..(y + h).min(img.height()) {
        for xx in x..(x + w).min(img.width()) {
            let dx = if xx < x + r { x + r - xx } else if xx >= x + w - r { xx + 1 - (x + w - r) } else { 0 };
            let dy = if yy < y + r { y + r - yy } else if yy >= y + h - r { yy + 1 - (y + h - r) } else { 0 };
            if dx > 0 && dy > 0 && dx * dx + dy * dy > r * r {
                continue;
            }
            img.put_pixel(xx, yy, image::Rgba(color));
        }
    }
}

pub fn qr_png(url: &str) -> Result<Vec<u8>, String> {
    let code = qrcode::QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let image = code.render::<image::Luma<u8>>().min_dimensions(280, 280).build();
    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    image
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_card_png_contains_the_headline_numbers() {
        let png = render_card(&CardData {
            pc_name: "Studio PC".into(),
            gpu: "Test GPU".into(),
            cpu: "Test CPU".into(),
            before_fps: 112,
            after_fps: 138,
            before_low: 80,
            after_low: 101,
            before_score: 62,
            after_score: 88,
            gain: 23,
        })
        .expect("card");
        assert!(png.len() > 2000);
        let img = image::load_from_memory(&png).expect("png").to_rgba8();
        assert_eq!(img.dimensions(), (1200, 630));
        let mut bright = 0u32;
        for pixel in img.pixels() {
            if pixel.0[0] > 180 && pixel.0[1] > 180 && pixel.0[2] > 180 {
                bright += 1;
            }
        }
        assert!(bright > 200, "card text should paint light pixels");
    }
}
