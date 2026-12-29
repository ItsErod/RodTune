pub const FIRMWARE_TRICK: &str =
    "If the PC boots too fast to mash keys, use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.";

pub const BRAND_IDS: &[&str] = &["asus", "msi", "gigabyte", "asrock", "dell", "hp", "lenovo", "acer", "oem", "generic"];

pub fn detect_vendor(manufacturer: &str, product: &str) -> String {
    let text = format!("{manufacturer} {product}").to_ascii_lowercase();
    if text.contains("asus") || text.contains("asustek") || text.contains("rog") || text.contains("tuf") || text.contains("strix") {
        return "asus".into();
    }
    if text.contains("msi") || text.contains("micro-star") || text.contains("micro star") {
        return "msi".into();
    }
    if text.contains("gigabyte") || text.contains("aorus") {
        return "gigabyte".into();
    }
    if text.contains("asrock") {
        return "asrock".into();
    }
    if text.contains("dell") || text.contains("alienware") {
        return "dell".into();
    }
    if text.contains("hewlett") || text.contains("hp ") || text.starts_with("hp") || text.contains("omen") || text.contains(" hp") {
        return "hp".into();
    }
    if text.contains("lenovo") || text.contains("legion") {
        return "lenovo".into();
    }
    if text.contains("acer") || text.contains("predator") {
        return "acer".into();
    }
    if text.contains("biostar") || text.contains("evga") {
        return "oem".into();
    }
    "generic".into()
}

pub fn brand_label(brand: &str) -> &'static str {
    match brand {
        "asus" => "ASUS",
        "msi" => "MSI",
        "gigabyte" => "Gigabyte / AORUS",
        "asrock" => "ASRock",
        "dell" => "Dell / Alienware",
        "hp" => "HP",
        "lenovo" => "Lenovo",
        "acer" => "Acer",
        "oem" => "Prebuilt / other",
        _ => "Other boards",
    }
}

pub fn bios_key(brand: &str) -> &'static str {
    match brand {
        "asus" => "Del or F2",
        "msi" => "Del",
        "gigabyte" => "Del",
        "asrock" => "F2 or Del",
        "dell" => "F2",
        "hp" => "F10, or Esc then F10",
        "lenovo" => "F1 or F2, or the Novo button",
        "acer" => "F2 or Del",
        _ => "Del or F2",
    }
}

pub fn guide_body(topic: &str, brand: &str) -> String {
    let key = bios_key(brand);
    let steps = match topic {
        "xmp" => match brand {
            "asus" => "On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit.",
            "msi" => "On EZ Mode, enable A-XMP or EXPO.",
            "gigabyte" => "On Easy Mode, enable X.M.P. or EXPO.",
            "asrock" => "Open OC Tweaker, DRAM Profile Configuration, and choose XMP or EXPO.",
            "dell" => "Open Memory or Performance and enable XMP or the memory profile if the menu shows it. Some Alienware boards lock this.",
            "hp" => "Open Advanced or Performance and look for XMP or Memory Profile. Many HP BIOS menus hide it.",
            "lenovo" => "Open Configuration or Advanced and look for Memory Profile, XMP, or EXPO. Legion boards sometimes show it under Overclocking.",
            "acer" => "Open Advanced or OC and enable XMP or EXPO if the option is present.",
            _ => "Find XMP, EXPO, or DOCP and enable the kit profile.",
        },
        "rebar" => match brand {
            "asus" => "Press F7 for Advanced Mode. Open Advanced, PCI Subsystem Settings, and enable Above 4G Decoding and Re-Size BAR Support.",
            "msi" => "Press F7 for Advanced. Open Settings, Advanced, PCIe/PCI Subsystem Settings, and enable Above 4G Memory and Re-Size BAR Support.",
            "gigabyte" => "Press F2 for Advanced. Open Settings, IO Ports, and set Above 4G Decoding and Re-Size BAR Support to Enabled.",
            "asrock" => "Open Advanced, PCI Configuration, and enable Above 4G Decoding and C.A.M.",
            "dell" => "Look under Video, Performance, or Advanced for Above 4G Decoding and Resizable BAR. Some Dell BIOS menus lock these.",
            "hp" => "Look under Advanced or Device Options for Above 4G Decoding and Resizable BAR.",
            "lenovo" => "Look under Devices, Video, or Advanced for Above 4G Decoding and Resizable BAR.",
            "acer" => "Look under Advanced or PCI for Above 4G Decoding and Resizable BAR.",
            _ => "Enable Above 4G Decoding and Resizable BAR, Smart Access Memory, or Re-Size BAR.",
        },
        "curve" => match brand {
            "asus" => "Press F7. Open Ai Tweaker or Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time.",
            "msi" => "Press F7. Open OC, Advanced CPU Configuration, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
            "gigabyte" => "Press F2. Open Tweaker or Settings, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
            "asrock" => "Open Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
            _ => "If AMD Overclocking is visible, open Precision Boost Overdrive and Curve Optimizer. Many OEM BIOS menus hide it. RodTune will not change this for you. A milder start is about -15.",
        },
        "fans" => "Open the fan or Q-Fan, Smart Fan, or hardware monitor page. Set a smoother curve so the CPU is not stuck at a high idle temperature. RodTune does not write fan firmware.",
        _ => "",
    };
    if steps.is_empty() {
        return String::new();
    }
    format!("Enter BIOS with {key}. {steps} Save and reboot. {FIRMWARE_TRICK}")
}

pub fn guides_for(topic: &str) -> Vec<(String, String, String)> {
    BRAND_IDS
        .iter()
        .map(|id| (id.to_string(), brand_label(id).to_string(), guide_body(topic, id)))
        .filter(|item| !item.2.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_boards() {
        assert_eq!(detect_vendor("ASUSTeK COMPUTER INC.", "ROG STRIX B650"), "asus");
        assert_eq!(detect_vendor("LENOVO", "Legion"), "lenovo");
        assert_eq!(detect_vendor("Dell Inc.", "Alienware"), "dell");
        assert_eq!(detect_vendor("HP", "OMEN"), "hp");
        assert!(bios_key("msi").contains("Del"));
        assert!(guides_for("xmp").iter().any(|g| g.0 == "msi"));
    }
}
