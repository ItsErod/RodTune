pub fn anti_cheat_protected(text: &str) -> bool {
    const TOKENS: &[&str] = &[
        "vanguard", "vgk", "vgc", "vgtray", "easyanticheat", "easy anti-cheat", "eac", "beservice", "bedaisy",
        "battleye", "battl eye", "faceit", "javelin", "ricochet", "atvi-randgrid", "randgrid", "mhyprot",
        "nprotect", "xigncode", "punkbuster", "pnkbstra", "equ8", "wellbia", "xhunter", "gameguard",
    ];
    let hay = text.to_ascii_lowercase();
    TOKENS.iter().any(|t| hay.contains(t))
}

const CLOSE_ALLOW: &[&str] = &[
    "nvsphelper64", "nvidia share", "nvidia overlay", "nvidia overlay.exe", "amdrsserv", "amdrssrcext",
    "gamebar", "gamebarftw", "xboxgamebar", "gamebarftserver",
];

const NEVER_CLOSE: &[&str] = &[
    "discord", "discordcanary", "discordptb", "discordsystemhelper", "steam", "steamwebhelper",
    "epicgameslauncher", "epicwebhelper", "battle.net", "battle.net helper", "eadesktop", "eabackgroundservice",
    "upc", "ubisoftconnect", "spotify", "chrome", "msedge", "firefox", "brave", "opera", "obs", "obs64",
    "lghub", "razer", "icue", "wallpaper32", "wallpaper64",
];

pub fn never_close(process_name: &str) -> bool {
    let name = process_name.trim().to_ascii_lowercase();
    if name.is_empty() {
        return true;
    }
    NEVER_CLOSE.iter().any(|token| name == *token || name.starts_with(token))
}

pub fn can_close_overlay(process_name: &str, has_visible_window: bool) -> bool {
    if process_name.trim().is_empty() || has_visible_window {
        return false;
    }
    if anti_cheat_protected(process_name) || never_close(process_name) {
        return false;
    }
    let name = process_name.trim().to_ascii_lowercase();
    CLOSE_ALLOW.iter().any(|allowed| name == *allowed || name == format!("{allowed}.exe"))
}

pub fn overlay_match(process_name: &str) -> Option<(&'static str, &'static str, bool)> {
    if process_name.trim().is_empty() || anti_cheat_protected(process_name) {
        return None;
    }
    let hay = process_name.to_ascii_lowercase();
    const APPS: &[(&str, &str, &str)] = &[
        ("nvsphelper64", "NVIDIA Share helper", "A small NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("nvidia share", "NVIDIA Share helper", "A small NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("nvidia overlay", "NVIDIA overlay helper", "A small NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("amdrsserv", "AMD overlay helper", "A small AMD overlay helper. Safe to close for this session if you tick it."),
        ("amdrssrcext", "AMD overlay helper", "A small AMD overlay helper. Safe to close for this session if you tick it."),
        ("gamebar", "Xbox Game Bar overlay", "Xbox Game Bar overlay helper. Safe to close for this session if you tick it."),
        ("xboxgamebar", "Xbox Game Bar overlay", "Xbox Game Bar overlay helper. Safe to close for this session if you tick it."),
        ("discord", "Discord", "Turn off Discord overlay and hardware acceleration in Settings. FPSTune does not close Discord."),
        ("overwolf", "Overwolf", "Overwolf is an app you use. FPSTune does not close it."),
        ("wallpaper64", "Wallpaper Engine", "Wallpaper Engine is an app you use. FPSTune does not close it."),
        ("wallpaper32", "Wallpaper Engine", "Wallpaper Engine is an app you use. FPSTune does not close it."),
    ];
    for (token, name, note) in APPS {
        if hay.contains(token) {
            return Some((*name, *note, can_close_overlay(process_name, false)));
        }
    }
    None
}

pub struct GameInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub tokens: &'static [&'static str],
    pub tips: &'static [&'static str],
    pub settings: &'static [&'static str],
}

