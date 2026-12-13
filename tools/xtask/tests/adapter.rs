use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new(test: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .canonicalize()
            .unwrap()
            .join(format!("adapter-{test}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, source: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }

    fn run(&self, dirs: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&self.0)
            .arg("adapter-lines")
            .args(dirs)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn counts_non_test_rust_across_overlapping_source_roots() {
    let fixture = Fixture::new("count");
    fixture.write(
        "src/lib.rs",
        r###"
// comment
/* outer
    /* nested comment */
*/ const READY: bool = true;
const RAW: &str = r##"first line
    } // raw content
    #[cfg(test)] mod fake {
"##;
#[allow(dead_code)]
#[cfg( /* split */ test, )]
#[allow(unused)]
pub(crate) mod tests {
    const RAW: &[u8] = br#"} }
    "#;
    const CHARS: [char; 3] = ['}', '\'', '\u{7B}'];
    const QUOTED: &[u8] = b"\" } } // /*";
    #[cfg(test)] mod nested { fn nested() {} }
    /* } */ fn case() {}
} fn after<'a>(x: &'a str) -> &'a str { x }

fn before() {} #[cfg(test)] mod other;
#[cfg(unix)]
mod ordinary {}
"###,
    );
    fixture.write("src/tests.rs", "fn ignore() {}\n");
    fixture.write("src/nested/tests/fixture.rs", "fn ignore() {}\n");
    fixture.write("src/examples/fixture.rs", "fn ignore() {}\n");
    fixture.write("src/generated.rs", "// @generated\nfn ignore() {}\n");
    fixture.write("src/nested/live.rs", "/* comment */\n\nfn live() {}\n");
    fixture.write("src/data.tsv", "ignore\n");
    fixture.write("engine/docs.rs", "fn project() {}\nfn edit() {}\n");

    let out = fixture.run(&["src/nested", "engine", "src", "src/examples"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let docs = fixture.0.join("engine").join("docs.rs");
    let lib = fixture.0.join("src").join("lib.rs");
    let live = fixture.0.join("src").join("nested").join("live.rs");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "path\tlines\n{}\t2\n{}\t9\n{}\t1\ntotal\t12\n",
            docs.display(),
            lib.display(),
            live.display(),
        )
    );
}

#[test]
fn rejects_a_missing_source_root_without_printing_a_partial_total() {
    let fixture = Fixture::new("missing");
    fixture.write("src/lib.rs", "fn live() {}\n");
    let out = fixture.run(&["src", "missing"]);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8(out.stderr).unwrap().contains("missing"));
}

const MANIFEST: &str = "[package]\nname = \"plugin-adapter\"\n";
const HOOKS: &str = "crates/plugin-adapter/hooks.tsv";
const ADAPTER_LIB: &str = "crates/plugin-adapter/src/lib.rs";

fn functions(prefix: &str, count: usize) -> String {
    (0..count)
        .map(|i| format!("pub fn {prefix}{i}() {{}}\n"))
        .collect()
}

fn hooks(rows: &[&str]) -> String {
    std::iter::once("path\tstart\tend")
        .chain(rows.iter().copied())
        .map(|row| format!("{row}\n"))
        .collect()
}

impl Fixture {
    fn app(test: &str, adapter_lines: usize) -> Self {
        let fixture = Self::new(test);
        fixture.write("crates/plugin-adapter/Cargo.toml", MANIFEST);
        fixture.write(ADAPTER_LIB, &functions("adapter", adapter_lines));
        fixture
    }

    fn budget(&self, app: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("adapter-budget")
            .arg(self.0.join(app))
            .args(args)
            .output()
            .unwrap()
    }

