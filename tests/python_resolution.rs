//! How Python imports are read and how they become edges.

mod common;

use std::path::Path;

use ascore::lang::python::Python;
use ascore::lang::{Import, Language, SourceFile};
use ascore::resolve::build_graph;
use ascore::scan::{parse_all, walk_tree};
use ascore::Options;
use common::{report_json, tree};

fn read(text: &str) -> SourceFile {
    Python.parse(Path::new("m.py"), text)
}

fn import(specifier: &str, names: &[&str], whole: bool, type_only: bool, lines: &[u32]) -> Import {
    Import {
        specifier: specifier.to_string(),
        type_only,
        unused_as_value: false,
        lazy: false,
        test: false,
        names: names.iter().map(|n| n.to_string()).collect(),
        whole,
        lines: lines.to_vec(),
        file: None,
    }
}

/// The edges as `"from -> to"` lines, then the external and the missing
/// relative imports.
fn resolve(files: &[(&str, &str)]) -> (Vec<String>, u64, u64) {
    let dir = tree(files);
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    let parsed = parse_all(&tree);
    let (graph, counts, _) = build_graph(&tree, &parsed, None);
    let mut edges: Vec<String> = graph
        .edges
        .iter()
        .map(|(from, to, _)| format!("{} -> {}", graph.paths[*from as usize], graph.paths[*to as usize]))
        .collect();
    edges.sort();
    (edges, counts.external, counts.unresolved_relative)
}

fn edges(files: &[(&str, &str)]) -> Vec<String> {
    resolve(files).0
}

#[test]
fn import_and_import_as_are_whole_module_imports() {
    let file = read("import a.b\nimport a.b as c\nimport os, sys\n");
    assert_eq!(
        file.imports,
        [
            import("a.b", &[], true, false, &[1, 2]),
            import("os", &[], true, false, &[3]),
            import("sys", &[], true, false, &[3]),
        ]
    );
}

#[test]
fn from_import_gives_one_import_per_name() {
    let file = read("from a.b import c, d as e\n");
    assert_eq!(file.imports, [import("a.b:c", &["c"], false, false, &[1]), import("a.b:d", &["d"], false, false, &[1])]);
}

#[test]
fn star_import_is_a_whole_module_import() {
    assert_eq!(read("from a.b import *\n").imports, [import("a.b", &[], true, false, &[1])]);
}

#[test]
fn relative_imports_keep_their_dots() {
    let file = read("from . import x\nfrom ..pkg import y\nfrom .m import *\n");
    assert_eq!(
        file.imports,
        [import(".:x", &["x"], false, false, &[1]), import("..pkg:y", &["y"], false, false, &[2]), import(".m", &[], true, false, &[3])]
    );
}

#[test]
fn type_checking_block_marks_its_imports_type_only() {
    let file = read(
        "from typing import TYPE_CHECKING\nimport typing\n\
         if TYPE_CHECKING:\n    import a\nelse:\n    import b\n\
         if typing.TYPE_CHECKING:\n    from c import d\n",
    );
    let type_only: Vec<_> = file.imports.iter().map(|i| (i.specifier.as_str(), i.type_only)).collect();
    assert_eq!(
        type_only,
        [("typing:TYPE_CHECKING", false), ("typing", false), ("a", true), ("b", false), ("c:d", true)]
    );
}

#[test]
fn imports_inside_functions_classes_and_try_blocks_are_read() {
    let file = read(
        "def f():\n    import a\nclass C:\n    import b\ntry:\n    import c\nexcept ImportError:\n    import d\n\
         if x:\n    import e\n",
    );
    let specifiers: Vec<_> = file.imports.iter().map(|i| i.specifier.as_str()).collect();
    assert_eq!(specifiers, ["a", "b", "c", "d", "e"]);
}

#[test]
fn a_file_with_a_syntax_error_still_gives_its_readable_imports() {
    let file = read("import a\ndef broken(:\n    pass\nfrom b import c\nclass K(\n");
    let specifiers: Vec<_> = file.imports.iter().map(|i| i.specifier.as_str()).collect();
    assert!(specifiers.contains(&"a") && specifiers.contains(&"b:c"), "{specifiers:?}");
}

