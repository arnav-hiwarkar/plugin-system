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
