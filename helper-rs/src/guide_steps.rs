//! Phone-friendly BIOS guide steps. One short sentence per screen.

use crate::bios;

#[derive(Debug, Clone)]
pub struct GuideStep {
    pub title: String,
    pub sentence: String,
    pub diagram: String,
}

pub fn steps(topic: &str, brand: &str) -> Vec<GuideStep> {
    let key = bios::bios_key(brand);
    let brand_label = bios::brand_label(brand);
    let mut out = vec![GuideStep {
        title: "Enter BIOS".into(),
        sentence: format!("Restart and tap {key} until the {brand_label} BIOS screen appears."),
        diagram: "boot-key".into(),
    }];
    match topic {
        "rebar" => out.extend(rebar_steps(brand)),
        "secureboot" => out.extend(secure_boot_steps(brand)),
        _ => out.extend(xmp_steps(brand)),
    }
    out.push(GuideStep {
        title: "Save and leave".into(),
        sentence: "Save the change, then exit BIOS so Windows can start again.".into(),
        diagram: "save-exit".into(),
    });
    out
}

fn xmp_steps(brand: &str) -> Vec<GuideStep> {
    match brand {
        "asus" => vec![
            step("Open EZ Mode", "Stay on EZ Mode if you see it. The memory profile control is on that first screen.", "asus-ez"),
            step("Open Ai Overclock Tuner", "Open Ai Overclock Tuner, the same control some boards call D.O.C.P. or EXPO.", "asus-aico"),
            step("Pick the kit profile", "Choose the XMP, EXPO, or D.O.C.P. profile that matches the RAM kit.", "asus-profile"),
        ],
        "msi" => vec![
            step("Stay on EZ Mode", "MSI EZ Mode shows the memory buttons along the top.", "msi-ez"),
            step("Turn on A-XMP or EXPO", "Tap A-XMP or EXPO so it switches from Off to the kit profile.", "msi-axmp"),
        ],
        "gigabyte" => vec![
            step("Stay on Easy Mode", "Gigabyte Easy Mode shows X.M.P. or EXPO near the memory info.", "gigabyte-easy"),
            step("Enable X.M.P. or EXPO", "Set X.M.P. or EXPO to the profile for this RAM kit.", "gigabyte-xmp"),
        ],
        "asrock" => vec![
            step("Open OC Tweaker", "Open the OC Tweaker tab.", "asrock-oc"),
            step("Open DRAM profile", "Open DRAM Profile Configuration.", "asrock-dram"),
            step("Choose XMP or EXPO", "Pick the XMP or EXPO profile that matches the kit.", "asrock-profile"),
        ],
        _ => vec![step(
            "Find the memory profile",
            "Look for XMP, EXPO, or DOCP and enable the kit profile.",
            "generic-xmp",
        )],
    }
}

fn rebar_steps(brand: &str) -> Vec<GuideStep> {
    match brand {
        "asus" => vec![
            step("Open Advanced Mode", "Press F7 to open Advanced Mode.", "asus-f7"),
            step("Open PCI settings", "Open Advanced, then PCI Subsystem Settings.", "asus-pci"),
            step("Turn both options on", "Enable Above 4G Decoding and Re-Size BAR Support.", "asus-rebar"),
        ],
        "msi" => vec![
            step("Open Advanced", "Press F7 for Advanced mode.", "msi-f7"),
            step("Open PCIe settings", "Open Settings, Advanced, then PCIe/PCI Subsystem Settings.", "msi-pci"),
            step("Turn both options on", "Enable Above 4G Memory and Re-Size BAR Support.", "msi-rebar"),
        ],
        "gigabyte" => vec![
            step("Open Advanced", "Press F2 for Advanced mode.", "gigabyte-f2"),
            step("Open IO Ports", "Open Settings, then IO Ports.", "gigabyte-io"),
            step("Turn both options on", "Set Above 4G Decoding and Re-Size BAR Support to Enabled.", "gigabyte-rebar"),
        ],
        "asrock" => vec![
            step("Open Advanced", "Open the Advanced tab.", "asrock-adv"),
            step("Open PCI Configuration", "Open PCI Configuration.", "asrock-pci"),
            step("Turn both options on", "Enable Above 4G Decoding and C.A.M.", "asrock-rebar"),
        ],
        _ => vec![step(
            "Find Resizable BAR",
            "Enable Above 4G Decoding and Resizable BAR if the menu shows them.",
            "generic-rebar",
        )],
    }
}

fn secure_boot_steps(brand: &str) -> Vec<GuideStep> {
    let path = match brand {
        "asus" => "Open Boot, then Secure Boot.",
        "msi" => "Open Settings, Security, then Secure Boot.",
        "gigabyte" => "Open Boot, then Secure Boot.",
        "asrock" => "Open Security, then Secure Boot.",
        _ => "Open the Boot or Security page and find Secure Boot.",
    };
    vec![
        step("Find Secure Boot", path, "secure-boot"),
        step("Leave Windows keys", "If Secure Boot is off and you want it on, use the standard Windows keys. FPSTune never writes BIOS settings.", "secure-keys"),
    ]
}

fn step(title: &str, sentence: &str, diagram: &str) -> GuideStep {
    GuideStep {
        title: title.into(),
        sentence: sentence.into(),
        diagram: diagram.into(),
    }
}

pub fn guide_url(topic: &str, brand: &str) -> String {
    format!("{}/g/{}?brand={}", crate::brand::SITE_ORIGIN, topic, brand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asus_xmp_has_one_sentence_steps() {
        let steps = steps("xmp", "asus");
        assert!(steps.len() >= 4);
        assert!(steps.iter().all(|s| !s.sentence.contains('\n')));
        assert!(steps.iter().any(|s| s.sentence.contains("Ai Overclock Tuner")));
    }

    #[test]
    fn guide_url_uses_download_site() {
        let url = guide_url("xmp", "msi");
        assert!(url.contains("/g/xmp?brand=msi"));
        assert!(url.starts_with("https://"));
    }
}
