use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use xtask::STUDIES;

const HEADER: &str = "id\tname\tkind\tfamily\tworkflow\tneeds\taccess\tsource";

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for &(slug, prefix) in STUDIES {
            fs::write(dir.join(format!("{slug}.md")), format!("# {slug}")).unwrap();
            let mut text = format!("{HEADER}\n");
            for i in 1..=100 {
                let fields = if i == 1 {
                    "suite\tgraph"
                } else {
                    "plugin\tpanel"
                };
                text.push_str(&format!("{prefix}{i:03}\tItem {i}\t{fields}\tEdit\tNodes\tRead\thttps://example.org/{i}\n"));
            }
            fs::write(dir.join(format!("{slug}.tsv")), text).unwrap();
        }
        Self(dir)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("inventory")
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn success(&self, args: &[&str]) -> String {
        let result = self.run(args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    }

    fn fails(&self, expected: &str) {
        let result = self.run(&["unmatched"]);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let error = String::from_utf8(result.stderr).unwrap();
        assert!(
            error.contains(expected),
            "{error} should contain {expected}"
        );
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn summary_deduplicates_shared_sources_and_search_includes_the_full_row() {
    let fixture = Fixture::new("summary");
    let mut expected = String::from("study\trows\tunique_sources\n");
    for &(slug, _) in STUDIES {
        expected.push_str(&format!("{slug}\t100\t100\n"));
    }
    let studies = STUDIES.len();
    let ordinary = studies * 99;
    expected.push_str(&format!("total\t{}\t100\nkind\tplugin\t{ordinary}\nkind\tsuite\t{studies}\nfamily\tgraph\t{studies}\nfamily\tpanel\t{ordinary}\n", ordinary + studies));
    assert_eq!(fixture.success(&[]), expected);
    assert_eq!(
        fixture.success(&["eC001"]),
        format!(
            "study\t{HEADER}\neffectcraft\tEC001\tItem 1\tsuite\tgraph\tEdit\tNodes\tRead\thttps://example.org/1\n"
        )
    );
    assert_eq!(fixture.success(&["AniCRAFT"]).lines().count(), 101);
    assert_eq!(
        fixture.success(&["nothing here"]),
        format!("study\t{HEADER}\n")
    );
    assert!(!fixture.run(&["one", "two"]).status.success());
}

#[test]
fn malformed_rows_fail_even_when_filtered_out() {
    let fixture = Fixture::new("invalid");
    let path = fixture.0.join("anicraft.tsv");
    let original = fs::read_to_string(&path).unwrap();
    for (from, to, message) in [
        ("id\tname", "name\tid", "1: expected header"),
        ("Item 1", "Item\t1", "2: expected 8 columns"),
        ("AC001", "EC001", "2: expected id AC001"),
        ("AC002", "AC001", "3: expected id AC002"),
        ("Item 2", " item 1 ", "3: duplicate name"),
        ("suite", "unknown", "2: invalid kind"),
        ("graph", "unknown", "2: invalid family"),
        ("Edit", "  ", "2: workflow is empty"),
        ("Nodes", " =SUM(1)", "2: needs starts"),
        ("Read", "+2", "2: access starts"),
        ("Item 1", "@cmd", "2: name starts"),
        ("Edit", "-1", "2: workflow starts"),
        (
            "https://example.org",
            "http://example.org",
            "2: expected a single HTTPS",
        ),
        ("example.org", "", "2: expected a single HTTPS"),
        ("example.org", "bad..org", "2: expected a single HTTPS"),
        ("example.org", "bad.org:99999", "2: expected a single HTTPS"),
        ("example.org", "bad.org/%zz", "2: expected a single HTTPS"),
        ("example.org", "bad.org/ x", "2: expected a single HTTPS"),
    ] {
        fs::write(&path, original.replacen(from, to, 1)).unwrap();
        fixture.fails(&format!("anicraft.tsv:{message}"));
    }
    fs::write(
        &path,
        original.lines().take(100).collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    fixture.fails("expected 100 rows, got 99");
    fs::write(
        &path,
        format!("{original}AC101\tExtra\tplugin\ttool\tEdit\tNodes\tRead\thttps://example.org\n"),
    )
    .unwrap();
    fixture.fails("expected 100 rows, got 101");
}

#[test]
fn reports_and_tables_must_be_present() {
    let fixture = Fixture::new("files");
    let report = fixture.0.join("wordcraft.md");
    fs::write(&report, " \n").unwrap();
    fixture.fails("wordcraft.md: empty report");
    fs::remove_file(report).unwrap();
    fs::remove_file(fixture.0.join("filmcraft.tsv")).unwrap();
    fs::write(fixture.0.join("unknown.tsv"), "").unwrap();
    fixture.fails("wordcraft.md:");
    fixture.fails("filmcraft.tsv:");
    fixture.fails("unknown.tsv: unknown app");
}

#[test]
fn published_inventory_has_unique_ids_across_studies() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("inventory")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/redesign/apps"
        ))
        .arg("https://")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows = String::from_utf8(output.stdout).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for row in rows.lines().skip(1) {
        let id = row.split('\t').nth(1).unwrap();
        assert!(ids.insert(id), "duplicate workflow ID {id}");
    }
    assert_eq!(ids.len(), STUDIES.len() * 100);
}

