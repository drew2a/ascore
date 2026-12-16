//! The findings of a scan one by one: what is wrong, where it stands, what
//! would fix it and what the fix is worth. Written for a person or an LLM that
//! was asked to raise the score.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use petgraph::algo::greedy_feedback_arc_set;
use petgraph::graph::DiGraph;
use rayon::prelude::*;
use serde::Serialize;

use crate::graph::{EdgeKind, Graph, components};
use crate::lang::{SourceFile, language_of};
use crate::metrics::{FAN_OUT_BUDGET, exact_total, parts, score_with};
use crate::report::{BoundaryViolation, Findings, Metric, Report};
use crate::resolve::{ImportCounts, WrittenImport};

/// Bump when a field of the JSON changes its meaning or goes away.
pub const FINDINGS_VERSION: u32 = 1;

/// How many imports of one cycle are put in the best order. Each place in the
/// order tries every import that is left, which a huge tangle cannot afford.
const ORDERED_CUTS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Files that import each other while they load.
    Cycle,
    /// The same through imports that run later or are used only as types.
    PotentialCycle,
    /// An import that a rule of `ascore.toml` forbids.
    BoundaryViolation,
    /// A file that imports more files than the budget.
    GodFile,
    /// A file no entry reaches.
    UnreachableFile,
    /// Exported names no import uses.
    UnusedExports,
}

#[derive(Debug, Clone, Serialize)]
pub struct FindingsReport {
    pub ascore: String,
    pub score_version: u32,
    pub findings_version: u32,
    pub score: Option<u32>,
    /// Every finding, the one worth most first.
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub kind: Kind,
    /// Points the score gains when this finding alone is fixed; `null` when
    /// the tree has no score.
    pub points: Option<f64>,
    /// What is wrong, in one sentence.
    pub problem: String,
    /// What would fix it.
    pub fix: String,
    /// The files it is about.
    pub files: Vec<String>,
    /// For a cycle: one of its shortest loops. Each file imports the next one
    /// and the last imports the first.
    #[serde(rename = "loop", skip_serializing_if = "Vec::is_empty")]
    pub shortest_loop: Vec<String>,
    /// The imports to change. For a cycle: without all of them it is gone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<ImportToChange>,
    /// For unused exports: the names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportToChange {
    pub from: String,
    /// The imported file. For an import of a module that was not scanned, the
    /// `__init__.py` that it runs.
    pub to: String,
    /// The same import can be written in several places.
    pub places: Vec<Place>,
    /// For a cycle: how many files leave it when this import goes after the
    /// ones above it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frees_files: Option<u64>,
    /// For a cycle: points this step adds to the steps above it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
    /// For a cycle: `import type` is enough, because the names are used only as
    /// types.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub only_types: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Place {
    /// `null` when the import is written in a stub beside the file.
    pub line: Option<u32>,
    pub specifier: String,
}

/// What the findings are made from.
pub struct Scan<'a> {
    pub graph: &'a Graph,
    pub imports: ImportCounts,
    pub facts: &'a Findings,
    pub report: &'a Report,
    /// The files of the graph, in its order, and the markers after them.
    pub files: &'a [SourceFile],
    pub written: Vec<WrittenImport>,
}

/// All imports of one file from another: what has to go to remove an edge.
struct Link<'a> {
    from: u32,
    to: u32,
    written: Vec<&'a WrittenImport>,
}

/// The files a file runs, and how strongly.
type Loads = Vec<BTreeMap<u32, EdgeKind>>;