pub const GAMES: &[GameInfo] = &[
    GameInfo {
        id: "battlefield",
        name: "Battlefield",
        tokens: &["battlefield", "bf2042", "bf 2042", "battlefield 6"],
        tips: &[
            "Use fullscreen and the monitor's highest refresh rate.",
            "Turn on NVIDIA Reflex or AMD Anti-Lag if the game offers it.",
            "Keep Battlefield on an SSD.",
        ],
        settings: &[
            "Display mode: Fullscreen",
            "V-Sync: Off if you use G-SYNC or FreeSync",
            "Future Frame Rendering: On for higher FPS, Off if input feels delayed",
            "NVIDIA Reflex: On plus Boost on supported cards",
        ],
    },
    GameInfo {
        id: "overwatch",
        name: "Overwatch 2",
        tokens: &["overwatch"],
        tips: &[
            "Use fullscreen and the highest refresh rate.",
            "NVIDIA Reflex On is a good default on supported GPUs. AMD Anti-Lag is the AMD equivalent.",
            "Keep the install on an SSD.",
        ],
        settings: &[
            "Display Mode: Fullscreen",
            "NVIDIA Reflex: Enabled plus Boost",
            "Reduce Buffering: On",
            "VSync: Off with G-SYNC or FreeSync",
        ],
    },
    GameInfo {
        id: "marvel-rivals",
        name: "Marvel Rivals",
        tokens: &["marvel rivals", "marvelrivals"],
        tips: &[
            "Use exclusive fullscreen or a stable borderless mode, then the monitor's highest refresh rate.",
            "Let shaders precompile on first launch, and cap FPS a few frames below refresh if 1% lows hitch.",
            "Keep the game on an SSD. Shader compile stutter is worse on HDDs.",
        ],
        settings: &[
            "Display: Fullscreen",
            "VSync: Off with a refresh-rate cap a few frames below max",
            "NVIDIA Reflex: On",
        ],
    },
    GameInfo {
        id: "valorant",
        name: "Valorant",
        tokens: &["valorant"],
        tips: &[
            "Turn on Reflex if the GPU supports it, and keep Vanguard untouched.",
            "Use the highest refresh rate and disable extra overlays.",
            "Keep Multithreaded Rendering on.",
        ],
        settings: &[
            "Display Mode: Fullscreen",
            "NVIDIA Reflex Low Latency: On plus Boost",
            "Multithreaded Rendering: On",
            "VSync: Off",
        ],
    },
    GameInfo {
        id: "cs2",
        name: "CS2",
        tokens: &["counter-strike 2", "counter strike 2", "cs2"],
        tips: &[
            "Use fullscreen and the highest refresh rate.",
            "NVIDIA Reflex On plus Boost helps latency on supported GPUs. AMD Anti-Lag is the AMD equivalent.",
            "Keep the install on an SSD so map loads and 1% lows stay stable.",
        ],
        settings: &[
            "Display Mode: Fullscreen",
            "NVIDIA Reflex: Enabled plus Boost",
            "VSync: Off",
            "Boost Player Contrast: optional",
        ],
    },
    GameInfo {
        id: "apex",
        name: "Apex Legends",
        tokens: &["apex legends", "apexlegends"],
        tips: &[
            "Use fullscreen and cap FPS near refresh if the GPU spikes.",
            "Disable extra overlays that hook the game.",
            "Install Apex on an SSD. HDD installs hitch during fights.",
        ],
        settings: &[
            "Display Mode: Fullscreen",
            "VSync: Disabled",
            "NVIDIA Reflex: Enabled",
        ],
    },
    GameInfo {
        id: "fortnite",
        name: "Fortnite",
        tokens: &["fortnite"],
        tips: &[
            "In Epic Games Launcher, open Fortnite, the three dots, Options, and turn Pre-download Streamed Assets on.",
            "Clear saved game graphics with FPSTune, then let DirectX 12 finish shader caching before judging stutter. Performance Mode is the fallback if DX12 still hitches.",
            "Use the highest refresh rate and turn off unused overlays.",
            "Keep Fortnite on an SSD.",
            "If this PC has a Realtek Gaming 2.5GbE adapter, update that NIC driver and disable Energy-Efficient Ethernet. That combination is a known Fortnite stutter fix.",
        ],
        settings: &[
            "Window Mode: Fullscreen",
            "VSync: Off",
            "NVIDIA Reflex Low Latency: On",
            "Performance Mode if DX12 still hitches after shader caching",
        ],
    },
    GameInfo {
        id: "cod",
        name: "Call of Duty / Warzone",
        tokens: &["call of duty", "warzone", "cod hq", "modern warfare"],
        tips: &[
            "Use DirectX 12, then let shader precompile finish before judging stutter.",
            "Exclusive fullscreen is usually steadier than borderless if the game allows it.",
            "Keep the install on an SSD. Warzone streaming hitch is worse on HDDs.",
            "Use the highest refresh rate and a sensible FPS cap.",
        ],
        settings: &[
            "Display Mode: Fullscreen Exclusive",
            "VSync: Off",
            "NVIDIA Reflex: Enabled plus Boost",
            "Shader Quality: default, then wait for install to finish",
        ],
    },
    GameInfo {
        id: "tarkov",
        name: "Escape from Tarkov",
        tokens: &["escape from tarkov", "escapefromtarkov", "battlestate"],
        tips: &[
            "Tarkov is CPU and RAM heavy. XMP or EXPO and 32 GB help 1% lows.",
            "Install on an SSD. HDD installs hitch when streaming loot and players.",
            "Use the monitor's highest refresh rate.",
        ],
        settings: &["Screen mode: Fullscreen", "VSync: Off", "Reflex or Anti-Lag if offered"],
    },
    GameInfo {
        id: "deadlock",
        name: "Deadlock",
        tokens: &["deadlock"],
        tips: &[
            "Use the highest refresh rate and a stable FPS cap.",
            "Keep Deadlock on an SSD.",
            "Close extra launchers before ranked games.",
        ],
        settings: &["Display: Fullscreen", "VSync: Off"],
    },
    GameInfo {
        id: "r6",
        name: "Rainbow Six Siege",
        tokens: &["rainbow six", "rainbowsix", "tom clancy's rainbow"],
        tips: &[
            "Use fullscreen and the highest refresh rate.",
            "Vulkan or DirectX can differ by GPU. Keep the smoother one.",
            "Install Siege on an SSD.",
        ],
        settings: &["Display Mode: Fullscreen", "VSync: Off"],
    },
    GameInfo {
        id: "lol",
        name: "League of Legends",
        tokens: &["league of legends", "leagueoflegends"],
        tips: &[
            "Cap FPS at or near refresh for steadier frame times.",
            "Keep the client and game on an SSD.",
            "Close extra overlays before ranked.",
        ],
        settings: &["Window mode: Fullscreen", "Wait for Vertical Sync: Off", "Frame rate cap near refresh"],
    },
    GameInfo {
        id: "rocket-league",
        name: "Rocket League",
        tokens: &["rocket league", "rocketleague"],
        tips: &[
            "Use the highest refresh rate. Rocket League benefits a lot from 144 Hz and up.",
            "Keep the install on an SSD.",
            "Turn off extra overlays if input feels delayed.",
        ],
        settings: &["Display: Fullscreen", "VSync: Off", "FPS cap at or slightly below refresh"],
    },
];