fn plan(root: &std::path::Path, query: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("plan")
        .arg(root)
        .arg(query)
        .output()
        .unwrap()
}

#[test]
fn all_workflows_join_once_and_id_search_ignores_other_group_members() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/redesign"));
    let output = plan(root, "");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = String::from_utf8(output.stdout).unwrap();
    assert_eq!(data.lines().count(), STUDIES.len() * 100 + 1);
    assert!(data.lines().all(|line| line.split('\t').count() == 14));
    for id in ["WC001", "EC006", "FC064", "PT001"] {
        let output = plan(root, &id.to_lowercase());
        assert!(output.status.success());
        let data = String::from_utf8(output.stdout).unwrap();
        assert_eq!(data.lines().count(), 2);
        assert_eq!(data.lines().nth(1).unwrap().split('\t').nth(1), Some(id));
    }
}

#[test]
fn filtered_plans_still_reject_bad_coverage() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/redesign"));
    let fixture = Fixture::new("plans");
    let pair = fixture.0.join("pair");
    fs::create_dir(&pair).unwrap();
    fs::create_dir(fixture.0.join("apps")).unwrap();
    for (slug, _) in STUDIES {
        for ext in ["md", "tsv"] {
            let file = format!("{slug}.{ext}");
            fs::rename(fixture.0.join(&file), fixture.0.join("apps").join(&file)).unwrap();
        }
    }
    for file in ["ec.tsv", "fc.tsv", "studio.md", "documents.md"] {
        fs::copy(root.join("pair").join(file), pair.join(file)).unwrap();
    }
    assert!(plan(&fixture.0, "FC001").status.success());
    for (file, from, to, reason) in [
        (
            "ec.tsv",
            "pixels,transition",
            "pixels,pixels",
            "repeated group",
        ),
        (
            "studio.md",
            "Live stack | Pair",
            "Live stack | P3",
            "circular dependencies",
        ),
        (
            "studio.md",
            "Live stack | Pair",
            "Live stack | P404",
            "unknown or circular",
        ),
        (
            "studio.md",
            "P1 · Live stack",
            "P2 · Live stack",
            "duplicate package",
        ),
        ("ec.tsv", "pixels,transition", "live", "cannot be local"),
        ("ec.tsv", "pixels,transition", "foo", "invalid or repeated"),
        (
            "documents.md",
            "WC001–WC015",
            "WC002–WC015",
            "missing plan for WC001",
        ),
        (
            "documents.md",
            "WC001–WC015",
            "WC001–WC016",
            "duplicate plan",
        ),
        (
            "documents.md",
            "WC001–WC015",
            "WC001–PC015",
            "invalid group",
        ),
        (
            "documents.md",
            "WC001–WC015",
            "WC015–WC001",
            "invalid group",
        ),
    ] {
        let path = pair.join(file);
        let original = fs::read_to_string(&path).unwrap();
        fs::write(&path, original.replacen(from, to, 1)).unwrap();
        let output = plan(&fixture.0, "FC001");
        assert!(!output.status.success(), "{from} -> {to}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(reason),
            "{reason}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::write(&path, original).unwrap();
    }
}