pub fn find(scan: &Scan, kinds: &[Kind]) -> FindingsReport {
    let wanted = |kind: Kind| kinds.is_empty() || kinds.contains(&kind);
    let links = links(&scan.written);
    let mut findings = Vec::new();
    if wanted(Kind::Cycle) || wanted(Kind::PotentialCycle) {
        findings.extend(cycles(scan, &links).into_iter().filter(|finding| wanted(finding.kind)));
    }
    if wanted(Kind::BoundaryViolation) {
        findings.extend(boundary_violations(scan, &links));
    }
    if wanted(Kind::GodFile) {
        findings.extend(god_files(scan, &links));
    }
    findings.extend(dead_code(scan).into_iter().filter(|finding| wanted(finding.kind)));
    for finding in &mut findings {
        finding.points = finding.points.filter(|_| scan.report.score.is_some()).map(tenths);
        for import in &mut finding.imports {
            import.points = import.points.filter(|_| scan.report.score.is_some()).map(tenths);
        }
    }
    findings.sort_by(|a, b| {
        let points = |finding: &Finding| finding.points.unwrap_or_default();
        points(b).total_cmp(&points(a)).then(a.kind.cmp(&b.kind)).then_with(|| a.files.cmp(&b.files))
    });
    FindingsReport {
        ascore: scan.report.ascore.clone(),
        score_version: scan.report.score_version,
        findings_version: FINDINGS_VERSION,
        score: scan.report.score,
        findings,
    }
}

/// Negative zero would show as `-0.0`.
fn tenths(points: f64) -> f64 {
    (points * 10.0).round() / 10.0 + 0.0
}

fn links(written: &[WrittenImport]) -> Vec<Link<'_>> {
    let mut by_pair: BTreeMap<(u32, u32), Vec<&WrittenImport>> = BTreeMap::new();
    for import in written {
        // An import of a module that was not scanned still runs its packages,
        // the innermost of which stands for it.
        let Some(to) = import.to.or_else(|| import.passes.last().copied()) else { continue };
        by_pair.entry((import.from, to)).or_default().push(import);
    }
    by_pair.into_iter().map(|((from, to), written)| Link { from, to, written }).collect()
}

impl Link<'_> {
    /// Each file this link runs, with the strength of the import that does it.
    fn loads(&self) -> impl Iterator<Item = (u32, EdgeKind)> + '_ {
        self.written
            .iter()
            .flat_map(|import| import.to.iter().chain(&import.passes).map(|&file| (file, import.kind)))
    }

    fn kind(&self) -> EdgeKind {
        self.written.iter().map(|import| import.kind).min().unwrap_or(EdgeKind::Marked)
    }

    fn describe(&self, graph: &Graph) -> ImportToChange {
        let mut places: Vec<Place> = Vec::new();
        for import in &self.written {
            let place = |line| Place { line, specifier: import.specifier.clone() };
            if import.lines.is_empty() {
                places.push(place(None));
            }
            places.extend(import.lines.iter().map(|&line| place(Some(line))));
        }
        places.sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.specifier.cmp(&b.specifier)));
        ImportToChange {
            from: graph.paths[self.from as usize].clone(),
            to: graph.paths[self.to as usize].clone(),
            places,
            frees_files: None,
            points: None,
            only_types: false,
        }
    }
}

/// What every file still runs when the links in `cut` are gone.
fn loads(n: usize, links: &[Link], cut: &BTreeSet<usize>) -> Loads {
    let mut loads: Loads = vec![BTreeMap::new(); n];
    for (i, link) in links.iter().enumerate() {
        if cut.contains(&i) {
            continue;
        }
        for (file, kind) in link.loads() {
            let strongest = loads[link.from as usize].entry(file).or_insert(kind);
            *strongest = kind.min(*strongest);
        }
    }
    loads
}

fn successors(loads: &Loads, weakest: EdgeKind) -> Vec<Vec<u32>> {
    loads
        .iter()
        .map(|targets| targets.iter().filter(|(_, kind)| **kind <= weakest).map(|(&file, _)| file).collect())
        .collect()
}

fn cycle_groups(successors: &[Vec<u32>]) -> Vec<Vec<u32>> {
    components(successors).members.into_iter().filter(|members| members.len() > 1).collect()
}

/// The cycles among the files of one group, the group's files renumbered from 0.
struct Group<'a> {
    files: &'a [u32],
    /// The links inside the group, by their number among all links, with the
    /// files of the group that each runs.
    links: Vec<(usize, u32, Vec<u32>)>,
}

