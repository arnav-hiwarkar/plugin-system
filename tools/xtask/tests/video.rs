use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn video(dir: &Path, query: Option<&str>) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("video")
        .arg(dir)
        .args(query)
        .output()
        .unwrap()
}

fn success(dir: &Path, query: Option<&str>) -> String {
    let output = video(dir, query);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn published_video_tables_validate_together() {
    let dir = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/system/video"
    ));
    let rows = success(dir, Some("https://"));
    assert_eq!(rows.lines().filter(|r| !r.starts_with("id\t")).count(), 498);
}

struct Fixture(PathBuf);

impl Fixture {
    fn new(test: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("video-{test}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for prefix in ["AE", "PR"] {
            let mut products = String::from(
                "id\tname\ttype\tworkflow\tverdict\troute\tchange\taccess\tproof\tsource\tevidence\n",
            );
            for i in 1..=100 {
                let name = if i == 1 {
                    "Boris FX Sapphire".into()
                } else {
                    format!("Item {i}")
                };
                products.push_str(&format!("{prefix}{i:03}\t{name}\tsuite\tCompare SP298\tpartial\tEdit\tMissing\tRead\tCheck {i}\thttps://example.org/\tlead\n"));
            }
            fs::write(dir.join(format!("{}.tsv", prefix.to_lowercase())), products).unwrap();
        }
        let mut effects = String::from(
            "id\tname\tgroup\tinputs\tmocha\troute\teffectcraft\tfilmcraft\tmethod\tproof\tsource\n",
        );
        for i in 1..=298 {
            let hosts = if i == 1 { "gap\tbinding" } else { "core\tcore" };
            effects.push_str(&format!("SP{i:03}\tGlow:{i}\tLight\tSource\tlisted\tgraph\t{hosts}\tBlur\tTest {i}\thttps://borisfx.com/documentation/sapphire/ae/glow{i}/\n"));
        }
        fs::write(dir.join("sapphire.tsv"), effects).unwrap();
        Self(dir)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn counts_follow_rows_and_exact_ids_ignore_references() {
    let fixture = Fixture::new("search");
    let summary = success(&fixture.0, None);
    for line in [
        "AE\tverdict\tpartial\t100",
        "PR\tevidence\tlead\t100",
        "SP\teffectcraft\tcore\t297",
        "SP\tfilmcraft\tbinding\t1",
        "SP\tjoint\tgap/binding\t1",
        "SP\tjoint\tcore/core\t297",
    ] {
        assert!(summary.lines().any(|row| row == line), "{summary}");
    }
    let exact = success(&fixture.0, Some("sP298"));
    assert_eq!(exact.lines().count(), 2);
    assert_eq!(
        exact.lines().nth(1),
        fs::read_to_string(fixture.0.join("sapphire.tsv"))
            .unwrap()
            .lines()
            .last()
    );
    assert_eq!(success(&fixture.0, Some("gLOW:298")), exact);
    assert_eq!(success(&fixture.0, Some("TEST 298")), exact);
    let both = success(&fixture.0, Some("Boris FX"));
    assert_eq!(both.lines().count(), 3);
    assert!(both.contains("AE001\tBoris FX") && both.contains("PR001\tBoris FX"));
}

#[test]
fn invalid_unmatched_rows_prevent_partial_output() {
    let fixture = Fixture::new("fail");
    for (file, old, new, reason) in [
        ("ae", "id\tname", "name\tid", "expected header"),
        ("ae", "AE001", "PR001", "expected id AE001"),
        ("pr", "PR002", "PR001", "expected id PR002"),
        ("pr", "Item 3", " item 2 ", "duplicate name"),
        ("ae", "suite", "app", "invalid type"),
        ("ae", "partial", "maybe", "invalid verdict"),
        ("pr", "lead", "claimed", "invalid evidence"),
        ("pr", "https:", "http:", "invalid source"),
        ("pr", "Check 2", " check 1 ", "duplicate proof"),
        ("ae", "Read", " =SUM(1)", "access starts"),
        ("ae", "Sapphire", "Other", "exactly one Sapphire"),
        ("pr", "Item 2", "Sapphire", "exactly one Sapphire"),
        ("sapphire", "Glow:1", "Glow\t1", "expected 11 columns"),
        ("sapphire", "Blur", " ", "method is empty"),
        ("sapphire", "listed", "unknown", "invalid mocha"),
        ("sapphire", "graph", "other", "invalid route"),
        ("sapphire", "gap", "binding", "invalid effectcraft"),
        ("sapphire", "binding", "none", "invalid filmcraft"),
        ("sapphire", "/ae/", "/pr/", "invalid source"),
        ("sapphire", "/glow1/", "/glow2/", "invalid source"),
        ("sapphire", "Test 2", "Test 1", "duplicate proof"),
    ] {
        let path = fixture.0.join(format!("{file}.tsv"));
        let original = fs::read_to_string(&path).unwrap();
        fs::write(&path, original.replacen(old, new, 1)).unwrap();
        let result = video(&fixture.0, Some("AE099"));
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{old}"
        );
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains(reason), "{reason}: {error}");
        fs::write(&path, original).unwrap();
    }
    let path = fixture.0.join("sapphire.tsv");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, text.lines().take(298).collect::<Vec<_>>().join("\n")).unwrap();
    let error = video(&fixture.0, None);
    assert!(String::from_utf8_lossy(&error.stderr).contains("expected 298 rows, got 297"));
}

