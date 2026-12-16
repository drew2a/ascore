//! The pull-request rule: the head may not score more than a margin below
//! its base, and may not add dependency cycles, grow existing ones or add
//! boundary violations.

use std::collections::BTreeSet;

use crate::report::{BoundaryViolation, Report, FINDINGS};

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
    /// Files in cycles when lazy and unmarked type-only imports count as well.
    pub base_files_in_potential_cycles: u64,
    pub head_files_in_potential_cycles: u64,
    /// Files that are in a cycle in the head and were not in the base.
    pub files_new_in_cycles: NewItems<String>,
    pub files_new_in_potential_cycles: NewItems<String>,
    /// Violations of the head that the base does not have.
    pub new_boundary_violations: NewItems<BoundaryViolation>,
}

/// What the head has and the base does not, sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewItems<T> {
    pub items: Vec<T>,
    /// False when a report read from a file does not name all its findings.
    pub complete: bool,
}

/// What one report names of one kind of finding.
struct Named<T> {
    /// `None` when the report names only a part of them.
    all: Option<BTreeSet<T>>,
    /// The part that the JSON of the report names.
    listed: BTreeSet<T>,
}

impl<T: Ord + Clone> Named<T> {
    fn new(complete: Option<&Vec<T>>, listed: BTreeSet<T>, count: u64) -> Self {
        let all = match complete {
            Some(all) => Some(all.iter().cloned().collect()),
            None => (listed.len() as u64 == count).then(|| listed.clone()),
        };
        Self { all, listed }
    }

    fn new_since(&self, base: &Self) -> NewItems<T> {
        // Against a cut base list the full head list would show old findings
        // as new, so the two are then cut the same way.
        let (before, after) = match &base.all {
            Some(before) => (before, self.all.as_ref().unwrap_or(&self.listed)),
            None => (&base.listed, &self.listed),
        };
        NewItems {
            items: after.difference(before).cloned().collect(),
            complete: base.all.is_some() && self.all.is_some(),
        }
    }
}

/// Writes the new findings under a title, at most `FINDINGS` of them.
fn push_new(text: &mut String, title: &str, lines: &[String], complete: bool) {
    if lines.is_empty() && complete {
        return;
    }
    text.push_str(&format!("{title}:\n"));
    for line in lines.iter().take(FINDINGS) {
        text.push_str(&format!("  {line}\n"));
    }
    if lines.len() > FINDINGS {
        text.push_str(&format!("  … and {} more (--json lists them)\n", lines.len() - FINDINGS));
    }
    if !complete {
        text.push_str("  (this list may be incomplete: a report read from a file does not name all its findings)\n");
    }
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
        if cycles_grew {
            let new = &self.files_new_in_cycles;
            push_new(&mut text, "files new in a cycle", &new.items, new.complete);
        }
        if self.head_files_in_potential_cycles > self.base_files_in_potential_cycles {
            text.push_str(&format!(
                "files in cycles, lazy and unmarked type imports included: {} → {}\n",
                self.base_files_in_potential_cycles, self.head_files_in_potential_cycles
            ));
            let new = &self.files_new_in_potential_cycles;
            let unnamed: Vec<String> = new
                .items
                .iter()
                .filter(|file| !cycles_grew || self.files_new_in_cycles.items.binary_search(file).is_err())
                .cloned()
                .collect();
            push_new(&mut text, "files new in such a cycle (it lowers the score only)", &unnamed, new.complete);
        }
        if self.boundaries_measured {
            text.push_str(&format!(
                "boundary violations: {} → {}\n",
                self.base_violations, self.head_violations
            ));
            if self.head_violations > self.base_violations {
                let new = &self.new_boundary_violations;
                let lines: Vec<String> =
                    new.items.iter().map(|v| format!("{} → {} ({})", v.from, v.to, v.rule)).collect();
                push_new(&mut text, "new boundary violations", &lines, new.complete);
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

    let listed_in_cycles = |report: &Report| -> BTreeSet<String> {
        report.offenders.cycles.iter().flat_map(|group| group.files.iter().cloned()).collect()
    };
    let in_cycles = |report: &Report| {
        let complete = report.complete.as_ref().map(|lists| &lists.files_in_cycles);
        Named::new(complete, listed_in_cycles(report), report.counts.files_in_cycles)
    };
    // The JSON has no list of its own for these, but every file in a cycle is
    // one of them.
    let in_potential_cycles = |report: &Report| {
        let complete = report.complete.as_ref().map(|lists| &lists.files_in_potential_cycles);
        Named::new(complete, listed_in_cycles(report), report.counts.files_in_potential_cycles)
    };
    let mut new_in_potential_cycles = in_potential_cycles(head).new_since(&in_potential_cycles(base));
    if in_potential_cycles(base).all.is_none() {
        // The base may have had any of these files in such a cycle already.
        new_in_potential_cycles.items.clear();
    }
    let violations = |report: &Report| {
        let complete = report.complete.as_ref().map(|lists| &lists.boundary_violations);
        let listed = report.offenders.boundary_violations.iter().cloned().collect();
        Named::new(complete, listed, report.counts.boundary_violations)
    };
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
        base_files_in_potential_cycles: base.counts.files_in_potential_cycles,
        head_files_in_potential_cycles: head.counts.files_in_potential_cycles,
        files_new_in_cycles: in_cycles(head).new_since(&in_cycles(base)),
        files_new_in_potential_cycles: new_in_potential_cycles,
        new_boundary_violations: violations(head).new_since(&violations(base)),
    }
}