impl<'a> Group<'a> {
    fn new(files: &'a [u32], links: &[Link], by_file: &[Vec<usize>], gone: &BTreeSet<usize>, weakest: EdgeKind) -> Self {
        let local = |file: u32| files.binary_search(&file).ok().map(|i| i as u32);
        let inside = files.iter().enumerate().flat_map(|(from, &file)| {
            by_file[file as usize].iter().filter(|i| !gone.contains(i)).filter_map(move |&i| {
                let mut runs: Vec<u32> = links[i]
                    .loads()
                    .filter(|&(_, kind)| kind <= weakest)
                    .filter_map(|(to, _)| local(to))
                    .filter(|&to| to != from as u32)
                    .collect();
                runs.sort_unstable();
                runs.dedup();
                (!runs.is_empty()).then_some((i, from as u32, runs))
            })
        });
        Self { links: inside.collect(), files }
    }

    /// The edges that are left without the links in `cut`.
    fn successors(&self, cut: &BTreeSet<usize>) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); self.files.len()];
        for (i, from, runs) in &self.links {
            if !cut.contains(i) {
                out[*from as usize].extend(runs);
            }
        }
        for list in &mut out {
            list.sort_unstable();
            list.dedup();
        }
        out
    }

    /// Links without which no cycle is left, as few as the heuristic finds.
    fn cuts(&self, links: &[Link], weakest: EdgeKind) -> BTreeSet<usize> {
        let mut cut: BTreeSet<usize> = if weakest == EdgeKind::Value {
            let edges = self.successors(&BTreeSet::new());
            let mut graph = DiGraph::<(), ()>::new();
            let nodes: Vec<_> = self.files.iter().map(|_| graph.add_node(())).collect();
            for (from, targets) in edges.iter().enumerate() {
                for &to in targets {
                    graph.add_edge(nodes[from], nodes[to as usize], ());
                }
            }
            let back: BTreeSet<(u32, u32)> = greedy_feedback_arc_set(&graph)
                .map(|edge| {
                    use petgraph::visit::EdgeRef;
                    (edge.source().index() as u32, edge.target().index() as u32)
                })
                .collect();
            let closes = |from: u32, runs: &[u32]| runs.iter().any(|&to| back.contains(&(from, to)));
            self.links.iter().filter(|(_, from, runs)| closes(*from, runs)).map(|(i, ..)| *i).collect()
        } else {
            // The cycles of value imports are already cut, so every cycle
            // that is left needs one of the weaker imports.
            // One link can be strong to its target and weak to a package.
            let weak = |i: &usize| links[*i].loads().any(|(_, kind)| kind != EdgeKind::Value);
            self.links.iter().map(|(i, ..)| *i).filter(weak).collect()
        };
        // Put back what closes no cycle. A lazy import comes back first: an
        // import used only for types costs least to change.
        let mut order: Vec<usize> = cut.iter().copied().collect();
        order.sort_by_key(|&i| links[i].kind() == EdgeKind::Unmarked);
        let mut left = self.successors(&cut);
        for i in order {
            let (_, from, runs) = self.links.iter().find(|(link, ..)| *link == i).expect("a link of the group");
            if !reaches(&left, runs, *from) {
                cut.remove(&i);
                let list = &mut left[*from as usize];
                list.extend(runs);
                list.sort_unstable();
                list.dedup();
            }
        }
        cut
    }

    fn files_in_cycles(&self, cut: &BTreeSet<usize>) -> u64 {
        cycle_groups(&self.successors(cut)).iter().map(|members| members.len() as u64).sum()
    }

    /// The cuts in the order that frees most files soonest, each with the
    /// number of files it frees.
    fn ordered(&self, mut cuts: BTreeSet<usize>) -> Vec<(usize, u64)> {
        let mut done = BTreeSet::new();
        let mut in_cycles = self.files.len() as u64;
        let mut order = Vec::new();
        while !cuts.is_empty() {
            let left_after = |&i: &usize| {
                let mut tried = done.clone();
                tried.insert(i);
                (self.files_in_cycles(&tried), i)
            };
            let (left, best) = if order.len() < ORDERED_CUTS {
                cuts.par_iter().map(left_after).min().expect("not empty")
            } else {
                left_after(cuts.first().expect("not empty"))
            };
            cuts.remove(&best);
            done.insert(best);
            order.push((best, in_cycles - left));
            in_cycles = left;
        }
        order
    }
}

