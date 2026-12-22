use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ascore::compare::{compare, Rule};
use ascore::config::{FileConfig, DEFAULT_MARGIN};
use ascore::findings::Kind;
use ascore::{analyze_by_rules_of, analyze_timed, Options, Report, Timing};
use clap::{Args, Parser, Subcommand};

/// One number for the architecture quality of a code base.
///
/// Prints an integer from 0 to 10000 (higher is better), computed from the
/// import graph. Runs offline: no network access, no telemetry.
#[derive(Parser)]
#[command(name = "ascore", version, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// The directory to score.
    #[arg(default_value = ".")]
    dir: PathBuf,

    /// Print the full breakdown as JSON instead of the one number.
    #[arg(long)]
    json: bool,

    /// Print the scanned files and the imports between them as JSON instead
    /// of the score.
    #[arg(long)]
    edges: bool,

    #[command(flatten)]
    scan: ScanArgs,
}

#[derive(Args, Clone)]
struct ScanArgs {
    /// Exclude paths matching this pattern (.gitignore syntax, relative to
    /// the scanned directory). Repeatable.
    #[arg(long, value_name = "GLOB")]
    exclude: Vec<String>,

    /// Also scan test files and test directories.
    #[arg(long)]
    include_tests: bool,

    /// Drop the built-in exclusions (dependencies, build output, generated
    /// code, tests). .gitignore files still apply.
    #[arg(long)]
    no_default_excludes: bool,

    /// Print how long each phase took, to standard error.
    #[arg(long)]
    timing: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Compare a head against its base; exit 1 when the head is worse.
    ///
    /// Each side is a directory to scan or a file written by `ascore --json`.
    /// Fails when the head scores more than the margin below the base, has
    /// more dependency cycles than the base, has more files in cycles, or
    /// has more boundary violations (packages and layers of ascore.toml).
    Compare {
        base: PathBuf,
        head: PathBuf,

        /// Points the score may drop [default: 25, or `compare.margin` in
        /// the head's ascore.toml].
        #[arg(long, value_name = "POINTS")]
        margin: Option<i64>,

        /// Do not fail when dependency cycles are added or grow.
        #[arg(long)]
        allow_new_cycles: bool,

        /// Do not fail when boundary violations are added.
        #[arg(long)]
        allow_new_violations: bool,

        /// Also list every finding that the head adds, with its fix. Needs
        /// two directories.
        #[arg(long)]
        findings: bool,

        /// Print both reports and the verdict as JSON.
        #[arg(long)]
        json: bool,

        #[command(flatten)]
        scan: ScanArgs,
    },
    /// List what lowers the score: where it is, how to fix it and what the
    /// fix is worth. The text can be given to an LLM as it is.
    Findings {
        /// The directory to scan.
        #[arg(default_value = ".")]
        dir: PathBuf,

        /// Only findings of this kind. Repeatable.
        #[arg(long, value_name = "KIND")]
        kind: Vec<Kind>,

        /// Print at most this many [default: 20, or all with --json].
        #[arg(long, value_name = "N")]
        limit: Option<usize>,

        /// Print the findings as JSON.
        #[arg(long)]
        json: bool,

        #[command(flatten)]
        scan: ScanArgs,
    },
}

/// How many findings the text shows unless asked for more.
const SHOWN_FINDINGS: usize = 20;

/// The system allocator of a static (musl) build is several times slower
/// under threads; mimalloc is the same speed on every platform.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Parsers recurse into nested expressions, and an overflow aborts the run.
/// The system gives a thread only the part of its stack that it touches.
const STACK_BYTES: usize = 256 << 20;

/// `calloc` for the Go parser: the plain binding of mimalloc has none.
unsafe extern "C" fn zeroed(count: usize, size: usize) -> *mut std::ffi::c_void {
    match count.checked_mul(size) {
        // SAFETY: mimalloc takes any size.
        Some(bytes) => unsafe { libmimalloc_sys::mi_zalloc(bytes) },
        None => std::ptr::null_mut(),
    }
}