pub fn match_game(text: &str) -> Option<&'static GameInfo> {
    let hay = text.to_ascii_lowercase();
    GAMES.iter().find(|g| g.tokens.iter().any(|t| hay.contains(t)))
}

const STARTUP_OFFENDERS: &[(&str, &str)] = &[
    ("riot client", "Riot Client"),
    ("riotclient", "Riot Client"),
    ("ituneshelper", "iTunes Helper"),
    ("onedrive", "Microsoft OneDrive"),
    ("epicgameslauncher", "Epic Games Launcher"),
    ("epic games launcher", "Epic Games Launcher"),
    ("eadm", "EA App"),
    ("eadesktop", "EA App"),
    ("ea app", "EA App"),
    ("battle.net", "Battle.net"),
    ("battlenet", "Battle.net"),
    ("upc.exe", "Ubisoft Connect"),
    ("ubisoft connect", "Ubisoft Connect"),
    ("steam", "Steam"),
    ("discordcanary", "Discord Canary"),
    ("discord", "Discord"),
    ("curseforge", "CurseForge"),
    ("u.gg", "U.GG"),
    ("spotify", "Spotify"),
    ("skype", "Skype"),
    ("teams", "Microsoft Teams"),
    ("ccleaner", "CCleaner"),
    ("overwolf", "Overwolf"),
    ("wallpaper engine", "Wallpaper Engine"),
    ("wallpaper32", "Wallpaper Engine"),
];

