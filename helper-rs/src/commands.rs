//! Fixed allowlist of commands the helper may run. The site never sends a raw command string.

#[derive(Debug, Clone, Copy)]
pub struct AllowedCommand {
    pub id: &'static str,
    pub title: &'static str,
    pub plain: &'static str,
    pub jargon_hint: &'static str,
    pub needs_admin: bool,
    pub section: &'static str,
    pub confirm: &'static str,
}

pub const COMMANDS: &[AllowedCommand] = &[
    AllowedCommand {
        id: "clear-shader-cache",
        title: "Clear saved game graphics",
        plain: "Deletes leftover graphics files games rebuild later.",
        jargon_hint: "Shader cache, saved game graphics data",
        needs_admin: true,
        section: "fps",
        confirm: "Clear saved game graphics files? Games rebuild them, so the next launch can hitch once. This cannot be undone.",
    },
    AllowedCommand {
        id: "flush-dns",
        title: "Refresh internet name lookup",
        plain: "Clears a stale list Windows uses to find game servers.",
        jargon_hint: "DNS, internet name lookup",
        needs_admin: false,
        section: "fps",
        confirm: "Refresh the internet name lookup list? This is safe and does not change your Wi-Fi password.",
    },
    AllowedCommand {
        id: "open-nvidia-panel",
        title: "Open NVIDIA graphics settings",
        plain: "Opens the NVIDIA app so you can check game graphics options.",
        jargon_hint: "",
        needs_admin: false,
        section: "fps",
        confirm: "",
    },
    AllowedCommand {
        id: "open-amd-software",
        title: "Open AMD graphics settings",
        plain: "Opens AMD Software so you can check game graphics options.",
        jargon_hint: "",
        needs_admin: false,
        section: "fps",
        confirm: "",
    },
    AllowedCommand {
        id: "sfc-scannow",
        title: "Check Windows system files",
        plain: "Asks Windows to find and repair broken system files.",
        jargon_hint: "SFC, Windows file checker",
        needs_admin: true,
        section: "audit",
        confirm: "Check Windows system files now? This needs permission and can take several minutes. You can keep using the PC.",
    },
    AllowedCommand {
        id: "dism-restore-health",
        title: "Repair the Windows image",
        plain: "Asks Windows to restore damaged system components.",
        jargon_hint: "DISM, Windows image repair",
        needs_admin: true,
        section: "audit",
        confirm: "Repair the Windows image now? This needs permission and can take a while.",
    },
    AllowedCommand {
        id: "reregister-windows-search",
        title: "Fix Windows search",
        plain: "Restarts search and reinstalls the search window for this PC.",
        jargon_hint: "SearchHost, the search window",
        needs_admin: true,
        section: "audit",
        confirm: "Fix Windows search now? RodTune will restart search and the taskbar. Changes can be undone.",
    },
    AllowedCommand {
        id: "rebuild-search-index",
        title: "Rebuild the search list",
        plain: "Asks Windows to rebuild the list it uses to find files.",
        jargon_hint: "Search index, the file lookup list",
        needs_admin: true,
        section: "audit",
        confirm: "Rebuild the search list? Search results may be incomplete until it finishes.",
    },
    AllowedCommand {
        id: "winsock-reset",
        title: "Reset network helpers",
        plain: "Resets Windows networking pieces that can get stuck.",
        jargon_hint: "Winsock, Windows network helpers",
        needs_admin: true,
        section: "audit",
        confirm: "Reset network helpers? You may need to restart the PC after this. Wi-Fi passwords stay saved.",
    },
    AllowedCommand {
        id: "ip-reset",
        title: "Reset internet address settings",
        plain: "Resets the Windows internet address stack.",
        jargon_hint: "IP stack, internet address settings",
        needs_admin: true,
        section: "audit",
        confirm: "Reset internet address settings? You may need to restart the PC after this.",
    },
];

pub fn find(id: &str) -> Option<&'static AllowedCommand> {
    COMMANDS.iter().find(|c| c.id.eq_ignore_ascii_case(id))
}

pub fn is_allowed(id: &str) -> bool {
    find(id).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_arbitrary_strings() {
        assert!(is_allowed("flush-dns"));
        assert!(is_allowed("sfc-scannow"));
        assert!(!is_allowed("cmd.exe /c calc"));
        assert!(!is_allowed("sfc /scannow"));
        assert!(!is_allowed(""));
    }

    #[test]
    fn gaming_commands_are_not_repair_first() {
        let fps: Vec<_> = COMMANDS.iter().filter(|c| c.section == "fps").map(|c| c.id).collect();
        assert!(fps.contains(&"clear-shader-cache"));
        assert!(fps.contains(&"flush-dns"));
        let audit: Vec<_> = COMMANDS.iter().filter(|c| c.section == "audit").map(|c| c.id).collect();
        assert!(audit.contains(&"sfc-scannow"));
        assert!(audit.contains(&"reregister-windows-search"));
    }
}
