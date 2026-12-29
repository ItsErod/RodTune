#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsFamily {
    Windows10,
    Windows11,
}

#[derive(Debug, Clone, Default)]
pub struct WindowsSearchSnapshot {
    pub family: WindowsFamily,
    pub build: i32,
    pub service_start: Option<i32>,
    pub service_running: Option<bool>,
    pub search_process_running: Option<bool>,
    pub search_process_responding: Option<bool>,
    pub package_installed: Option<bool>,
    pub start_menu_package_installed: Option<bool>,
    pub bing_search_enabled: Option<i32>,
}

impl Default for WindowsFamily {
    fn default() -> Self {
        Self::Windows11
    }
}

#[derive(Debug, Clone, Default)]
pub struct WindowsSearchAssessment {
    pub problem_found: bool,
    pub problems: Vec<String>,
    pub summary: String,
}

pub const WINDOWS_11_FIRST_BUILD: i32 = 22000;

pub fn family_from_build(build: i32) -> WindowsFamily {
    if build >= WINDOWS_11_FIRST_BUILD {
        WindowsFamily::Windows11
    } else {
        WindowsFamily::Windows10
    }
}

pub fn search_process_name(family: WindowsFamily) -> &'static str {
    match family {
        WindowsFamily::Windows11 => "SearchHost",
        WindowsFamily::Windows10 => "SearchApp",
    }
}

pub fn search_package_name(family: WindowsFamily) -> &'static str {
    match family {
        WindowsFamily::Windows11 => "MicrosoftWindows.Client.CBS",
        WindowsFamily::Windows10 => "Microsoft.Windows.Search",
    }
}

pub fn uses_bing_panel_fix(family: WindowsFamily) -> bool {
    family == WindowsFamily::Windows10
}

pub fn assess(snap: &WindowsSearchSnapshot) -> WindowsSearchAssessment {
    let mut result = WindowsSearchAssessment::default();
    let family_name = if snap.family == WindowsFamily::Windows11 { "Windows 11" } else { "Windows 10" };
    if snap.service_start == Some(4) {
        result.problems.push("Windows search is turned off.".into());
    }
    if snap.service_running == Some(false) {
        result.problems.push("Windows search is not running.".into());
    }
    if snap.search_process_running == Some(true) && snap.search_process_responding == Some(false) {
        result.problems.push("The search window is frozen.".into());
    }
    if snap.package_installed == Some(false) {
        result.problems.push("The search window is missing for this user.".into());
    }
    if uses_bing_panel_fix(snap.family) && snap.bing_search_enabled == Some(1) {
        result.problems.push("Web results in Windows 10 search can leave the search box blank.".into());
    }
    result.problem_found = !result.problems.is_empty();
    result.summary = if result.problem_found {
        result.problems.join(" ")
    } else {
        format!("{family_name} search looks normal from here. If search still opens blank, tap Fix search.")
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_service_is_a_problem() {
        let snap = WindowsSearchSnapshot {
            family: WindowsFamily::Windows11,
            build: 22631,
            service_start: Some(4),
            service_running: Some(false),
            ..Default::default()
        };
        let a = assess(&snap);
        assert!(a.problem_found);
        assert!(a.summary.contains("turned off"));
    }

    #[test]
    fn healthy_search_is_quiet() {
        let snap = WindowsSearchSnapshot {
            family: WindowsFamily::Windows11,
            build: 22631,
            service_start: Some(2),
            service_running: Some(true),
            search_process_running: Some(true),
            search_process_responding: Some(true),
            package_installed: Some(true),
            ..Default::default()
        };
        assert!(!assess(&snap).problem_found);
    }
}