#[test]
fn classes_and_functions_are_exports() {
    let file = read("import a\nx = 1\nclass B: pass\ndef f(): pass\nasync def g(): pass\nif x:\n    def hidden(): pass\n");
    assert_eq!(file.exports, 3);
    assert_eq!(file.export_names, ["B", "f", "g"]);
    assert_eq!(file.abstract_exports, 0);
}

#[test]
fn all_limits_the_exports_to_the_names_it_lists() {
    let file = read("__all__ = ['A', 'f', 'CONSTANT']\nclass A: pass\nclass B: pass\ndef f(): pass\ndef g(): pass\n");
    assert_eq!(file.exports, 2);
    assert_eq!(file.export_names, ["A", "f"]);
    let tuple = read("__all__ = ('B',)\nclass A: pass\nclass B: pass\n");
    assert_eq!(tuple.export_names, ["B"]);
}

#[test]
fn all_that_is_not_a_plain_list_of_strings_is_ignored() {
    let file = read("__all__ = ['A'] + other\nclass A: pass\nclass B: pass\n");
    assert_eq!(file.export_names, ["A", "B"]);
    let file = read("__all__ = ['A', name]\nclass A: pass\nclass B: pass\n");
    assert_eq!(file.export_names, ["A", "B"]);
}

#[test]
fn abstract_classes_by_each_rule() {
    let file = read(
        "class A(ABC): pass\n\
         class B(abc.ABC): pass\n\
         class C(Protocol): pass\n\
         class D(typing.Protocol): pass\n\
         class E(Protocol[T]): pass\n\
         class F(metaclass=ABCMeta): pass\n\
         class G(metaclass=abc.ABCMeta): pass\n\
         class H(Base): pass\n\
         class I: pass\n",
    );
    assert_eq!(file.exports, 9);
    assert_eq!(file.abstract_exports, 7);
}

#[test]
fn absolute_import_resolves_to_a_module_file() {
    assert_eq!(edges(&[("a.py", "import b\n"), ("b.py", "")]), ["a.py -> b.py"]);
    assert_eq!(edges(&[("a.py", "import p.b as c\n"), ("p/b.py", "")]), ["a.py -> p/b.py"]);
    assert_eq!(edges(&[("a.py", "from p import *\n"), ("p/__init__.py", "x = 1\n")]), ["a.py -> p/__init__.py"]);
}

#[test]
fn from_import_prefers_the_submodule_to_the_package_file() {
    let files = [("a.py", "from p import b\n"), ("p/__init__.py", ""), ("p/b.py", "")];
    assert_eq!(edges(&files), ["a.py -> p/b.py"]);
}

#[test]
fn from_import_of_a_name_falls_back_to_the_module() {
    let files = [("a.py", "from p import thing\n"), ("p/__init__.py", "thing = 1\n")];
    assert_eq!(edges(&files), ["a.py -> p/__init__.py"]);
    let files = [("a.py", "from p.m import thing\n"), ("p/m.py", "thing = 1\n")];
    assert_eq!(edges(&files), ["a.py -> p/m.py"]);
}

#[test]
fn a_module_file_wins_over_a_package_of_the_same_name() {
    let files = [("a.py", "import p\n"), ("p.py", ""), ("p/__init__.py", "")];
    assert_eq!(edges(&files), ["a.py -> p.py"]);
}

#[test]
fn a_directory_without_init_is_a_namespace_package() {
    let files = [("a.py", "import ns.sub.m\n"), ("ns/sub/m.py", "")];
    assert_eq!(edges(&files), ["a.py -> ns/sub/m.py"]);
}

#[test]
fn src_layout_is_a_source_root() {
    let files = [("src/pkg/a.py", "import pkg.b\n"), ("src/pkg/b.py", ""), ("c.py", "import pkg.b\n")];
    assert_eq!(edges(&files), ["c.py -> src/pkg/b.py", "src/pkg/a.py -> src/pkg/b.py"]);
}

