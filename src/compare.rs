//! The pull-request rule: the head may not score more than a margin below
//! its base, and may not add dependency cycles, grow existing ones or add
//! boundary violations.

use std::collections::BTreeSet;

use crate::metrics::{BoundaryViolation, Report};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    /// Points the score may drop without failing.
    pub margin: i64,
    pub allow_new_cycles: bool,
    pub allow_new_violations: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub base_score: Option<u32>,
    pub head_score: Option<u32>,
    pub base_cycles: u64,
    pub head_cycles: u64,
    pub base_files_in_cycles: u64,
    pub head_files_in_cycles: u64,
    /// Whether either report measured the boundaries metric; the boundary
    /// lines of the text output appear only then.
    pub boundaries_measured: bool,
    pub base_violations: u64,
    pub head_violations: u64,
    /// Whether either report measured dead code; the line about unused
    /// exports and unreachable files appears only then.
    pub dead_code_measured: bool,
    pub base_unused_exports: u64,
    pub head_unused_exports: u64,
    pub base_unreachable_files: u64,
    pub head_unreachable_files: u64,
    /// Why the head fails; empty when it passes.
    pub failures: Vec<String>,
    /// Files that are in a cycle in the head and were not in the base
    /// (limited to the cycle groups the reports list).
    pub files_new_in_cycles: Vec<String>,
    /// Violations in the head's list that are not in the base's list.
    pub new_boundary_violations: Vec<BoundaryViolation>,
}

impl Verdict {
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    /// The text `ascore compare` prints.
    pub fn render(&self, rule: Rule) -> String {
        let shown = |score: Option<u32>| score.map_or("not measured".to_string(), |s| s.to_string());
        let change = match (self.base_score, self.head_score) {
            (Some(base), Some(head)) => format!(" ({:+}, margin {})", i64::from(head) - i64::from(base), rule.margin),
            _ => String::new(),
        };
        let mut text = format!(
            "score: {} → {}{change}\ncycles: {} → {}\nfiles in cycles: {} → {}\n",
            shown(self.base_score),
            shown(self.head_score),
            self.base_cycles,
            self.head_cycles,
            self.base_files_in_cycles,
            self.head_files_in_cycles
        );
        let cycles_grew = self.head_cycles > self.base_cycles
            || self.head_files_in_cycles > self.base_files_in_cycles;
        if !self.files_new_in_cycles.is_empty() && cycles_grew {
            text.push_str("files new in a cycle:\n");
            for file in &self.files_new_in_cycles {
                text.push_str(&format!("  {file}\n"));
            }
        }
        if self.boundaries_measured {
            text.push_str(&format!(
                "boundary violations: {} → {}\n",
                self.base_violations, self.head_violations
            ));
            if self.head_violations > self.base_violations
                && !self.new_boundary_violations.is_empty()
            {
                text.push_str("new boundary violations:\n");
                for v in &self.new_boundary_violations {
                    text.push_str(&format!("  {} → {} ({})\n", v.from, v.to, v.rule));
                }
            }
        }
        if self.dead_code_measured {
            text.push_str(&format!(
                "unused exports: {} → {}, unreachable files: {} → {}\n",
                self.base_unused_exports,
                self.head_unused_exports,
                self.base_unreachable_files,
                self.head_unreachable_files
            ));
        }
        if self.passed() {
            text.push_str("ok\n");
        }
        for failure in &self.failures {
            text.push_str(&format!("FAIL: {failure}\n"));
        }
        text
    }
}

pub fn compare(base: &Report, head: &Report, rule: Rule) -> Verdict {
    let mut failures = Vec::new();
    if base.score_version != head.score_version {
        failures.push(format!(
            "the two reports use different scoring formulas (versions {} and {}) and cannot be compared",
            base.score_version, head.score_version
        ));
    }
    if let (Some(base_score), Some(head_score)) = (base.score, head.score) {
        let drop = i64::from(base_score) - i64::from(head_score);
        if drop > rule.margin {
            failures.push(format!(
                "the score dropped by {drop} points, more than the margin of {}",
                rule.margin
            ));
        }
    }
    if head.counts.cycles > base.counts.cycles && !rule.allow_new_cycles {
        failures.push(format!(
            "dependency cycles went up from {} to {} (--allow-new-cycles permits this)",
            base.counts.cycles, head.counts.cycles
        ));
    }
    if head.counts.boundary_violations > base.counts.boundary_violations
        && !rule.allow_new_violations
    {
        failures.push(format!(
            "boundary violations went up from {} to {} (--allow-new-violations permits this)",
            base.counts.boundary_violations, head.counts.boundary_violations
        ));
    }

    // A cycle can get worse without a new one appearing: redirecting one
    // import can pull more files into an existing group without adding a
    // cycle, so the number of files caught in cycles is guarded on its own.
    if head.counts.files_in_cycles > base.counts.files_in_cycles && !rule.allow_new_cycles {
        failures.push(format!(
            "files in dependency cycles went up from {} to {} (--allow-new-cycles permits this)",
            base.counts.files_in_cycles, head.counts.files_in_cycles
        ));
    }

    let in_cycles = |report: &Report| -> BTreeSet<String> {
        report.offenders.cycles.iter().flat_map(|group| group.files.iter().cloned()).collect()
    };
    let before = in_cycles(base);
    let violations_before = &base.offenders.boundary_violations;
    Verdict {
        base_score: base.score,
        head_score: head.score,
        base_cycles: base.counts.cycles,
        head_cycles: head.counts.cycles,
        base_files_in_cycles: base.counts.files_in_cycles,
        head_files_in_cycles: head.counts.files_in_cycles,
        boundaries_measured: base.metrics.boundaries.score.is_some()
            || head.metrics.boundaries.score.is_some(),
        base_violations: base.counts.boundary_violations,
        head_violations: head.counts.boundary_violations,
        dead_code_measured: base.metrics.dead_code.score.is_some()
            || head.metrics.dead_code.score.is_some(),
        base_unused_exports: base.counts.unused_exports,
        head_unused_exports: head.counts.unused_exports,
        base_unreachable_files: base.counts.unreachable_files,
        head_unreachable_files: head.counts.unreachable_files,
        failures,
        files_new_in_cycles: in_cycles(head).into_iter().filter(|f| !before.contains(f)).collect(),
        new_boundary_violations: head
            .offenders
            .boundary_violations
            .iter()
            .filter(|v| !violations_before.contains(v))
            .cloned()
            .collect(),
    }
}
