//! "Why the number is stable": small pull requests move the score by a few
//! points, structural damage by more than the default margin of 25.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ascore::compare::{compare, Rule};
use common::{scan, write_tree};

const DIRS: usize = 15;
const PER_DIR: usize = 20;

/// A tiny deterministic generator (no randomness crate).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn name(dir: usize, file: usize) -> String {
    format!("src/d{dir:02}/f{file:02}.ts")
}

/// 300 files in 15 directories. Directory number is the layer: a file imports
/// only earlier files of its own directory or files of lower directories, so
/// the base is acyclic. Each file has 2 to 5 import attempts.
fn generate() -> BTreeMap<String, Vec<String>> {
    let mut rng = Lcg(42);
    let mut files = BTreeMap::new();
    for d in 0..DIRS {
        for f in 0..PER_DIR {
            let mut targets = BTreeSet::new();
            for _ in 0..2 + rng.below(4) {
                let same_dir = f > 0 && (d == 0 || rng.below(10) < 6);
                if same_dir {
                    targets.insert(name(d, rng.below(f)));
                } else if d > 0 {
                    targets.insert(name(rng.below(d), rng.below(PER_DIR)));
                }
            }
            files.insert(name(d, f), targets.into_iter().collect());
        }
    }
    files
}

fn render(files: &BTreeMap<String, Vec<String>>) -> Vec<(String, String)> {
    files
        .iter()
        .map(|(path, imports)| {
            let from = Path::new(path).parent().unwrap();
            let mut text = String::from("export const value = 1;\n");
            for target in imports {
                let rel = pathdiff(Path::new(target), from);
                text.push_str(&format!("import '{rel}';\n"));
            }
            (path.clone(), text)
        })
        .collect()
}

/// Relative import specifier from directory `from` to file `target`.
fn pathdiff(target: &Path, from: &Path) -> String {
    let target_dir = target.parent().unwrap();
    let file = target.file_stem().unwrap().to_str().unwrap();
    if target_dir == from {
        format!("./{file}.js")
    } else {
        format!("../{}/{file}.js", target_dir.file_name().unwrap().to_str().unwrap())
    }
}

fn score_of(files: &BTreeMap<String, Vec<String>>) -> ascore::Report {
    let dir = tempfile::tempdir().unwrap();
    let rendered = render(files);
    let refs: Vec<(&str, &str)> = rendered.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    write_tree(dir.path(), &refs);
    let report = scan(dir.path());
    fs::remove_dir_all(dir.path()).ok();
    report
}

fn assert_small(label: &str, base: &ascore::Report, head: &ascore::Report) {
    assert_moves_at_most(label, base, head, 10);
}

fn assert_moves_at_most(label: &str, base: &ascore::Report, head: &ascore::Report, bound: i64) {
    let delta = i64::from(head.score.unwrap()) - i64::from(base.score.unwrap());
    println!("STABILITY {label}: {:?} -> {:?} (delta {delta:+})", base.score, head.score);
    assert!(delta.abs() <= bound, "{label}: moved by {delta}");
    // An ordinary change passes the default margin, in both directions.
    let rule = Rule { margin: 25, allow_new_cycles: false, allow_new_violations: false };
    assert!(compare(base, head, rule).passed(), "{label}: base -> mutated fails compare");
    assert!(compare(head, base, rule).passed(), "{label}: mutated -> base fails compare");
}

fn assert_damage(label: &str, base: &ascore::Report, head: &ascore::Report) {
    let delta = i64::from(head.score.unwrap()) - i64::from(base.score.unwrap());
    println!("STABILITY {label}: {:?} -> {:?} (delta {delta:+})", base.score, head.score);
    assert!(
        i64::from(base.score.unwrap()) - i64::from(head.score.unwrap()) > 25,
        "{label}: dropped by only {}",
        i64::from(base.score.unwrap()) - i64::from(head.score.unwrap())
    );
    let verdict = compare(base, head, Rule { margin: 25, allow_new_cycles: false, allow_new_violations: false });
    assert!(!verdict.passed(), "{label}: compare passed");
}

#[test]
fn generated_base_is_a_realistic_acyclic_code_base() {
    let base = score_of(&generate());
    println!("STABILITY base: score {:?} files {} edges {}", base.score, base.counts.files, base.counts.edges);
    assert_eq!(base.counts.files, 300);
    assert_eq!(base.counts.cycles, 0);
    assert!(base.counts.edges > 600);
}

#[test]
fn adding_a_new_file_with_three_imports() {
    let base_files = generate();
    let mut head = base_files.clone();
    head.insert(
        name(7, 99),
        vec![name(3, 4), name(5, 6), name(7, 2)],
    );
    assert_small("new file with 3 imports", &score_of(&base_files), &score_of(&head));
}

