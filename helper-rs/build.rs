use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let product = manifest.join("../product.json");
    println!("cargo:rerun-if-changed={}", product.display());
    let text = fs::read_to_string(&product).unwrap_or_else(|_| {
        r#"{"name":"FPSTune","exeName":"FPSTune.exe","siteOrigin":"https://fpstune.erod.dev"}"#.into()
    });
    let name = json_string(&text, "name").unwrap_or_else(|| "FPSTune".into());
    let exe = json_string(&text, "exeName").unwrap_or_else(|| "FPSTune.exe".into());
    let origin = json_string(&text, "siteOrigin").unwrap_or_else(|| "https://fpstune.erod.dev".into());
    let hash = format!("{exe}.sha256");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("brand_generated.rs");
    fs::write(
        out,
        format!(
            "pub const PRODUCT_NAME: &str = {name:?};\npub const EXE_FILE_NAME: &str = {exe:?};\npub const EXE_HASH_FILE_NAME: &str = {hash:?};\npub const SITE_ORIGIN: &str = {origin:?};\npub const DATA_DIR_NAME: &str = \"RodTune\";\n"
        ),
    )
    .unwrap();

    let icon = manifest.join("assets/app.ico");
    if icon.exists() {
        println!("cargo:rerun-if-changed={}", icon.display());
        if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
            let rc = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app.rc");
            let _ = fs::write(&rc, format!("1 ICON \"{}\"\n", icon.display().to_string().replace('\\', "/")));
        }
    }
}

fn json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = text.find(&needle)?;
    let after = &text[idx + needle.len()..];
    let colon = after.find(':')?;
    let rest = after[colon + 1..].trim();
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')?;
    Some(rest[start..start + end].to_string())
}
