//! Which fixes FPSTune may apply on its own, and which wait for a tap.

use crate::models::FixKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyClass {
    AutoSafe,
    TapToApply,
    BiosOnly,
    NeverAuto,
}

pub fn classify(kind: FixKind) -> ApplyClass {
    match kind {
        FixKind::None => ApplyClass::NeverAuto,
        FixKind::EnableHighPerformancePowerPlan
        | FixKind::EnableGameMode
        | FixKind::EnableHags
        | FixKind::DisableGameDvr
        | FixKind::DisableGameBarCapture
        | FixKind::DisableStartupApps
        | FixKind::SetMonitorMaxHz => ApplyClass::AutoSafe,
        FixKind::DisableMouseAcceleration
        | FixKind::CleanCaches
        | FixKind::AddDefenderExclusions
        | FixKind::DisableEthernetPowerSaving
        | FixKind::DisablePcieAspm
        | FixKind::DisableNicInterruptModeration
        | FixKind::DisableNicFlowControl
        | FixKind::RaiseTdrDelay
        | FixKind::DisableFastStartup
        | FixKind::RepairWindowsSearch
        | FixKind::RebuildSearchIndex
        | FixKind::EnableNvidiaMaxPerformance
        | FixKind::EnableNvidiaLowLatency
        | FixKind::SetNvidiaShaderCacheUnlimited
        | FixKind::EnableAmdAntiLag
        | FixKind::DisableFullscreenOptimizations
        | FixKind::DisableMpo
        | FixKind::EnableTimerResolutionRequests
        | FixKind::SetVisualEffectsPerformance
        | FixKind::RepairStartMenu
        | FixKind::RepairTaskbar
        | FixKind::EnableNetworkAdapter
        | FixKind::FlushDns
        | FixKind::ResetNetworkStack
        | FixKind::RepairAudio
        | FixKind::SyncClock
        | FixKind::RepairSystemFiles
        | FixKind::RestartPendingUpdate => ApplyClass::TapToApply,
        FixKind::StopBackgroundHogs => ApplyClass::NeverAuto,
    }
}

pub fn is_auto_safe(kind: FixKind) -> bool {
    classify(kind) == ApplyClass::AutoSafe
}

pub fn is_tap(kind: FixKind) -> bool {
    classify(kind) == ApplyClass::TapToApply
}

pub fn plain_line(kind: FixKind) -> &'static str {
    match kind {
        FixKind::EnableHighPerformancePowerPlan => "Switched to a high performance power plan",
        FixKind::EnableGameMode => "Turned on Windows Game Mode",
        FixKind::EnableHags => "Enabled GPU scheduling",
        FixKind::DisableGameDvr => "Limited background apps",
        FixKind::DisableGameBarCapture => "Turned off Game Bar capture",
        FixKind::DisableStartupApps => "Disabled unnecessary startup apps",
        FixKind::SetMonitorMaxHz => "Set the monitor to its highest refresh rate",
        FixKind::DisableMouseAcceleration => "Turned off mouse acceleration",
        FixKind::CleanCaches => "Cleared leftover graphics cache files",
        FixKind::AddDefenderExclusions => "Stopped Defender from scanning game folders during play",
        FixKind::DisableEthernetPowerSaving => "Turned off Ethernet power saving",
        FixKind::DisablePcieAspm => "Turned off PCIe power saving",
        FixKind::DisableNicInterruptModeration => "Turned off network interrupt moderation",
        FixKind::DisableNicFlowControl => "Turned off network flow control",
        FixKind::RaiseTdrDelay => "Gave the graphics driver more time to recover",
        FixKind::DisableFastStartup => "Turned off Fast Startup",
        FixKind::RepairWindowsSearch => "Repaired Windows search",
        FixKind::RebuildSearchIndex => "Started a search list rebuild",
        FixKind::EnableNvidiaMaxPerformance => "Set NVIDIA power mode toward max performance",
        FixKind::EnableNvidiaLowLatency => "Turned on NVIDIA Low Latency Mode",
        FixKind::SetNvidiaShaderCacheUnlimited => "Set NVIDIA shader cache to unlimited",
        FixKind::EnableAmdAntiLag => "Turned on AMD Anti-Lag",
        FixKind::DisableFullscreenOptimizations => "Turned off fullscreen optimizations for detected games",
        FixKind::DisableMpo => "Turned off multiplane overlay",
        FixKind::EnableTimerResolutionRequests => "Allowed Windows timer requests",
        FixKind::SetVisualEffectsPerformance => "Set Windows visual effects to best performance",
        FixKind::RepairStartMenu => "Repaired the Start menu",
        FixKind::RepairTaskbar => "Restarted the taskbar",
        FixKind::EnableNetworkAdapter => "Turned the network adapter back on",
        FixKind::FlushDns => "Refreshed internet name lookup",
        FixKind::ResetNetworkStack => "Reset network helpers",
        FixKind::RepairAudio => "Restarted Windows audio",
        FixKind::SyncClock => "Synced the Windows clock",
        FixKind::RepairSystemFiles => "Checked Windows system files",
        FixKind::RestartPendingUpdate => "Asked Windows to restart for a pending update",
        FixKind::StopBackgroundHogs => "Closed ticked overlay helpers",
        FixKind::None => "No change",
    }
}

pub fn scan_steps() -> &'static [&'static str] {
    &[
        "Checking your power plan",
        "Checking Game Mode",
        "Checking GPU scheduling",
        "Reviewing background apps",
        "Reviewing startup apps",
        "Checking RAM speed",
        "Checking the graphics card",
        "Checking BIOS settings",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mockup_safe_fixes_are_auto() {
        assert!(is_auto_safe(FixKind::EnableHighPerformancePowerPlan));
        assert!(is_auto_safe(FixKind::EnableGameMode));
        assert!(is_auto_safe(FixKind::EnableHags));
        assert!(is_auto_safe(FixKind::DisableGameDvr));
        assert!(is_auto_safe(FixKind::DisableStartupApps));
    }

    #[test]
    fn risky_or_preference_fixes_wait_for_a_tap() {
        assert!(is_tap(FixKind::CleanCaches));
        assert!(is_tap(FixKind::AddDefenderExclusions));
        assert!(is_tap(FixKind::DisableMouseAcceleration));
        assert!(is_tap(FixKind::DisableMpo));
        assert_eq!(classify(FixKind::StopBackgroundHogs), ApplyClass::NeverAuto);
        assert!(!is_auto_safe(FixKind::RepairSystemFiles));
    }

    #[test]
    fn never_closes_user_apps_from_policy() {
        assert_eq!(classify(FixKind::StopBackgroundHogs), ApplyClass::NeverAuto);
        assert!(!plain_line(FixKind::DisableStartupApps).is_empty());
    }
}
