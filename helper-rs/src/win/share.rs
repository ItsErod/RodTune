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