fn main() -> ExitCode {
    // The Go parser is C and would call the system allocator past the global one.
    // SAFETY: nothing has called tree-sitter yet, no other thread runs, and the
    // four functions are mimalloc's own.
    unsafe {
        tree_sitter::set_allocator(Some(tree_sitter::Allocator {
            malloc: libmimalloc_sys::mi_malloc,
            calloc: zeroed,
            realloc: libmimalloc_sys::mi_realloc,
            free: libmimalloc_sys::mi_free,
        }));
    }
    let cli = Cli::parse();
    match rayon::ThreadPoolBuilder::new().stack_size(STACK_BYTES).build() {
        // All of it, because rayon reads a tree of one file on the calling thread.
        Ok(pool) => pool.install(|| run(cli)),
        // The machine limits address space: the usual stacks do for ordinary code.
        Err(_) => run(cli),
    }
}

fn run(cli: Cli) -> ExitCode {
    let result = match cli.command {
        None if cli.edges => edges(&cli.dir, &cli.scan),
        None => score(&cli.dir, cli.json, &cli.scan),
        Some(Command::Compare {
            base,
            head,
            margin,
            allow_new_cycles,
            allow_new_violations,
            findings,
            json,
            scan,
        }) => run_compare(&base, &head, margin, allow_new_cycles, allow_new_violations, findings, json, &scan),
        Some(Command::Findings { dir, kind, limit, json, scan }) => run_findings(&dir, &kind, limit, json, &scan),
    };
    match result {
        Ok(code) => code,
        Err(message) => {
            eprintln!("ascore: {message}");
            ExitCode::from(2)
        }
    }
}

fn options(scan: &ScanArgs) -> Options {
    Options {
        exclude: scan.exclude.clone(),
        include_tests: scan.include_tests,
        no_default_excludes: scan.no_default_excludes,
        ..Options::default()
    }
}

fn scan_dir(dir: &Path, scan: &ScanArgs) -> Result<Report, String> {
    report_scan(dir, scan, analyze_timed(dir, &options(scan))?)
}

/// Scans `dir` with the rules (`entries`, `packages`, `layers`) of the
/// `ascore.toml` in `rules_root`.
fn scan_dir_by_rules_of(
    dir: &Path,
    rules_root: &Path,
    scan: &ScanArgs,
) -> Result<Report, String> {
    report_scan(dir, scan, analyze_by_rules_of(dir, rules_root, &options(scan))?)
}

fn report_scan(
    dir: &Path,
    scan: &ScanArgs,
    (report, timing): (Report, Timing),
) -> Result<Report, String> {
    if report.counts.files == 0 {
        eprintln!(
            "ascore: no source files found in {} (after exclusions)",
            dir.display()
        );
    }
    if scan.timing {
        eprintln!(
            "{}: walk {:.1?}, parse {:.1?}, resolve {:.1?}, score {:.1?}",
            dir.display(),
            timing.walk,
            timing.parse,
            timing.resolve,
            timing.score
        );
    }
    Ok(report)
}

fn edges(dir: &Path, scan: &ScanArgs) -> Result<ExitCode, String> {
    let graph = ascore::import_graph(dir, &options(scan))?;
    let edges: Vec<_> = graph.edges.iter().map(|&(from, to, _)| [from, to]).collect();
    println!("{}", to_json(&serde_json::json!({ "files": graph.paths, "edges": edges }))?);
    Ok(ExitCode::SUCCESS)
}