#[test]
fn pyproject_directory_and_where_are_source_roots() {
    let files = [
        ("svc/pyproject.toml", "[tool.setuptools.packages.find]\nwhere = [\"lib\"]\n"),
        ("svc/lib/core/m.py", ""),
        ("svc/app.py", "import core.m\n"),
        ("svc/other.py", "import app\n"),
    ];
    assert_eq!(edges(&files), ["svc/app.py -> svc/lib/core/m.py", "svc/other.py -> svc/app.py"]);
}

#[test]
fn poetry_packages_from_is_a_source_root() {
    let files = [
        ("pyproject.toml", "[tool.poetry]\npackages = [{ include = \"core\", from = \"libs\" }]\n"),
        ("libs/core/m.py", ""),
        ("a.py", "import core.m\n"),
    ];
    assert_eq!(edges(&files), ["a.py -> libs/core/m.py"]);
}

#[test]
fn a_broken_pyproject_still_gives_its_directory_and_src() {
    let files = [("svc/pyproject.toml", "this is [ not toml"), ("svc/src/core/m.py", ""), ("a.py", "import core.m\n")];
    // The root `svc/src` is still known, so the import resolves.
    assert_eq!(edges(&files), ["a.py -> svc/src/core/m.py"]);
}

#[test]
fn the_deepest_root_containing_the_importer_wins() {
    let files = [
        ("m.py", ""),
        ("svc/pyproject.toml", ""),
        ("svc/m.py", ""),
        ("svc/a.py", "import m\n"),
        ("other/b.py", "import m\n"),
    ];
    assert_eq!(edges(&files), ["other/b.py -> m.py", "svc/a.py -> svc/m.py"]);
}

#[test]
fn a_root_not_containing_the_importer_is_tried_after_the_others() {
    let files = [("svc/pyproject.toml", ""), ("svc/only_here.py", ""), ("a.py", "import only_here\n")];
    assert_eq!(edges(&files), ["a.py -> svc/only_here.py"]);
}

#[test]
fn pyi_is_the_fallback_when_there_is_no_py() {
    let files = [("a.py", "import b\nimport c\n"), ("b.pyi", ""), ("c/__init__.pyi", "")];
    assert_eq!(edges(&files), ["a.py -> b.pyi", "a.py -> c/__init__.pyi"]);
    let files = [("a.py", "import b\n"), ("b.py", ""), ("b.pyi", "")];
    assert_eq!(edges(&files), ["a.py -> b.py"]);
}

#[test]
fn relative_import_with_one_dot_from_a_module() {
    let files = [("p/a.py", "from . import b\nfrom .c import f\n"), ("p/b.py", ""), ("p/c.py", ""), ("p/__init__.py", "")];
    assert_eq!(edges(&files), ["p/a.py -> p/b.py", "p/a.py -> p/c.py"]);
}

#[test]
fn relative_import_with_one_dot_from_an_init_file() {
    let files = [("p/__init__.py", "from . import b\nfrom .c import f\n"), ("p/b.py", ""), ("p/c.py", "")];
    assert_eq!(edges(&files), ["p/__init__.py -> p/b.py", "p/__init__.py -> p/c.py"]);
}

#[test]
fn relative_import_with_two_dots_goes_to_the_parent_directory() {
    let files = [
        ("p/q/a.py", "from .. import b\nfrom ..c import f\n"),
        ("p/b.py", ""),
        ("p/c.py", ""),
        ("p/q/__init__.py", ""),
    ];
    assert_eq!(edges(&files), ["p/q/a.py -> p/b.py", "p/q/a.py -> p/c.py"]);
    let files = [("p/q/__init__.py", "from .. import b\n"), ("p/b.py", "")];
    assert_eq!(edges(&files), ["p/q/__init__.py -> p/b.py"]);
}