/// Whether a file in `from` reaches `to`.
fn reaches(successors: &[Vec<u32>], from: &[u32], to: u32) -> bool {
    let mut seen = vec![false; successors.len()];
    let mut stack = from.to_vec();
    while let Some(file) = stack.pop() {
        if file == to {
            return true;
        }
        if !std::mem::replace(&mut seen[file as usize], true) {
            stack.extend(&successors[file as usize]);
        }
    }
    false
}

/// The files of a shortest way from `from` to `to`, both included.
fn shortest_path(successors: &[Vec<u32>], from: u32, to: u32) -> Vec<u32> {
    let mut before: BTreeMap<u32, u32> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(file) = queue.pop_front() {
        if file == to {
            let mut path = vec![to];
            while path[path.len() - 1] != from {
                path.push(before[&path[path.len() - 1]]);
            }
            path.reverse();
            return path;
        }
        for &next in &successors[file as usize] {
            if next != from && !before.contains_key(&next) {
                before.insert(next, file);
                queue.push_back(next);
            }
        }
    }
    Vec::new()
}

fn cycles(scan: &Scan, links: &[Link]) -> Vec<Finding> {
    let n = scan.graph.len();
    let mut by_file: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, link) in links.iter().enumerate() {
        by_file[link.from as usize].push(i);
    }
    let mut findings = Vec::new();
    let mut gone = BTreeSet::new();
    for weakest in [EdgeKind::Value, EdgeKind::Unmarked] {
        let runs = successors(&loads(n, links, &gone), weakest);
        let mut cut_here = BTreeSet::new();
        for files in cycle_groups(&runs) {
            let group = Group::new(&files, links, &by_file, &gone, weakest);
            let order = group.ordered(group.cuts(links, weakest));
            cut_here.extend(order.iter().map(|(i, _)| *i));
            findings.push(cycle(scan, links, &group, &order, &gone, weakest));
        }
        gone.append(&mut cut_here);
    }
    findings
}

fn cycle(
    scan: &Scan,
    links: &[Link],
    group: &Group,
    order: &[(usize, u64)],
    gone: &BTreeSet<usize>,
    weakest: EdgeKind,
) -> Finding {
    let path = |&file: &u32| scan.graph.paths[file as usize].clone();
    let whole = group.successors(&BTreeSet::new());
    let shortest_loop: Vec<String> = group
        .links
        .iter()
        .find(|(i, ..)| *i == order[0].0)
        .map(|(_, from, runs)| {
            runs.iter()
                .map(|&to| shortest_path(&whole, to, *from))
                .filter(|way| !way.is_empty())
                .min_by_key(|way| way.len())
                .unwrap_or_default()
        })
        .unwrap_or_default()
        .iter()
        .map(|&file| path(&group.files[file as usize]))
        .collect();

    // A potential cycle is scored as if the value cycles were cut already.
    let steps: Vec<BTreeSet<usize>> = (0..=order.len())
        .map(|steps| gone.iter().copied().chain(order[..steps].iter().map(|(i, _)| *i)).collect())
        .collect();
    let totals = totals_without(scan, links, &steps, true);
    let imports: Vec<ImportToChange> = order
        .iter()
        .enumerate()
        .map(|(step, &(i, frees))| ImportToChange {
            frees_files: Some(frees),
            points: Some(totals[step + 1] - totals[step]),
            only_types: links[i].kind() == EdgeKind::Unmarked,
            ..links[i].describe(scan.graph)
        })
        .collect();

    let size = group.files.len();
    let (kind, problem) = if weakest == EdgeKind::Value {
        (Kind::Cycle, format!("{size} files import each other, directly or through one another, when they load."))
    } else {
        (
            Kind::PotentialCycle,
            format!(
                "{size} files import each other, but only through imports that run inside a function or are used only as types. This costs half. The points count from the moment the cycles that exist when the files load are gone."
            ),
        )
    };
    let move_code = "Move the code that both sides need to a file that imports neither, or pass it in as an argument.";
    let types = imports.iter().filter(|import| import.only_types).count();
    let fix = if kind == Kind::Cycle {
        let lazy = group.files.iter().all(|file| {
            language_of(path(file).as_ref()).is_some_and(|language| language.has_lazy_imports())
        });
        let half = if lazy { " Moving an import into a function only halves the cost." } else { "" };
        format!("Remove the imports below, in this order. {move_code}{half}")
    } else if types == imports.len() {
        "Write the imports below as `import type`.".to_string()
    } else if types == 0 {
        format!("Remove the imports below, in this order. {move_code}")
    } else {
        format!("Write `import type` where the list says that it is enough, and remove the other imports. {move_code}")
    };
    Finding {
        kind,
        points: Some(totals[order.len()] - totals[0]),
        problem,
        fix,
        files: group.files.iter().map(path).collect(),
        shortest_loop,
        imports,
        names: Vec::new(),
    }
}