#[test]
fn adding_one_import_to_an_existing_file() {
    let base_files = generate();
    let mut head = base_files.clone();
    let imports = head.get_mut(&name(10, 5)).unwrap();
    let extra = name(4, 3);
    if !imports.contains(&extra) {
        imports.push(extra);
    }
    assert_small("one more import", &score_of(&base_files), &score_of(&head));
}

#[test]
fn deleting_a_leaf_file_nobody_imports() {
    let base_files = generate();
    let imported: BTreeSet<&String> = base_files.values().flatten().collect();
    let leaf = base_files
        .keys()
        .rev()
        .find(|f| !imported.contains(f))
        .expect("a file nobody imports")
        .clone();
    let mut head = base_files.clone();
    head.remove(&leaf);
    assert_small("delete a leaf", &score_of(&base_files), &score_of(&head));
}

#[test]
fn adding_three_files_in_a_new_directory() {
    let base_files = generate();
    let mut head = base_files.clone();
    // c -> b -> a in a line, and a imports one existing file.
    head.insert("src/d15/a.ts".into(), vec![name(2, 4)]);
    head.insert("src/d15/b.ts".into(), vec!["src/d15/a.ts".into()]);
    head.insert("src/d15/c.ts".into(), vec!["src/d15/b.ts".into()]);
    // A whole new folder is 1 % of the code base added at once: it may move the
    // score more than a single file (20 points), still well inside the margin.
    assert_moves_at_most("three files in a new directory", &score_of(&base_files), &score_of(&head), 20);
}

#[test]
fn a_file_that_starts_importing_eighty_others_is_caught() {
    let base_files = generate();
    let mut head = base_files.clone();
    let top = name(DIRS - 1, PER_DIR - 1);
    let mut targets: BTreeSet<String> = head[&top].iter().cloned().collect();
    'outer: for d in 0..DIRS - 1 {
        for f in 0..PER_DIR {
            targets.insert(name(d, f));
            if targets.len() >= 80 {
                break 'outer;
            }
        }
    }
    assert!(targets.len() >= 80);
    head.insert(top, targets.into_iter().collect());
    assert_damage("file importing 80 others", &score_of(&base_files), &score_of(&head));
}

#[test]
fn closing_a_cycle_through_a_long_chain_is_caught() {
    let base_files = generate();
    // The root file of the lowest layer, and the highest-layer file that
    // transitively depends on it.
    let low = name(0, 0);
    let mut reaches_low: BTreeSet<String> = BTreeSet::new();
    loop {
        let before = reaches_low.len();
        for (file, imports) in &base_files {
            if imports.iter().any(|i| *i == low || reaches_low.contains(i)) {
                reaches_low.insert(file.clone());
            }
        }
        if reaches_low.len() == before {
            break;
        }
    }
    let high = reaches_low.iter().next_back().expect("something depends on the lowest file").clone();
    assert!(high.starts_with("src/d14/") || high.starts_with("src/d13/"), "{high}");
    let mut head = base_files.clone();
    head.get_mut(&low).unwrap().push(high);
    let head_report = score_of(&head);
    assert!(head_report.counts.cycles >= 1);
    assert_damage("cycle between lowest and highest layer", &score_of(&base_files), &head_report);
}

/// Like `render`, but every import names what it uses, so that an export
/// nobody names counts as unused.
fn render_named(files: &BTreeMap<String, Vec<String>>) -> Vec<(String, String)> {
    files
        .iter()
        .map(|(path, imports)| {
            let from = Path::new(path).parent().unwrap();
            let mut text = String::from("export const value = 1;\n");
            for (i, target) in imports.iter().enumerate() {
                let rel = pathdiff(Path::new(target), from);
                text.push_str(&format!("import {{ value as v{i} }} from '{rel}';\nexport const w{i} = v{i};\n"));
            }
            (path.clone(), text)
        })
        .collect()
}

#[test]
fn adding_one_unused_export_moves_the_score_a_little() {
    let base_files = generate();
    // A file that other files import, so that its new export is judged.
    let imported = base_files.values().flatten().next().expect("some import exists").clone();
    let score_named = |extra: Option<&str>| {
        let dir = tempfile::tempdir().unwrap();
        let mut rendered = render_named(&base_files);
        if let Some(extra) = extra {
            let file = rendered.iter_mut().find(|(path, _)| *path == imported).unwrap();
            file.1.push_str(extra);
        }
        let refs: Vec<(&str, &str)> = rendered.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        write_tree(dir.path(), &refs);
        // Dead code is measured only with entries: the top directory is the entry.
        write_tree(dir.path(), &[("ascore.toml", "entries = [\"/src/d14/*.ts\"]\n")]);
        scan(dir.path())
    };
    let base = score_named(None);
    let head = score_named(Some("export const extra = 2;\n"));
    assert_eq!(head.counts.unused_exports, base.counts.unused_exports + 1);
    assert_small("one new unused export", &base, &head);
}