#[test]
fn relative_import_of_a_name_that_is_no_module_is_missing() {
    // `_speedups` is compiled or excluded: an edge to `__init__.py` would
    // close a cycle with the package file that imports `a`.
    let files = [("p/a.py", "from . import _speedups\n"), ("p/__init__.py", "from .a import f\n")];
    assert_eq!(resolve(&files), (vec!["p/__init__.py -> p/a.py".to_string()], 0, 1));
}

#[test]
fn relative_import_of_a_name_the_init_file_binds_is_an_edge_to_it() {
    let files = [("p/a.py", "from . import thing\n"), ("p/__init__.py", "thing = 1\n")];
    assert_eq!(edges(&files), ["p/a.py -> p/__init__.py"]);
}

#[test]
fn type_checking_counts_under_any_name_of_typing() {
    let file = read("import typing as t\nif t.TYPE_CHECKING:\n    from b import B\n");
    assert!(file.imports.iter().any(|i| i.specifier == "b:B" && i.type_only));
}

#[test]
fn a_package_json_does_not_make_a_source_root() {
    let files = [("web/package.json", "{}"), ("web/config.py", ""), ("api/app.py", "import config\n")];
    assert_eq!(resolve(&files), (vec![], 1, 0));
}

#[test]
fn the_nearest_root_that_has_the_module_wins_over_a_submodule_elsewhere() {
    let files = [
        ("svc1/pyproject.toml", ""),
        ("svc1/common.py", "helper = 1\n"),
        ("svc1/x.py", "from common import helper\n"),
        ("svc2/pyproject.toml", ""),
        ("svc2/common/helper.py", ""),
    ];
    assert_eq!(edges(&files), ["svc1/x.py -> svc1/common.py"]);
}

#[test]
fn private_names_are_not_exports_and_an_extended_all_is_not_trusted() {
    let file = read("def _helper(): pass\ndef run(): pass\n");
    assert_eq!(file.export_names, ["run"]);
    let file = read("__all__ = ['A']\n__all__ += ['B']\nclass A: pass\nclass B: pass\n");
    assert_eq!(file.export_names, ["A", "B"]);
}

#[test]
fn relative_imports_do_not_use_the_roots() {
    let files = [("src/p/a.py", "from .m import f\n"), ("p/m.py", ""), ("m.py", "")];
    assert_eq!(resolve(&files), (vec![], 0, 1));
}

#[test]
fn an_unresolved_absolute_import_is_external() {
    assert_eq!(resolve(&[("a.py", "import os\nfrom numpy import array\nimport requests.adapters\n")]), (vec![], 3, 0));
}

#[test]
fn an_unresolved_relative_import_is_missing() {
    assert_eq!(resolve(&[("a.py", "from . import nothing\nfrom .gone import f\nfrom ... import far\n")]), (vec![], 0, 3));
}

#[test]
fn a_submodule_import_uses_the_module_as_a_whole_for_dead_code() {
    let main = "from pkg import util\nutil.run()\n";
    let util = "def run(): pass\ndef other(): pass\n";
    let unused = |files: &[(&str, &str)]| {
        let dir = tree(files);
        let r = report_json(dir.path());
        r["offenders"]["unused_exports"].as_array().unwrap().len()
    };
    let config = ("ascore.toml", "entries = [\"/main.py\"]\n");
    // `util` is a module: nothing in it is reported as unused.
    assert_eq!(unused(&[config, ("main.py", main), ("pkg/util.py", util)]), 0);
    // `run` is a name in the module: `other` is unused.
    let named = "from pkg.util import run\nrun()\n";
    assert_eq!(unused(&[config, ("main.py", named), ("pkg/util.py", util)]), 1);
}

#[test]
fn an_import_closes_a_cycle_through_the_parent_package_it_runs() {
    // `cli` runs `app/__init__.py` on the way to `app/db.py`, and that file imports `cli`.
    let r = common::scan(tree(&[("app/__init__.py", "import cli\n"), ("app/db.py", ""), ("cli.py", "import app.db\n")]).path());
    assert_eq!((r.counts.cycles, r.counts.files_in_cycles), (1, 2));
    // The parent is no import anyone wrote: cli -> db and __init__ -> cli.
    assert_eq!(r.counts.edges, 2);
}