pub fn startup_locked(name: &str, command: &str, publisher: &str) -> bool {
    let hay = format!("{name} {command} {publisher}").to_ascii_lowercase();
    if anti_cheat_protected(&hay) {
        return true;
    }
    const LOCKED: &[&str] = &[
        "windows security", "securityhealth", "windows defender", "msmpeng", "smartscreen", "windefend",
        "windows\\system32", "windows\\syswow64", "microsoft\\windows defender",
    ];
    if LOCKED.iter().any(|t| hay.contains(t)) {
        return true;
    }
    const DRIVERS: &[&str] = &["driver", "nvlddmkm", "amdkmdag", "igfx"];
    DRIVERS.iter().any(|t| hay.contains(t)) && hay.contains("windows")
}

pub fn startup_essential(name: &str, command: &str, publisher: &str) -> bool {
    let hay = format!("{name} {command} {publisher}").to_ascii_lowercase();
    const ESSENTIAL: &[&str] = &[
        "windows security", "securityhealth", "realtek", "audio", "nahimic", "nvidia", "nvcontainer", "nvbackend",
        "amd software", "radeon", "logitech", "lghub", "razer", "wooting", "keychron", "fan control", "fancontrol",
        "afterburner", "rtss", "rivatuner",
    ];
    ESSENTIAL.iter().any(|t| hay.contains(t))
}

pub fn startup_offender(name: &str, command: &str) -> Option<&'static str> {
    let hay = format!("{name} {command}").to_ascii_lowercase();
    if hay.trim().is_empty() || anti_cheat_protected(&hay) || startup_essential(name, command, "") {
        return None;
    }
    for (token, label) in STARTUP_OFFENDERS {
        if word_or_long_contains(&hay, token) {
            return Some(*label);
        }
    }
    None
}

fn word_or_long_contains(hay: &str, token: &str) -> bool {
    if token.len() > 5 && hay.contains(token) {
        return true;
    }
    hay.split(|c: char| !c.is_ascii_alphanumeric() && c != '.').any(|part| part == token)
        || hay.contains(&format!(" {token} "))
        || hay.starts_with(&format!("{token} "))
        || hay.ends_with(&format!(" {token}"))
        || hay == token
}

pub fn startup_keep_by_default(name: &str, command: &str, publisher: &str) -> bool {
    startup_locked(name, command, publisher)
        || startup_essential(name, command, publisher)
        || startup_offender(name, command).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_closes_discord_or_steam() {
        assert!(!can_close_overlay("Discord", false));
        assert!(!can_close_overlay("steam", false));
        assert!(can_close_overlay("nvsphelper64", false));
        assert!(!can_close_overlay("nvsphelper64", true));
        assert!(!can_close_overlay("vgc", false));
    }

    #[test]
    fn matches_games_including_battlefield() {
        assert_eq!(match_game("VALORANT").unwrap().id, "valorant");
        assert_eq!(match_game("Battlefield 2042").unwrap().id, "battlefield");
        assert_eq!(match_game("Overwatch").unwrap().id, "overwatch");
        assert!(match_game("fortnite").unwrap().tips.iter().any(|t| t.contains("Realtek Gaming 2.5GbE")));
    }

    #[test]
    fn overlay_catalog_skips_anticheat() {
        assert!(overlay_match("wallpaper64").is_some());
        assert!(overlay_match("vgc").is_none());
    }
}