/// `total_without` for each of the cuts. Each scoring holds a bit for every
/// pair of files, so on a huge tree only a few run at once.
fn totals_without(scan: &Scan, links: &[Link], cuts: &[BTreeSet<usize>], mark_types: bool) -> Vec<f64> {
    const MEMORY: usize = 512 << 20;
    let one = scan.graph.len().pow(2) / 8 + 1;
    cuts.chunks((MEMORY / one).max(1))
        .flat_map(|cuts| {
            cuts.par_iter().map(|cut| total_without(scan, links, cut, mark_types)).collect::<Vec<_>>()
        })
        .collect()
}

/// The exact score of the tree without some of its links. With `mark_types`, a
/// link used only for types stays and is written as `import type`. What is
/// known of dead code stays as it is: code that moves elsewhere is not dead.
fn total_without(scan: &Scan, links: &[Link], cut: &BTreeSet<usize>, mark_types: bool) -> f64 {
    if cut.is_empty() {
        return exact_total(&scan.report.metrics);
    }
    let mut graph = scan.graph.clone();
    let mut facts = scan.facts.clone();
    let (marked, cut): (BTreeSet<usize>, BTreeSet<usize>) =
        cut.iter().partition(|&&i| mark_types && links[i].kind() == EdgeKind::Unmarked);
    let marked: BTreeSet<(u32, u32)> = marked.iter().map(|&i| (links[i].from, links[i].to)).collect();
    for (from, to, kind) in &mut graph.edges {
        if marked.contains(&(*from, *to)) {
            *kind = EdgeKind::Marked;
        }
    }
    let cut_from: BTreeSet<u32> = cut.iter().map(|&i| links[i].from).collect();
    let cut_pairs: BTreeSet<(u32, u32)> = cut.iter().map(|&i| (links[i].from, links[i].to)).collect();
    graph.edges.retain(|&(from, to, _)| !cut_pairs.contains(&(from, to)));
    graph.package_edges.retain(|&(from, ..)| !cut_from.contains(&from));
    for (i, link) in links.iter().enumerate() {
        if cut_from.contains(&link.from) && !cut.contains(&i) {
            for import in &link.written {
                graph.package_edges.extend(import.passes.iter().map(|&to| (link.from, to, import.kind)));
            }
        }
    }
    if let Some(violations) = &mut facts.boundaries {
        let gone: BTreeSet<(&str, &str)> = cut_pairs
            .iter()
            .map(|&(from, to)| (scan.graph.paths[from as usize].as_str(), scan.graph.paths[to as usize].as_str()))
            .collect();
        violations.retain(|violation| !gone.contains(&(violation.from.as_str(), violation.to.as_str())));
    }
    exact_total(&score_with(&graph, scan.imports, &facts).metrics)
}

