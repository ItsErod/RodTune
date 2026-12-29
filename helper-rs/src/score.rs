use crate::models::{Finding, FindingSeverity};

pub const FLOOR: i32 = 25;

pub fn score(findings: &[Finding]) -> i32 {
    let mut score = 100;
    let mut bios_deduction = 0;
    for finding in findings {
        if finding.score_exempt {
            continue;
        }
        let weight = if finding.score_weight > 0 {
            finding.score_weight
        } else {
            match finding.severity {
                FindingSeverity::ActionNeeded => 8,
                FindingSeverity::Warning => 4,
                FindingSeverity::Info => 1,
                FindingSeverity::Good => 0,
            }
        };
        if finding.bios_only {
            bios_deduction += weight;
            continue;
        }
        score -= weight;
    }
    score -= bios_deduction.min(10);
    if score < FLOOR && findings.iter().any(|f| f.severity != FindingSeverity::Good) {
        score = FLOOR;
    }
    score.clamp(0, 100)
}

pub fn grade(score: i32) -> &'static str {
    match score {
        90..=100 => "A",
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        _ => "F",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Finding, FindingSeverity};

    fn finding(severity: FindingSeverity, bios: bool, exempt: bool, weight: i32) -> Finding {
        Finding {
            id: "t".into(),
            title: "t".into(),
            detail: "t".into(),
            severity,
            score_weight: weight,
            bios_only: bios,
            score_exempt: exempt,
            ..Finding::default()
        }
    }

    #[test]
    fn bios_deduction_is_capped() {
        let findings = vec![
            finding(FindingSeverity::Warning, true, false, 5),
            finding(FindingSeverity::Warning, true, false, 5),
            finding(FindingSeverity::Warning, true, false, 5),
        ];
        assert_eq!(score(&findings), 90);
    }

    #[test]
    fn exempt_findings_do_not_cost_points() {
        let findings = vec![finding(FindingSeverity::Warning, false, true, 8)];
        assert_eq!(score(&findings), 100);
    }

    #[test]
    fn floor_is_25_when_issues_exist() {
        let findings: Vec<_> = (0..20)
            .map(|_| finding(FindingSeverity::ActionNeeded, false, false, 0))
            .collect();
        assert_eq!(score(&findings), 25);
        assert_eq!(grade(25), "F");
        assert_eq!(grade(90), "A");
    }
}