fn needs(dir: &Path, query: Option<&str>) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("needs")
        .arg(dir)
        .args(query)
        .output()
        .unwrap()
}

#[test]
fn every_workflow_joins_and_reverse_search_keeps_host_boundaries() {
    let dir = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/system/video"
    ));
    let summary = needs(dir, None);
    assert!(
        summary.status.success(),
        "{}",
        String::from_utf8_lossy(&summary.stderr)
    );
    let result = needs(dir, Some("sp022"));
    let row = String::from_utf8(result.stdout).unwrap();
    assert!(result.status.success() && row.contains("SP022\tDropShadow\t"));
    assert!(row.contains("| `peer` |") && row.contains("| `image` |"));
    let reverse = needs(dir, Some("PEER"));
    let related = String::from_utf8(reverse.stdout).unwrap();
    assert!(reverse.status.success() && related.contains("SP022\tDropShadow\t"));
    assert!(related.contains("AE006\t") && related.contains("PR063\t"));
    assert!(related.contains("| `peer` |") && !related.contains("| `image` |"));
    let absent = needs(dir, Some("pee"));
    assert!(!absent.status.success() && absent.stdout.is_empty());
}

#[test]
fn incomplete_capability_maps_fail_before_any_result() {
    let fixture = Fixture::new("needs");
    let definitions = "| `peer` | Bound source | Layer | Clip | Revoke |\n| `image` | Image | Layer | Clip | Missing |\n";
    let mut rows = String::from("id\tneeds\n");
    for (prefix, size) in [("AE", 100), ("PR", 100), ("SP", 298)] {
        for i in 1..=size {
            rows.push_str(&format!("{prefix}{i:03}\timage peer\n"));
        }
    }
    let checks = fixture.0.join("capabilities.md");
    let index = fixture.0.join("requirements.tsv");
    fs::write(&checks, definitions).unwrap();
    fs::write(&index, &rows).unwrap();
    assert!(needs(&fixture.0, Some("AE001")).status.success());
    for (from, to) in [
        ("PR099\timage peer\n", ""),
        ("PR098", "PR099"),
        ("SP001\timage peer", "SP001\timage"),
        ("SP298\timage peer", "SP298\timage image"),
        ("SP298\timage peer", "SP298\tunknown"),
        ("SP298\timage peer", "SP298\t"),
        ("SP298\timage peer", "SP298\timage peer\nSP299\tpeer"),
    ] {
        fs::write(&index, rows.replace(from, to)).unwrap();
        let failed = needs(&fixture.0, Some("AE001"));
        assert!(!failed.status.success() && failed.stdout.is_empty(), "{to}");
    }
    fs::write(&index, &rows).unwrap();
    for invalid in [
        definitions.repeat(2),
        definitions.replace("peer`", "peer"),
        definitions.replace("| Clip |", "| |"),
        definitions.replace("| Clip |", "|"),
    ] {
        fs::write(&checks, invalid).unwrap();
        let failed = needs(&fixture.0, Some("peer"));
        assert!(!failed.status.success() && failed.stdout.is_empty());
    }
    fs::write(&checks, definitions).unwrap();
    let sapphire = fixture.0.join("sapphire.tsv");
    let effects = fs::read_to_string(&sapphire).unwrap();
    for route in [
        "wipe", "cuttime", "history", "plane", "track", "designer", "builder",
    ] {
        fs::write(&sapphire, effects.replacen("graph", route, 1)).unwrap();
        let failed = needs(&fixture.0, Some("AE001"));
        assert!(!failed.status.success() && failed.stdout.is_empty());
        assert!(String::from_utf8_lossy(&failed.stderr).contains(&format!("for {route}")));
    }
}