    fn passes(&self, args: &[&str]) -> String {
        let out = self.budget(".", args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let out = self.budget(".", args);
        assert!(
            !out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(out.stdout.is_empty());
        String::from_utf8(out.stderr).unwrap()
    }
}

#[test]
fn adapter_budget_rejects_hidden_wiring_one_line_over_in_a_nested_submodule() {
    let fixture = Fixture::app("limit", 0);
    fixture.write(
        ADAPTER_LIB,
        &format!("mod projection;\n{}", functions("f", 2_497)),
    );
    fixture.write(
        "crates/plugin-adapter/src/projection/mod.rs",
        "mod frame;\n",
    );
    fixture.write(
        "crates/plugin-adapter/src/projection/frame.rs",
        &functions("g", 1),
    );
    fixture.write(
        "crates/plugin-adapter/src/projection/tests.rs",
        &functions("t", 5),
    );
    assert_eq!(
        fixture.passes(&[]),
        "formal\t2500\nhooks\t0\nconservative\t2500\nlimit\t2500\n"
    );

    fixture.write(
        "crates/plugin-adapter/src/projection/frame.rs",
        &functions("g", 2),
    );
    let error = fixture.fails(&[]);
    assert!(error.contains("formal\t2501\n"), "{error}");
    assert!(
        error.contains("over budget: formal 2501 and conservative 2501 must both fit in 2500"),
        "{error}"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_an_unclassified_hook_outside_every_range() {
    let fixture = Fixture::app("unclassified", 1);
    fixture.write(
        "crates/engine/src/lib.rs",
        "use plugin_adapter::Host;\npub fn wire(host: &Host) {\n    // note\n\n    host.run();\n}\npub fn later() { plugin_adapter::refresh(); }\n#[cfg(test)]\nmod tests { fn t() { plugin_adapter::refresh(); } }\n",
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/lib.rs\t1\t6"]));
    let error = fixture.fails(&[]);
    assert_eq!(error, "unclassified hook crates/engine/src/lib.rs:7\n");

    fixture.write(
        HOOKS,
        &hooks(&[
            "crates/engine/src/lib.rs\t7\t7",
            "crates/engine/src/lib.rs\t1\t6",
        ]),
    );
    assert_eq!(
        fixture.passes(&[]),
        "formal\t1\nhooks\t5\nhook\tcrates/engine/src/lib.rs:1-6\t4\nhook\tcrates/engine/src/lib.rs:7-7\t1\nconservative\t6\nlimit\t2500\n"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_code_moved_to_a_sibling_crate() {
    let fixture = Fixture::app("moved", 10);
    fixture.write(
        "crates/projection/src/lib.rs",
        &format!(
            "{}pub fn project() {{\n    plugin_adapter::emit();\n}}\n",
            functions("p", 40)
        ),
    );
    assert_eq!(
        fixture.fails(&[]),
        "unclassified hook crates/projection/src/lib.rs:42\n"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_an_alias() {
    let fixture = Fixture::app("alias", 2_400);
    let moved: String = (0..300)
        .map(|i| format!("pub fn project{i}() {{ pa::emit({i}); }}\n"))
        .collect();
    fixture.write(
        "crates/engine/src/projection.rs",
        &format!("use plugin_adapter as pa;\n{moved}"),
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/projection.rs\t1\t1"]));
    let error = fixture.fails(&[]);
    assert_eq!(error.lines().count(), 300, "{error}");
    assert!(error.contains("unclassified hook crates/engine/src/projection.rs:2\n"));
    assert!(error.contains("unclassified hook crates/engine/src/projection.rs:301\n"));

    fixture.write(HOOKS, &hooks(&["crates/engine/src/projection.rs\t1\t301"]));
    let error = fixture.fails(&[]);
    assert!(
        error.contains("over budget: formal 2400 and conservative 2701 must both fit in 2500"),
        "{error}"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_a_reexport() {
    let fixture = Fixture::app("reexport", 1);
    fixture.write(
        "crates/engine/src/lib.rs",
        "pub use plugin_adapter as pa;\nmod other;\n",
    );
    fixture.write(
        "crates/engine/src/other.rs",
        "pub fn a() {}\npub fn b() { crate::pa::emit(); }\n",
    );
    fixture.write(
        "crates/app/src/main.rs",
        "use engine::pa::{emit as fire, Model};\nfn main() {\n    fire();\n    let _ = Model::default();\n    std::io::stdout();\n}\n",
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/lib.rs\t1\t1"]));
    assert_eq!(
        fixture.fails(&[]),
        "unclassified hook crates/app/src/main.rs:1\nunclassified hook crates/app/src/main.rs:3\nunclassified hook crates/app/src/main.rs:4\nunclassified hook crates/engine/src/other.rs:2\n"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_crate_names_set_in_cargo() {
    let fixture = Fixture::app("names", 1);
    fixture.write(
        "crates/plugin-adapter/Cargo.toml",
        "[package]\nname = \"film-adapter\" # renamed\n",
    );
    fixture.write(
        "crates/direct/src/lib.rs",
        "pub fn a() { film_adapter::emit(); }\n",
    );
    fixture.write(
        "crates/inline/Cargo.toml",
        "[dependencies]\npa = { package = \"film-adapter\", path = \"../plugin-adapter\" }\n",
    );
    fixture.write("crates/inline/src/lib.rs", "pub fn a() { pa::emit(); }\n");
    fixture.write(
        "crates/table/Cargo.toml",
        "[dependencies.fa]\npackage = \"film-adapter\"\npath = \"../plugin-adapter\"\n",
    );
    fixture.write("crates/table/src/lib.rs", "pub fn a() { fa::emit(); }\n");
    assert_eq!(
        fixture.fails(&[]),
        "unclassified hook crates/direct/src/lib.rs:1\nunclassified hook crates/inline/src/lib.rs:1\nunclassified hook crates/table/src/lib.rs:1\n"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_paths_and_includes() {
    let fixture = Fixture::app("paths", 0);
    fixture.write(
        "crates/plugin-adapter/Cargo.toml",
        &format!("{MANIFEST}\n[lib]\npath = \"../engine/adapter.rs\"\n"),
    );
    fixture.write("crates/elsewhere.rs", &functions("e", 300));
    fixture.write("crates/plugin-adapter/src/inside.rs", &functions("i", 1));
    fixture.write("crates/plugin-adapter/src/notes.txt", &functions("n", 1));
    fixture.write("crates/plugin-adapter/src/tests.rs", &functions("t", 1));
    fixture.write(
        ADAPTER_LIB,
        r#"#[path = "../../elsewhere.rs"]
mod elsewhere;
#[cfg_attr(unix, path = "../../elsewhere.rs")]
mod twice;
include!("../../elsewhere.rs");
include!(concat!(env!("OUT_DIR"), "/generated.rs"));
mod tests;
#[path = "inside.rs"] mod inside;
#[path = "notes.txt"] mod notes;
#[cfg(test)] #[path = "../../elsewhere.rs"] mod fixture;
const SOURCE: &str = include_str!("inside.rs");
"#,
    );
    let error = fixture.fails(&[]);
    for line in [1, 3, 5, 6, 7, 9] {
        assert!(
            error.contains(&format!("hidden wiring {ADAPTER_LIB}:{line}: ")),
            "{line}: {error}"
        );
    }
    for line in [8, 10, 11] {
        assert!(
            !error.contains(&format!("{ADAPTER_LIB}:{line}:")),
            "{line}: {error}"
        );
    }
    assert!(
        error.contains("hidden wiring crates/plugin-adapter/Cargo.toml:5: path moves"),
        "{error}"
    );
    assert_eq!(error.lines().count(), 7, "{error}");
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_a_stale_range() {
    let fixture = Fixture::app("stale", 1);
    fixture.write(
        "crates/engine/src/lib.rs",
        "use plugin_adapter::emit;\npub fn a() {}\npub fn b() {}\n",
    );
    fixture.write(
        HOOKS,
        &hooks(&[
            "crates/engine/src/lib.rs\t1\t1",
            "crates/engine/src/lib.rs\t2\t3",
            "crates/plugin-adapter/src/lib.rs\t1\t1",
        ]),
    );
    assert_eq!(
        fixture.fails(&[]),
        "stale hook range crates/engine/src/lib.rs:2-3 contains no adapter reference\nstale hook range crates/plugin-adapter/src/lib.rs:1-1 contains no adapter reference\n"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_overlapping_ranges() {
    let fixture = Fixture::app("overlap", 1);
    fixture.write(
        "crates/engine/src/lib.rs",
        "use plugin_adapter::emit;\npub fn a() { emit(); }\npub fn b() { emit(); }\n",
    );
    fixture.write(
        HOOKS,
        &hooks(&[
            "crates/engine/src/lib.rs\t1\t2",
            "crates/engine/src/lib.rs\t2\t3",
        ]),
    );
    let error = fixture.fails(&[]);
    assert!(
        error.contains(
            "hook ranges crates/engine/src/lib.rs:1-2 and crates/engine/src/lib.rs:2-3 overlap"
        ),
        "{error}"
    );

    fixture.write(
        HOOKS,
        &hooks(&[
            "crates/engine/src/lib.rs\t1\t1",
            "crates/engine/src/lib.rs\t2\t3",
        ]),
    );
    assert!(fixture.passes(&[]).contains("conservative\t4\n"));
}

#[test]
fn adapter_budget_rejects_hidden_wiring_when_only_the_conservative_count_is_over() {
    let fixture = Fixture::app("conservative", 90);
    fixture.write(
        "crates/engine/src/lib.rs",
        &format!("use plugin_adapter::emit;\n{}", functions("h", 9)),
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/lib.rs\t1\t10"]));
    assert!(
        fixture
            .passes(&["--limit", "100"])
            .contains("conservative\t100\n")
    );

    fixture.write(
        "crates/engine/src/lib.rs",
        &format!("use plugin_adapter::emit;\n{}", functions("h", 10)),
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/lib.rs\t1\t11"]));
    let error = fixture.fails(&["--limit", "100"]);
    assert!(
        error.contains("over budget: formal 90 and conservative 101 must both fit in 100"),
        "{error}"
    );
}

#[test]
fn adapter_budget_rejects_hidden_wiring_through_a_glob_import() {
    let fixture = Fixture::app("glob", 1);
    fixture.write(
        "crates/engine/src/lib.rs",
        "use plugin_adapter as pa;\nuse pa::*;\nuse std::collections::*;\n",
    );
    fixture.write(HOOKS, &hooks(&["crates/engine/src/lib.rs\t1\t2"]));
    assert_eq!(
        fixture.fails(&[]),
        "glob import crates/engine/src/lib.rs:2 hides adapter references; import names\n"
    );
}

#[test]
fn adapter_budget_counts_an_app_whose_root_lies_under_a_tests_directory() {
    let fixture = Fixture::new("under-tests");
    fixture.write("tests/app/crates/plugin-adapter/Cargo.toml", MANIFEST);
    fixture.write(
        "tests/app/crates/plugin-adapter/src/lib.rs",
        &functions("f", 3),
    );
    let out = fixture.budget("tests/app", &["--limit", "2"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("over budget: formal 3")
    );
}

#[cfg(unix)]
#[test]
fn adapter_budget_rejects_hidden_wiring_through_a_symlinked_source() {
    let fixture = Fixture::app("symlink", 1);
    fixture.write("crates/elsewhere.rs", &functions("e", 300));
    std::os::unix::fs::symlink(
        "../../elsewhere.rs",
        fixture.0.join("crates/plugin-adapter/src/linked.rs"),
    )
    .unwrap();
    assert!(
        fixture
            .fails(&[])
            .contains("linked.rs: a symlinked source is not counted")
    );
}

#[test]
fn adapter_budget_rejects_a_malformed_limit() {
    let fixture = Fixture::app("usage", 1);
    assert!(
        fixture
            .fails(&["--limit", "many"])
            .contains("--limit takes a whole number")
    );
    assert!(fixture.fails(&["--limit"]).contains("usage:"));
}