#[test]
fn an_import_from_inside_a_package_does_not_run_the_package_again() {
    let dir = tree(&[
        ("app/__init__.py", "from app.api import run\n"),
        ("app/api.py", "import app.db\nfrom .db import f\n"),
        ("app/db.py", "def f(): pass\n"),
    ]);
    assert_eq!(common::scan(dir.path()).counts.cycles, 0);
}

#[test]
fn a_package_that_names_itself_is_found_without_a_pyproject() {
    let package = [("lib/x/tool/__init__.py", ""), ("lib/x/tool/a.py", "import tool.b\n"), ("lib/x/tool/b.py", "")];
    assert_eq!(edges(&package), ["lib/x/tool/a.py -> lib/x/tool/b.py"]);
    // `logging` is the standard library here: no file shows that the package goes by that name.
    let guess = [("lib/x/logging/__init__.py", "X = 1\n"), ("lib/x/logging/a.py", "import logging\n")];
    assert_eq!(resolve(&guess), (vec![], 1, 0));
}

#[test]
fn an_empty_init_above_a_package_does_not_hide_its_imports() {
    let package = [
        ("python/pkg/__init__.py", "V = 1\n"),
        ("python/pkg/a.py", "import pkg.b\nfrom pkg.sub import c\n"),
        ("python/pkg/b.py", "X = 1\n"),
        ("python/pkg/sub/__init__.py", ""),
        ("python/pkg/sub/c.py", "from pkg import b\n"),
    ];
    let mut above = package.to_vec();
    above.push(("python/__init__.py", "# comment\n"));
    assert_eq!(resolve(&package).0.len(), 3);
    assert_eq!(resolve(&above), (resolve(&package).0, 0, 0));
}

#[test]
fn a_subpackage_called_like_an_installed_library_stays_external() {
    let files = [("app/__init__.py", ""), ("app/redis/__init__.py", ""), ("app/redis/a.py", "import redis\n")];
    assert_eq!(resolve(&files), (vec![], 1, 0));
}

#[test]
fn a_wrapper_package_called_like_a_library_keeps_the_library_external() {
    let files = [
        ("app/__init__.py", ""),
        ("app/main.py", "from app.integrations.celery import tasks\n"),
        ("app/integrations/__init__.py", ""),
        ("app/integrations/celery/__init__.py", "from celery.schedules import crontab\n"),
        ("app/integrations/celery/schedules.py", "from celery.schedules import crontab\ndef f(): pass\n"),
        ("app/integrations/celery/tasks.py", "import celery.schedules\nfrom celery import schedules\n"),
    ];
    let (edges, external, _) = resolve(&files);
    assert_eq!(edges, ["app/main.py -> app/integrations/celery/tasks.py"]);
    assert_eq!(external, 4);
}

#[test]
fn a_stub_package_inside_another_is_not_the_standard_library_under_its_names() {
    let files = [
        ("libstubs/__init__.pyi", ""),
        ("libstubs/email/__init__.pyi", "from email.message import Message\n"),
        ("libstubs/email/utils.pyi", "from email.message import Message\n"),
        ("libstubs/email/message.pyi", "class Message: ...\n"),
    ];
    assert_eq!(resolve(&files), (vec![], 2, 0));
}

#[cfg(unix)]
#[test]
fn an_import_leads_through_linked_directories() {
    let dir = tree(&[("core/in-ner/m.py", ""), ("main.py", "import pkg.core.inner.m\n"), ("src/pkg/README", "")]);
    std::os::unix::fs::symlink("../../core", dir.path().join("src/pkg/core")).unwrap();
    std::os::unix::fs::symlink("in-ner", dir.path().join("core/inner")).unwrap();
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    let (graph, counts, _) = build_graph(&tree, &parse_all(&tree), None);
    assert_eq!(graph.paths, ["core/in-ner/m.py", "main.py"]);
    assert_eq!((graph.edges.len(), counts.external), (1, 0));
}