fn boundary_violations(scan: &Scan, links: &[Link]) -> Vec<Finding> {
    let now = exact_total(&scan.report.metrics);
    let number = |path: &String| scan.graph.paths.binary_search(path).ok().map(|i| i as u32);
    let found: Vec<(&BoundaryViolation, usize)> = scan
        .facts
        .boundaries
        .iter()
        .flatten()
        .filter_map(|violation| {
            let pair = (number(&violation.from)?, number(&violation.to)?);
            let i = links.binary_search_by_key(&pair, |link| (link.from, link.to)).ok()?;
            Some((violation, i))
        })
        .collect();
    let cuts: Vec<BTreeSet<usize>> = found.iter().map(|&(_, i)| BTreeSet::from([i])).collect();
    let totals = totals_without(scan, links, &cuts, false);
    found
        .into_iter()
        .zip(totals)
        .map(|((violation, i), total)| {
            Finding {
                kind: Kind::BoundaryViolation,
                points: Some(total - now),
                problem: format!("{} imports {}: {}.", violation.from, violation.to, violation.rule),
                fix: "Remove the import: move the code it needs to where both sides may import it, or pass it in from a higher layer.".to_string(),
                files: vec![violation.from.clone(), violation.to.clone()],
                shortest_loop: Vec::new(),
                imports: vec![links[i].describe(scan.graph)],
                names: Vec::new(),
            }
        })
        .collect()
}

/// Points for a gain of `share` in one metric while the others stay.
fn worth(scan: &Scan, metric: &Metric, share: f64) -> f64 {
    let metrics = &scan.report.metrics;
    let weight: f64 = parts(metrics).iter().filter(|metric| metric.score.is_some()).map(|metric| metric.weight).sum();
    share * metric.weight / weight * 10_000.0
}

fn god_files(scan: &Scan, links: &[Link]) -> Vec<Finding> {
    let graph = scan.graph;
    let budget = FAN_OUT_BUDGET as usize;
    graph
        .edges
        .chunk_by(|a, b| a.0 == b.0)
        .filter(|edges| edges.len() > budget)
        .map(|edges| {
            let file = graph.paths[edges[0].0 as usize].clone();
            let mut directories: BTreeMap<&str, usize> = BTreeMap::new();
            for &(_, to, _) in edges {
                *directories.entry(graph.directory(to as usize)).or_default() += 1;
            }
            let mut directories: Vec<(&str, usize)> = directories.into_iter().collect();
            directories.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let most: Vec<String> =
                directories.iter().take(5).map(|(directory, count)| format!("{count} from {directory}")).collect();
            let excess = edges.len() - budget;
            let imports = edges.iter().filter_map(|&(from, to, _)| {
                let i = links.binary_search_by_key(&(from, to), |link| (link.from, link.to)).ok()?;
                Some(links[i].describe(graph))
            });
            Finding {
                kind: Kind::GodFile,
                points: Some(worth(scan, &scan.report.metrics.fan_out, excess as f64 / graph.edges.len() as f64)),
                problem: format!("{file} imports {} files, {excess} over the budget of {budget}.", edges.len()),
                fix: format!(
                    "Split the file by what it does, or let one file of a directory stand for the others. Most of the imports: {}.",
                    most.join(", ")
                ),
                files: vec![file],
                shortest_loop: Vec::new(),
                imports: imports.collect(),
                names: Vec::new(),
            }
        })
        .collect()
}

