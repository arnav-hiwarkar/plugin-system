use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");

fn products(dir: &Path, query: Option<&str>) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("products")
        .arg(dir)
        .args(query)
        .output()
        .unwrap()
}

fn published(query: Option<&str>) -> String {
    let out = products(Path::new(DOCS), query);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn studies_keep_their_own_sources_and_evidence() {
    let totals = published(None);
    assert_eq!(totals.lines().count(), xtask::STUDIES.len() + 2);
    for row in totals.lines().skip(1) {
        let mut values = row.split('\t').skip(1).map(|v| v.parse::<usize>().unwrap());
        let total = values.next().unwrap();
        assert_eq!(total, 100, "{row}");
        assert_eq!(values.next().unwrap() + values.next().unwrap(), total);
        let _reserves = values.next().unwrap();
        assert_eq!(values.next().unwrap(), 100usize.saturating_sub(total));
        assert!(values.next().unwrap() <= total);
        assert_eq!(values.sum::<usize>(), total);
    }
    let reference = published(Some("craft-anything"));
    assert_eq!(reference.lines().count(), 112);
    let selected = |selection: &str| {
        reference
            .lines()
            .filter(|row| row.contains(&format!("\t{selection}\t")))
            .count()
    };
    assert_eq!((selected("sample"), selected("reserve")), (100, 11));
    assert!(
        reference
            .lines()
            .skip(1)
            .all(|row| row.contains("\treference\t"))
    );
    assert!(!reference.contains("\tCA033\t"));
    let audio = published(Some("soundcraft"));
    assert!(!audio.contains("soundcraft-protools\t"));
    let premiere = published(Some("FilmCraft"));
    assert!(premiere.contains("\tPR101\tRE:Vision DEFlicker\t"));
    assert!(!premiere.contains("\tPR053\t") && !premiere.contains("\tFC001\t"));
    assert_eq!(
        premiere
            .lines()
            .filter(|s| s.contains("\treserve\t"))
            .count(),
        1
    );
    assert!(published(Some("pr104")).contains("\treserve\t"));
    assert!(!published(Some("solidcraft")).contains("\tSO001\t"));
    assert!(published(Some("solidcraft-fusion")).contains("\tSO001\t"));
    assert!(published(Some("gc085")).contains("\treserve\ttrue"));
    assert!(published(Some("gc134")).contains("\tsample\tfalse"));
    let exact = published(Some("pr103"));
    assert_eq!(exact.lines().count(), 2);
    assert!(exact.contains("SubMachine"));
    let absent = products(Path::new(DOCS), Some("SP001"));
    assert!(!absent.status.success() && absent.stdout.is_empty());
}

fn copy_docs(name: &str) -> std::path::PathBuf {
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    for folder in ["redesign/apps", "system/video", "system/products"] {
        let dst = root.join(folder);
        fs::create_dir_all(&dst).unwrap();
        for entry in fs::read_dir(Path::new(DOCS).join(folder)).unwrap() {
            let file = entry.unwrap();
            if file.path().is_file() {
                fs::copy(file.path(), dst.join(file.file_name())).unwrap();
            }
        }
    }
    root
}

#[test]
fn a_correction_applies_only_when_its_current_value_still_matches() {
    let root = copy_docs("corrections");
    let file = root.join("system/products/corrections.tsv");
    let original = fs::read_to_string(&file).unwrap();
    let with = |row: &str| {
        fs::write(&file, format!("{original}{row}\n")).unwrap();
        products(&root, Some("pr103"))
    };
    let renamed = with("PR103\tname\tSubMachine\tSubMachine Pro\thttps://submachine.gitbook.io/");
    assert!(
        renamed.status.success(),
        "{}",
        String::from_utf8_lossy(&renamed.stderr)
    );
    assert!(
        String::from_utf8(renamed.stdout)
            .unwrap()
            .contains("\tSubMachine Pro\t")
    );
    for (row, reason) in [
        (
            "PR103\tname\tSubmachine\tSubMachine Pro\thttps://submachine.gitbook.io/",
            "stale correction",
        ),
        (
            "PR103\tname\tSubMachine\tSubMachine\thttps://submachine.gitbook.io/",
            "invalid or unchanged",
        ),
        (
            "PR103\tkind\tplugin\tbuiltin\thttps://submachine.gitbook.io/",
            "invalid or unchanged",
        ),
        (
            "PR103\tfamily\tx\ty\thttps://submachine.gitbook.io/",
            "choose from name, kind, source",
        ),
        (
            "AB000\tname\tx\ty\thttps://submachine.gitbook.io/",
            "unknown correction AB000",
        ),
        (
            "PR103\tname\tSubMachine\tA\thttps://submachine.gitbook.io/\nPR103\tname\tA\tB\thttps://submachine.gitbook.io/",
            "repeated correction",
        ),
    ] {
        let out = with(row);
        assert!(!out.status.success() && out.stdout.is_empty(), "{row}");
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains(reason), "{row}: {error}");
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rejected_supplement_prevents_even_unrelated_output() {
    let root = copy_docs("products");
    let dir = root.join("system/products");
    let additions = dir.join("additions.tsv");
    let exclusions = dir.join("exclusions.tsv");
    let rows = fs::read_to_string(&additions).unwrap();
    let omitted = fs::read_to_string(&exclusions).unwrap();
    assert!(products(&root, Some("AE001")).status.success());
    for (from, to) in [
        ("PR101\tRE:Vision DEFlicker", "PR102\tRE:Vision DEFlicker"),
        ("RE:Vision DEFlicker", "Knights   Excalibur"),
        ("RE:Vision DEFlicker", "=test"),
        ("SubMachine\tplugin", "SubMachine\tbuiltin"),
        (
            "https://submachine.gitbook.io",
            "http://submachine.gitbook.io",
        ),
        ("what-is-submachine\topened", "what-is-submachine\tverified"),
    ] {
        let changed = rows.replacen(from, to, 1);
        assert_ne!(rows, changed);
        fs::write(&additions, changed).unwrap();
        let out = products(&root, Some("AE001"));
        assert!(!out.status.success() && out.stdout.is_empty(), "{to}");
    }
    fs::write(&additions, rows).unwrap();
    for id in ["PR053", "SP001", "AB000"] {
        fs::write(
            &exclusions,
            format!("{omitted}{id}\tUnknown\thttps://example.org/\n"),
        )
        .unwrap();
        let out = products(&root, Some("AE001"));
        assert!(!out.status.success() && out.stdout.is_empty());
    }
    fs::write(&exclusions, omitted).unwrap();
    for (file, from, to) in [
        ("reserves.tsv", "filmcraft\tPR104", "filmcraft\tAE001"),
        ("reserves.tsv", "filmcraft\tPR104", "filmcraft\tPR104 PR104"),
        ("reserves.tsv", "filmcraft\tPR104", "filmcraft\tPR104 PR101"),
        ("questions.tsv", "GC085", "PR088"),
    ] {
        let file = dir.join(file);
        let text = fs::read_to_string(&file).unwrap();
        let changed = text.replacen(from, to, 1);
        assert_ne!(text, changed);
        fs::write(&file, changed).unwrap();
        let out = products(&root, Some("AE001"));
        assert!(!out.status.success() && out.stdout.is_empty());
        fs::write(&file, text).unwrap();
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn sample_export_keeps_graph_products_distinct_and_omits_reserves() {
    let export = published(Some("--sample"));
    let mut selected = export.lines().skip(1);
    let all = published(Some(""));
    for row in all.lines().skip(1).filter(|row| row.contains("\tsample\t")) {
        assert_eq!(selected.next(), Some(row));
    }
    assert_eq!(selected.next(), None);
    assert_eq!(export.lines().count(), 2401);
    assert!(
        export
            .lines()
            .skip(1)
            .all(|row| row.ends_with("\tsample\tfalse"))
    );
    for (study, count) in [("materialcraft", 73), ("texturecraft", 50)] {
        assert_eq!(
            export
                .lines()
                .filter(|row| {
                    let fields: Vec<_> = row.split('\t').collect();
                    fields[0] == study && fields[3] == "graph"
                })
                .count(),
            count
        );
    }
}

#[test]
fn every_source_has_one_selected_delivery_proof() {
    let summaries = published(None);
    let listed = published(Some(""));
    let mut studies = std::collections::BTreeSet::new();
    for line in summaries.lines().skip(1) {
        let study = line.split('\t').next().unwrap();
        studies.insert(study);
        let counts: Vec<_> = line
            .split('\t')
            .skip(1)
            .map(|v| v.parse::<usize>().unwrap())
            .collect();
        let rows: Vec<_> = listed
            .lines()
            .filter(|r| r.starts_with(&format!("{study}\t")))
            .collect();
        assert_eq!(rows.len(), counts[0] + counts[3]);
        assert_eq!(
            rows.iter().filter(|row| row.contains("\tsample\t")).count(),
            counts[0]
        );
    }
    let guide = fs::read_to_string(Path::new(DOCS).join("system/products/proofs.md")).unwrap();
    let index = fs::read_to_string(Path::new(DOCS).join("system/products/README.md")).unwrap();
    for row in guide
        .lines()
        .filter(|line| line.starts_with("| ") && !line.starts_with("| Study "))
    {
        let cells: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        let [study, id, operation, control, cost] = cells.as_slice() else {
            panic!("{row}")
        };
        assert!(studies.remove(study), "{study}");
        let link = format!("| {study} |");
        let example = format!("| {id} ");
        assert!(
            index
                .lines()
                .any(|line| line.starts_with(&link) && line.contains(&example)),
            "{study} {id}"
        );
        assert!(
            [operation, control, cost]
                .iter()
                .all(|value| !value.is_empty())
        );
        let prefix = format!("{study}\t{id}\t");
        assert!(
            listed
                .lines()
                .any(|line| line.starts_with(&prefix) && line.contains("\tsample\t")),
            "{prefix}"
        );
    }
    assert!(studies.is_empty(), "{studies:?}");
}
