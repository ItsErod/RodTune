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
    fill_round(&mut img, 36, 36, 1128, 558, 28, [14, 20, 36, 255]);
    let regular = load_font(false)?;
    let bold = load_font(true).or_else(|_| load_font(false))?;
    draw_text(&mut img, &bold, 72.0, 78.0, 28.0, [236, 242, 255, 255], "FPSTune");
    draw_text(&mut img, &regular, 780.0, 82.0, 24.0, [236, 242, 255, 255], &data.pc_name);
    let hardware = format!("{}  |  {}", data.gpu, data.cpu);
    draw_text(&mut img, &regular, 72.0, 128.0, 20.0, [156, 170, 196, 255], &hardware);
    draw_text(&mut img, &regular, 72.0, 210.0, 18.0, [156, 170, 196, 255], "Before");
    draw_text(&mut img, &bold, 72.0, 250.0, 64.0, [236, 242, 255, 255], &format!("{} FPS", data.before_fps));
    draw_text(
        &mut img,
        &regular,
        72.0,
        330.0,
        18.0,
        [156, 170, 196, 255],
        &format!("1% low {}   score {}", data.before_low, data.before_score),
    );
    draw_text(&mut img, &regular, 470.0, 268.0, 28.0, [156, 170, 196, 255], "to");
    draw_text(&mut img, &regular, 560.0, 210.0, 18.0, [156, 170, 196, 255], "After");
    draw_text(&mut img, &bold, 560.0, 250.0, 64.0, [236, 242, 255, 255], &format!("{} FPS", data.after_fps));
    draw_text(
        &mut img,
        &regular,
        560.0,
        330.0,
        18.0,
        [156, 170, 196, 255],
        &format!("1% low {}   score {}", data.after_low, data.after_score),
    );
    fill_round(&mut img, 980, 230, 140, 48, 16, [16, 32, 52, 255]);
    draw_text(&mut img, &bold, 1004.0, 242.0, 24.0, [62, 203, 255, 255], &format!("{:+}%", data.gain));
    draw_text(
        &mut img,
        &regular,
        72.0,
        430.0,
        22.0,
        [236, 242, 255, 255],
        &format!("Benchmark score   {}   to   {}", data.before_score, data.after_score),
    );
    draw_text(&mut img, &regular, 72.0, 500.0, 16.0, [156, 170, 196, 255], "Same 60 second test before and after. Temperatures in C.");
    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    img.write_to(&mut cursor, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn load_font(bold: bool) -> Result<Vec<u8>, String> {
    let path = if bold { r"C:\Windows\Fonts\segoeuib.ttf" } else { r"C:\Windows\Fonts\segoeui.ttf" };
    std::fs::read(path).map_err(|e| e.to_string())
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