fn dead_code(scan: &Scan) -> Vec<Finding> {
    let Some(dead) = &scan.facts.dead_code else { return Vec::new() };
    let whole = (dead.exported_names + scan.graph.len() as u64) as f64;
    let bad = (dead.unused_exports.len() + dead.unreachable_files.len()) as f64;
    // `fixed` unused names and files go away, and `all` names and files with
    // them: an unreachable file takes its used names along.
    let gain = |fixed: usize, all: usize| {
        let (fixed, all) = (fixed as f64, all as f64);
        let left = if whole > all { (bad - fixed) / (whole - all) } else { 0.0 };
        bad / whole - left
    };
    let mut unused: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for export in &dead.unused_exports {
        unused.entry(&export.file).or_default().push(export.name.clone());
    }
    let finding = |kind, file: &str, names: Vec<String>, gain: f64, problem, fix: &str| Finding {
        kind,
        points: Some(worth(scan, &scan.report.metrics.dead_code, gain)),
        problem,
        fix: fix.to_string(),
        files: vec![file.to_string()],
        shortest_loop: Vec::new(),
        imports: Vec::new(),
        names,
    };
    let exported = |path: &String| {
        scan.graph.paths.binary_search(path).map_or(0, |file| scan.files[file].export_names.len())
    };
    let mut findings = Vec::new();
    for file in &dead.unreachable_files {
        // Deleting the file deletes its exports too.
        let names = unused.remove(file.as_str()).unwrap_or_default();
        findings.push(finding(
            Kind::UnreachableFile,
            file,
            names.clone(),
            gain(names.len() + 1, exported(file) + 1),
            format!("No entry reaches {file}."),
            "Delete the file, or add it to `entries` in ascore.toml when something outside the code base starts it.",
        ));
    }
    for (file, names) in unused {
        findings.push(finding(
            Kind::UnusedExports,
            file,
            names.clone(),
            gain(names.len(), names.len()),
            format!("Nothing imports {} of the names {file} exports: {}.", names.len(), names.join(", ")),
            "Delete each name that its own file does not use either, and stop exporting the rest.",
        ));
    }
    findings
}

impl FindingsReport {
    /// The text `ascore findings` prints, at most `limit` findings.
    pub fn render(&self, limit: usize) -> String {
        let score = self.score.map_or("not measured".to_string(), |score| score.to_string());
        if self.findings.is_empty() {
            return format!("The score is {score} of 10000. There are no findings.\n");
        }
        let total = self.findings.len();
        let mut text = format!("The score is {score} of 10000. Findings: {total}, the one worth most first.\n");
        text.push_str("The points say how much the score gains when that finding alone is fixed. They do not add up exactly.\n");
        for (i, finding) in self.findings.iter().take(limit).enumerate() {
            text.push_str(&format!("\n{}. {}{}\n", i + 1, finding.problem, shown(finding.points)));
            if !finding.shortest_loop.is_empty() {
                let mut way = finding.shortest_loop.clone();
                way.push(way[0].clone());
                text.push_str(&format!("   A shortest loop: {}\n", way.join(" → ")));
            }
            text.push_str(&format!("   Fix: {}\n", finding.fix));
            if finding.kind == Kind::GodFile {
                continue;
            }
            for import in &finding.imports {
                text.push_str(&import.render());
            }
        }
        if total > limit {
            text.push_str(&format!("\n{} more findings are not shown. --limit {total} shows them all.\n", total - limit));
        }
        text
    }
}

fn shown(points: Option<f64>) -> String {
    points.map_or(String::new(), |points| format!(" ({points:+.1} points)"))
}

impl ImportToChange {
    fn render(&self) -> String {
        let places: Vec<String> = self
            .places
            .iter()
            .map(|place| match place.line {
                Some(line) => format!("line {line} `{}`", place.specifier),
                None => format!("in its stub `{}`", place.specifier),
            })
            .collect();
        let mut text = format!("   - {} imports {}: {}", self.from, self.to, places.join(", "));
        if self.only_types {
            text.push_str(", `import type` is enough");
        }
        if let Some(files) = self.frees_files {
            text.push_str(&format!(", frees {files} {}", if files == 1 { "file" } else { "files" }));
        }
        text.push_str(&shown(self.points));
        text.push('\n');
        text
    }
}