#[test]
fn a_stub_is_a_file_of_the_graph_only_without_its_module() {
    let dir = tree(&[("a.py", "import b, c\n"), ("b.py", ""), ("b.pyi", "import a\n"), ("c.pyi", "")]);
    let r = common::scan(dir.path());
    assert_eq!((r.counts.files, r.counts.edges, r.counts.orphans), (3, 2, 0));
}

#[test]
fn the_packages_around_a_reachable_file_are_reachable() {
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/app/main.py\"]\n"),
        ("app/__init__.py", "X = 1\n"),
        ("app/main.py", "import app.db\n"),
        ("app/db.py", ""),
        ("old/__init__.py", "X = 1\n"),
    ]);
    assert_eq!(report_json(dir.path())["offenders"]["unreachable_files"], serde_json::json!(["old/__init__.py"]));
}

/// The report of a tree whose only entry is `entry`.
fn report_with_entry(entry: &str, files: &[(&str, &str)]) -> serde_json::Value {
    let dir = tree(files);
    std::fs::write(dir.path().join("ascore.toml"), format!("entries = [\"{entry}\"]\n")).unwrap();
    report_json(dir.path())
}

#[test]
fn a_package_called_like_a_library_module_does_not_name_itself() {
    let files = [
        ("lib/logging/__init__.py", "from .handlers import H\n"),
        ("lib/logging/handlers.py", "import logging\nimport logging.handlers\nH = 1\n"),
        ("lib/logging/format.py", "import logging.handlers\n"),
        // Not a standard library name, and the only match is the importing file.
        ("lib/openai/__init__.py", "X = 1\n"),
        ("lib/openai/types.py", "import openai\nfrom openai.types import X\n"),
    ];
    assert_eq!(resolve(&files), (vec!["lib/logging/__init__.py -> lib/logging/handlers.py".to_string()], 5, 0));
}

#[cfg(unix)]
#[test]
fn a_file_linked_into_a_package_lies_inside_it() {
    let dir = tree(&[
        ("core/a.py", "import pkg.core.b\n"),
        ("core/b.py", ""),
        ("src/pkg/__init__.py", "from pkg.core import a\n"),
    ]);
    std::os::unix::fs::symlink("../../core", dir.path().join("src/pkg/core")).unwrap();
    let r = common::scan(dir.path());
    assert_eq!((r.counts.edges, r.counts.cycles), (2, 0));
}

#[cfg(unix)]
#[test]
fn a_source_root_may_be_a_link() {
    let dir = tree(&[("main.py", "import foo.m\n"), ("python/foo/m.py", "")]);
    std::os::unix::fs::symlink("python", dir.path().join("src")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.edges, 1);
}

#[test]
fn stubs_run_no_packages() {
    let dir = tree(&[
        ("a/__init__.pyi", "from b.c import T\n"),
        ("a/d.pyi", ""),
        ("b/__init__.pyi", "from a.d import U\n"),
        ("b/c.pyi", ""),
    ]);
    assert_eq!(common::scan(dir.path()).counts.cycles, 0);
}

#[test]
fn an_import_of_an_unscanned_module_runs_its_packages() {
    let dir = tree(&[("app/__init__.py", "import cli\n"), ("app/x_pb2.py", ""), ("cli.py", "import app.x_pb2\n")]);
    let r = common::scan(dir.path());
    assert_eq!((r.counts.cycles, r.counts.external_imports), (1, 1));
}

#[test]
fn a_module_that_attaches_its_stub_has_the_imports_of_the_stub() {
    let files = [
        ("pkg/__init__.py", "import lazy_loader as lazy\n__getattr__, __dir__, __all__ = lazy.attach_stub(__name__, __file__)\n"),
        ("pkg/__init__.pyi", "from .a import f\n"),
        ("pkg/a.py", "import pkg\n"),
    ];
    assert_eq!(edges(&files), ["pkg/__init__.py -> pkg/a.py", "pkg/a.py -> pkg/__init__.py"]);
    // They are read on first use, so the cycle is not there on load.
    assert_eq!(common::scan(tree(&files).path()).counts.cycles, 0);
}