fn score(dir: &Path, json: bool, scan: &ScanArgs) -> Result<ExitCode, String> {
    let report = scan_dir(dir, scan)?;
    if json {
        println!("{}", to_json(&report)?);
    } else {
        match report.score {
            Some(score) => println!("{score}"),
            None => {
                println!("not measured");
                eprintln!(
                    "ascore: not measured: fewer than half of the files import or are imported by another scanned file ({} of {})",
                    report.counts.connected_files, report.counts.files
                );
                let folders = unconnected_folders(&ascore::import_graph(dir, &options(scan))?);
                if !folders.is_empty() {
                    let named: Vec<String> = folders.iter().map(|(folder, files)| format!("{folder} ({files})")).collect();
                    eprintln!(
                        "ascore: most of the files without such imports are in: {}. If a folder holds no source, leave it out with --exclude",
                        named.join(", ")
                    );
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// The folders that hold most of the files with no import to or from another
/// scanned file: up to three, none smaller than a tenth of the first, each as a pattern for `--exclude` with its
/// count of such files, largest first. Empty when they hold fewer than half
/// of those files, as in a tree of scripts that lie side by side.
///
/// A folder is named when at least four in five of its files are such, and no
/// folder above it is. When one folder inside it holds nine in ten of those
/// files, that one is named instead. Folders of one name are named once, as
/// `**/name/`, when four in five of the files in all folders of that name are
/// such: the migrations of a Django project lie in one folder for each
/// application. Any other folder is named from the root, with a slash in
/// front, so that the pattern cannot match a folder of the same name deeper.
fn unconnected_folders(graph: &ascore::graph::Graph) -> Vec<(String, usize)> {
    let mut connected = vec![false; graph.paths.len()];
    for &(from, to, _) in &graph.edges {
        connected[from as usize] = true;
        connected[to as usize] = true;
    }
    let mostly = |&(files, unconnected): &(usize, usize)| unconnected * 5 >= files * 4;
    let name_of = |folder: &'_ str| -> String { folder.rsplit('/').next().unwrap_or(folder).to_string() };
    // Folder: its files, and those of them that are unconnected.
    let mut folders: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (path, &connected) in graph.paths.iter().zip(&connected) {
        for (slash, _) in path.match_indices('/') {
            let counts = folders.entry(&path[..slash]).or_default();
            counts.0 += 1;
            counts.1 += usize::from(!connected);
        }
    }
    // Name: the folders of that name, their files, and the unconnected among them.
    // A folder below another of its own name is counted in that one already.
    let mut names: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for (&folder, &(files, unconnected)) in &folders {
        let name = name_of(folder);
        if folder.split('/').filter(|part| *part == name).count() == 1 {
            let entry = names.entry(name).or_default();
            *entry = (entry.0 + 1, entry.1 + files, entry.2 + unconnected);
        }
    }
    let mut named: BTreeMap<String, usize> = BTreeMap::new();
    for &folder in folders.keys() {
        let below_another = folder.match_indices('/').any(|(slash, _)| mostly(&folders[&folder[..slash]]));
        if !mostly(&folders[folder]) || below_another {
            continue;
        }
        // One folder inside may hold nearly all of them, as the test data of a crate does.
        let mut folder = folder;
        while let Some(inside) = folders.iter().find_map(|(&inside, &(_, files))| {
            let directly = inside.strip_prefix(folder).and_then(|rest| rest.strip_prefix('/')).is_some_and(|name| !name.contains('/'));
            (directly && files * 10 >= folders[folder].1 * 9).then_some(inside)
        }) {
            folder = inside;
        }
        let (count, files, unconnected) = names[&name_of(folder)];
        if count > 1 && mostly(&(files, unconnected)) {
            named.insert(format!("**/{}/", name_of(folder)), unconnected);
        } else {
            named.insert(format!("/{folder}/"), folders[folder].1);
        }
    }
    let mut named: Vec<(String, usize)> = named.into_iter().collect();
    named.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    named.truncate(3);
    // A folder with a handful of files beside one with hundreds is noise.
    let largest = named.first().map_or(0, |(_, files)| *files);
    named.retain(|(_, files)| files * 10 >= largest);
    let unconnected = connected.iter().filter(|&&connected| !connected).count();
    if named.iter().map(|(_, files)| files).sum::<usize>() * 2 < unconnected {
        named.clear();
    }
    named
}

/// A side of a comparison: a directory is scanned, a file is read as a
/// report written by `ascore --json`.
/// When `rules_root` is given, a directory is scanned by the rules of that
/// directory's `ascore.toml`.
fn load_side(path: &Path, rules_root: Option<&Path>, scan: &ScanArgs) -> Result<Report, String> {
    if path.is_dir() {
        return match rules_root {
            Some(rules_root) => scan_dir_by_rules_of(path, rules_root, scan),
            None => scan_dir(path, scan),
        };
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|e| format!("{} is not an ascore --json report: {e}", path.display()))
}

#[allow(clippy::too_many_arguments)]
fn run_compare(
    base: &Path,
    head: &Path,
    margin: Option<i64>,
    allow_new_cycles: bool,
    allow_new_violations: bool,
    findings: bool,
    json: bool,
    scan: &ScanArgs,
) -> Result<ExitCode, String> {
    if findings && !(base.is_dir() && head.is_dir()) {
        return Err("--findings needs two directories: a --json report does not hold the imports".to_string());
    }
    // The rule's defaults come from the head: a pull request may adjust the
    // rule, and the diff shows that it did.
    let file = if head.is_dir() { FileConfig::load(head)? } else { FileConfig::default() };
    let rule = Rule {
        margin: margin.or(file.compare.margin).unwrap_or(DEFAULT_MARGIN),
        allow_new_cycles: allow_new_cycles || file.compare.allow_new_cycles.unwrap_or(false),
        allow_new_violations: allow_new_violations
            || file.compare.allow_new_violations.unwrap_or(false),
    };
    // When both sides are directories, the base is measured by the head's
    // rules, so that a head which introduces rules is compared with a base
    // measured the same way.
    let (base_report, head_report, added) = if findings {
        let added = ascore::find_added(base, head, &options(scan))?;
        (report_scan(base, scan, added.base)?, report_scan(head, scan, added.head)?, Some(added.findings))
    } else {
        let base_rules_root = (base.is_dir() && head.is_dir()).then_some(head);
        (load_side(base, base_rules_root, scan)?, load_side(head, None, scan)?, None)
    };
    let verdict = compare(&base_report, &head_report, rule);
    if json {
        let mut value = serde_json::json!({
            "passed": verdict.passed(),
            "margin": rule.margin,
            "allow_new_cycles": rule.allow_new_cycles,
            "allow_new_violations": rule.allow_new_violations,
            "failures": verdict.failures,
            "files_new_in_cycles": verdict.files_new_in_cycles.items,
            "files_new_in_potential_cycles": verdict.files_new_in_potential_cycles.items,
            "new_boundary_violations": verdict.new_boundary_violations.items,
            "lists_complete": verdict.files_new_in_cycles.complete
                && verdict.files_new_in_potential_cycles.complete
                && verdict.new_boundary_violations.complete,
            "base": base_report,
            "head": head_report,
        });
        if let Some(added) = added {
            value["findings_version"] = added.findings_version.into();
            value["findings"] = serde_json::to_value(added.findings).map_err(|e| e.to_string())?;
        }
        println!("{}", to_json(&value)?);
    } else {
        print!("{}", verdict.render(rule));
        if let Some(added) = added {
            print!("\n{}", added.render_added());
        }
    }
    Ok(if verdict.passed() { ExitCode::SUCCESS } else { ExitCode::from(1) })
}

fn run_findings(
    dir: &Path,
    kinds: &[Kind],
    limit: Option<usize>,
    json: bool,
    scan: &ScanArgs,
) -> Result<ExitCode, String> {
    let mut report = ascore::find(dir, &options(scan), kinds)?;
    if json {
        report.findings.truncate(limit.unwrap_or(usize::MAX));
        println!("{}", to_json(&report)?);
    } else {
        print!("{}", report.render(limit.unwrap_or(SHOWN_FINDINGS)));
    }
    Ok(ExitCode::SUCCESS)
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}
