#![cfg(windows)]

use crate::history_log::HistoryEntry;
use crate::models::{now_utc, new_id, FindingSeverity, FixKind, ScanReport};
use crate::policy::{self, ApplyClass};
use crate::win::backup;
use crate::win::elevation;
use crate::win::fixes;
use crate::win::restore;
use crate::win::scan;
use crate::win::store;

#[derive(Clone, Default)]
pub struct AppliedFix {
    pub kind: FixKind,
    pub title: String,
    pub line: String,
    pub safe: bool,
    pub backup_id: Option<String>,
    pub ok: bool,
    pub message: String,
}

#[derive(Clone)]
pub struct OptimizeOutcome {
    pub report: ScanReport,
    pub before_score: i32,
    pub after_score: i32,
    pub applied: Vec<AppliedFix>,
    pub restore_message: String,
    pub restore_ok: bool,
}

pub fn scan_pc() -> ScanReport {
    scan::scan()
}

pub fn optimize(auto_only: bool, advanced: bool, progress: &mut dyn FnMut(i32, &str)) -> OptimizeOutcome {
    progress(4, "Creating a restore point");
    let restore = restore::create_restore_point("FPSTune before automatic fixes");
    let restore_ok = restore.is_ok();
    let restore_message = restore.unwrap_or_else(|e| e);

    progress(12, "Scanning your PC");
    let report = scan::scan();
    let before_score = report.health_score;
    let mut applied = Vec::new();
    let planned = planned_fixes(&report, auto_only, advanced);
    let total = planned.len().max(1);
    for (index, kind) in planned.iter().enumerate() {
        let pct = 18 + ((index as i32) * 70 / total as i32);
        progress(pct, policy::plain_line(*kind));
        let result = apply_one(*kind, &report);
        let entry = AppliedFix {
            kind: *kind,
            title: policy::plain_line(*kind).into(),
            line: policy::plain_line(*kind).into(),
            safe: policy::is_auto_safe(*kind),
            backup_id: result.backup_id.clone(),
            ok: result.success,
            message: result.message.clone(),
        };
        if result.success {
            store::push_history(HistoryEntry {
                id: new_id(),
                backup_id: result.backup_id.clone(),
                timestamp_utc: now_utc(),
                title: entry.title.clone(),
                detail: result.message.clone(),
                safe: entry.safe,
                auto: auto_only || policy::is_auto_safe(*kind),
                undone: false,
            });
        }
        applied.push(entry);
    }
    progress(92, "Checking the result");
    let after = scan::scan();
    progress(100, "Done");
    OptimizeOutcome {
        before_score,
        after_score: after.health_score,
        report: after,
        applied,
        restore_message,
        restore_ok,
    }
}

pub fn planned_fixes(report: &ScanReport, auto_only: bool, advanced: bool) -> Vec<FixKind> {
    let mut kinds = Vec::new();
    for finding in &report.findings {
        if finding.severity == FindingSeverity::Good || finding.fix == FixKind::None {
            continue;
        }
        match policy::classify(finding.fix) {
            ApplyClass::AutoSafe => kinds.push(finding.fix),
            ApplyClass::TapToApply if !auto_only && (advanced || finding.recommended) => kinds.push(finding.fix),
            _ => {}
        }
    }
    kinds.sort_by_key(|k| k.as_str());
    kinds.dedup();
    kinds
}

pub fn apply_one(kind: FixKind, report: &ScanReport) -> crate::models::FixResult {
    if kind.needs_admin() && !elevation::is_administrator() {
        let args = format!("--apply-fix {}", kind.as_str());
        let code = elevation::run_elevated(&args);
        return elevation::read_elevated_result(code);
    }
    let startup_ids: Vec<String> = report
        .startup_apps
        .iter()
        .filter(|app| app.enabled && app.is_offender && !app.locked)
        .map(|app| app.id.clone())
        .collect();
    fixes::apply(kind, report, &startup_ids)
}

pub fn undo_backup(id: &str) -> crate::models::FixResult {
    match backup::find(id) {
        Some(record) => {
            if record.requires_admin && !elevation::is_administrator() {
                let code = elevation::run_elevated(&format!("--undo {id}"));
                return elevation::read_elevated_result(code);
            }
            let result = fixes::restore(&record);
            if result.success {
                let mut history = store::load_history();
                for entry in &mut history {
                    if entry.backup_id.as_deref() == Some(id) {
                        entry.undone = true;
                    }
                }
                store::save_history(&history);
            }
            result
        }
        None => crate::models::FixResult {
            success: false,
            message: "Backup not found.".into(),
            ..Default::default()
        },
    }
}

pub fn undo_everything() -> crate::models::FixResult {
    let records = backup::list();
    if records.is_empty() {
        return crate::models::FixResult {
            success: false,
            message: "No FPSTune backup was found.".into(),
            ..Default::default()
        };
    }
    let mut last = crate::models::FixResult {
        success: true,
        message: "Restored every FPSTune change.".into(),
        ..Default::default()
    };
    for record in records {
        last = undo_backup(&record.id);
        if !last.success {
            return last;
        }
    }
    last
}

pub fn background_safe_pass() -> Option<OptimizeOutcome> {
    if crate::win::gamewatch::game_running() {
        return None;
    }
    let report = scan::scan();
    let planned = planned_fixes(&report, true, false);
    if planned.is_empty() {
        return None;
    }
    Some(optimize(true, false, &mut |_, _| {}))
}