#[test]
fn a_file_on_a_cycle_of_package_edges_counts_as_connected() {
    let dir = tree(&[
        ("m.py", "import n\n"),
        ("n.py", ""),
        ("x/__init__.py", "import y.sub\n"),
        ("x/sub/__init__.py", ""),
        ("y/__init__.py", "import x.sub\n"),
        ("y/sub/__init__.py", ""),
    ]);
    // Two of four files are in the cycle: 1 - sqrt(2 / 4).
    common::assert_close(common::scan(dir.path()).metrics.acyclicity.score, 0.292893, "acyclicity");
}

#[test]
fn tests_inside_a_package_that_names_itself_use_its_exports() {
    let files = [
        ("lib/tool/__init__.py", ""),
        ("lib/tool/a.py", "from tool.c import g\n"),
        ("lib/tool/c.py", "def f(): pass\ndef g(): pass\n"),
        ("lib/tool/tests/__init__.py", ""),
        ("lib/tool/tests/test_c.py", "from tool.c import f\n"),
    ];
    assert_eq!(report_with_entry("a.py", &files)["counts"]["unused_exports"], 0);
}

#[test]
fn a_package_is_reachable_past_a_directory_without_init_and_at_the_root() {
    let gap = [("app/__init__.py", "X = 1\n"), ("app/cli/main.py", "import app.cli.util\n"), ("app/cli/util.py", "")];
    assert_eq!(report_with_entry("/app/cli/main.py", &gap)["counts"]["unreachable_files"], 0);
    let root = [("__init__.py", "X = 1\n"), ("db.py", ""), ("main.py", "from . import db\n")];
    assert_eq!(report_with_entry("/main.py", &root)["counts"]["unreachable_files"], 0);
}

#[test]
fn an_unresolved_import_runs_packages_of_its_own_project_only() {
    let cycles = |files: &[(&str, &str)]| common::scan(tree(files).path()).counts.cycles;
    let shared = "from email.mime.text import MIMEText\nfrom google.protobuf import message\n";
    // Another project of the repository has packages called like two libraries.
    assert_eq!(
        cycles(&[
            ("services/a/pyproject.toml", ""),
            ("services/a/email/__init__.py", "import shared\n"),
            ("services/a/google/__init__.py", "import shared\n"),
            ("shared.py", shared),
        ]),
        0
    );
    // `ns` has no `__init__.py`; `ns/foo` below it has one.
    assert_eq!(cycles(&[("cli.py", "import ns.foo.compiled\n"), ("src/ns/foo/__init__.py", "import cli\n")]), 1);
    // Python fails on an import above the top package and runs nothing.
    assert_eq!(cycles(&[("app/__init__.py", "import cli\n"), ("cli.py", "from ...app.x import y\n")]), 0);
}

#[test]
fn a_package_does_not_name_itself_with_what_its_module_lacks_or_a_stub_says() {
    let library = [
        ("lib/openai/__init__.py", "from .client import C\n"),
        ("lib/openai/client.py", "import openai\nfrom openai.types import Chat\nC = 1\n"),
        ("lib/openai/types.py", "Other = 1\n"),
    ];
    assert_eq!(resolve(&library), (vec!["lib/openai/__init__.py -> lib/openai/client.py".to_string()], 2, 0));
    let one_stub = [
        ("lib/logging/__init__.py", "from .handlers import H\n"),
        ("lib/logging/fast.pyi", "import logging.handlers\n"),
        ("lib/logging/handlers.py", "import logging\nH = 1\n"),
    ];
    assert_eq!(resolve(&one_stub), (vec!["lib/logging/__init__.py -> lib/logging/handlers.py".to_string()], 2, 0));
}

#[cfg(unix)]
#[test]
fn links_do_not_hide_cycles_packages_or_modules() {
    use std::os::unix::fs::symlink;
    // A link back to the root does not put `cli.py` inside `pkg`.
    let dir = tree(&[("cli.py", "import pkg.db\n"), ("pkg/__init__.py", "import cli\n"), ("pkg/db.py", "")]);
    symlink("..", dir.path().join("pkg/up")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.cycles, 1);
    // The source root is a link and the package in it is another.
    let dir = tree(&[("core/m.py", ""), ("main.py", "import pkg.m\n"), ("python/other.py", "")]);
    symlink("python", dir.path().join("src")).unwrap();
    symlink("../core", dir.path().join("python/pkg")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.edges, 1);
    // The package around a linked file runs before it.
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/core/a.py\"]\n"),
        ("core/a.py", "import pkg.core.b\n"),
        ("core/b.py", ""),
        ("src/pkg/__init__.py", "X = 1\n"),
    ]);
    symlink("../../core", dir.path().join("src/pkg/core")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.unreachable_files, 0);
    // A file linked into a package that names itself finds it by that name.
    let dir = tree(&[("core/a.py", "import pkg.y\n"), ("lib/pkg/__init__.py", ""), ("lib/pkg/y.py", ""), ("lib/pkg/z.py", "import pkg.y\n")]);
    symlink("../../core", dir.path().join("lib/pkg/core")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.edges, 2);
}

#[test]
fn a_stub_may_be_attached_under_try() {
    let files = [
        ("pkg/__init__.py", "try:\n    import lazy_loader\n    x = lazy_loader.attach_stub(__name__, __file__)\nexcept ImportError:\n    pass\n"),
        ("pkg/__init__.pyi", "from .a import f\n"),
        ("pkg/a.py", ""),
    ];
    assert_eq!(edges(&files), ["pkg/__init__.py -> pkg/a.py"]);
}

#[cfg(unix)]
#[test]
fn links_in_test_directories_do_not_change_the_code_under_test() {
    let dir = tree(&[
        ("app/__init__.py", "import cmds.cli\n"),
        ("app/db.py", ""),
        ("app/tests/data.txt", ""),
        ("cmds/cli.py", "import app.db\n"),
    ]);
    std::os::unix::fs::symlink("../../cmds", dir.path().join("app/tests/cmds")).unwrap();
    std::os::unix::fs::symlink("../cmds", dir.path().join("app/test")).unwrap();
    assert_eq!(common::scan(dir.path()).counts.cycles, 1);
}

#[test]
fn a_file_in_another_encoding_keeps_its_imports_and_names() {
    let scan = |source: &[u8]| {
        let dir = tree(&[("ascore.toml", "entries = [\"main.py\"]\n"), ("b.py", ""), ("main.py", "from a import \u{e9}t\u{e9}\n")]);
        std::fs::write(dir.path().join("a.py"), source).unwrap();
        let counts = common::scan(dir.path()).counts;
        (counts.edges, counts.unused_exports)
    };
    assert_eq!(scan(b"#!/usr/bin/python\n# -*- coding: latin-1 -*-\nimport b\ndef \xE9t\xE9(): pass\n"), (2, 0));
    // The last byte of this character is a backslash in ASCII.
    assert_eq!(scan(b"# coding: cp932\nX = \"\"\"\x95\x5C\"\"\"\nimport b\n"), (2, 0));
    assert_eq!(scan(b"# caf\xE9\nimport b\ndef \xE9t\xE9(): pass\n"), (2, 0));
}

#[test]
fn deeply_nested_expressions_do_not_stop_the_scan() {
    let parentheses = format!("x = {}1{}\n", "(".repeat(50_000), ")".repeat(50_000));
    let sum = format!("x = {}1\n", "1+".repeat(200_000));
    // One file and several files are read on different threads.
    for files in [&[("a.py", &*parentheses)][..], &[("a.py", &*parentheses), ("b.py", &*sum)]] {
        let dir = tree(files);
        let out = common::run(&[dir.path().to_str().unwrap()]);
        assert_eq!(common::code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    }
}
