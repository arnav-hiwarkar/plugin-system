use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
const JOIN: &str = "id\toperations\tscopes\tui\tseams\tcompute\trefusal\tsaved\tcomparison\tacceptance\tstatus\tevidence";
const SEAMS: &str = "seam\thost\trepo\trev\tpath\tsymbol\ttoday\tcontract\tsize\trisk";
const GATE: &str = "gate\trow\thash";

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(out: Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn oracle_fnv1a(text: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn sample() -> Vec<String> {
    stdout(xtask(&["products", DOCS, "effectcraft"]))
        .lines()
        .skip(1)
        .filter(|row| row.split('\t').nth(10) == Some("sample"))
        .map(|row| row.split('\t').nth(1).unwrap().to_owned())
        .collect()
}

fn row(id: &str, status: &str, acceptance: &str) -> String {
    format!(
        "{id}\traster.effect\tcommon::OwnData\tinspector\tnone\twasm\tstale frame\tparams\tnative glow\t{acceptance}\t{status}\tsource:c365cc90aa69"
    )
}

fn converted(id: &str, output: &str) -> String {
    row(
        id,
        "partial+converted",
        &format!(
            "case: black frame => {output}; case: white frame => black frame; held: dot at seeded x => halo at x; null: {id} stays black"
        ),
    )
}

struct Fixture {
    base: PathBuf,
    rows: Vec<String>,
}

impl Fixture {
    fn new(test: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("gates-{test}-{}", std::process::id()));
        fs::create_dir_all(base.join("joins")).unwrap();
        fs::create_dir_all(base.join("gates")).unwrap();
        fs::write(
            base.join("joins/seams.tsv"),
            format!("{SEAMS}\nS-01\teffectcraft\tplugins-effectcraft\tc365cc90aa69\tcrates/a.rs\tfn a\tRenders\tsdk §7\tM\tlow\n"),
        )
        .unwrap();
        let mut rows: Vec<String> = sample()
            .iter()
            .map(|id| {
                row(
                    id,
                    "paper",
                    &format!("exported pixels match; null: {id} unchanged"),
                )
            })
            .collect();
        rows[0] = converted(&id_of(&rows[0]), "white frame");
        rows[1] = converted(&id_of(&rows[1]), "white frame");
        let fixture = Fixture { base, rows };
        fixture.write_join();
        fixture
    }

    fn id(&self, index: usize) -> String {
        id_of(&self.rows[index])
    }

    fn write_join(&self) {
        fs::write(
            self.base.join("joins/effectcraft.tsv"),
            format!("{JOIN}\n{}\n", self.rows.join("\n")),
        )
        .unwrap();
    }

    fn joins(&self) -> String {
        self.base.join("joins").to_str().unwrap().to_owned()
    }

    fn hash(&self, id: &str) -> String {
        stdout(xtask(&[
            "joins",
            DOCS,
            "--hash",
            "effectcraft",
            id,
            &self.joins(),
        ]))
        .trim_end()
        .to_owned()
    }

    fn manifest(&self, rows: &[(&str, &str, &str)]) {
        let mut text = format!("{GATE}\n");
        for (gate, id, hash) in rows {
            text.push_str(&format!("{gate}\t{id}\t{hash}\n"));
        }
        fs::write(self.base.join("gates/effectcraft.tsv"), text).unwrap();
    }

    fn gates(&self) -> Output {
        xtask(&["joins", DOCS, "--gates", "effectcraft", &self.joins()])
    }

    fn error(&self) -> String {
        let out = self.gates();
        assert!(!out.status.success());
        String::from_utf8(out.stderr).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn id_of(row: &str) -> String {
    row.split('\t').next().unwrap().to_owned()
}

fn correct(fixture: &Fixture) -> Vec<(String, String)> {
    [0, 1]
        .iter()
        .map(|&i| (fixture.id(i), fixture.hash(&fixture.id(i))))
        .collect()
}

#[test]
fn oracle_matches_published_fnv1a_vectors() {
    assert_eq!(oracle_fnv1a(""), "cbf29ce484222325");
    assert_eq!(oracle_fnv1a("a"), "af63dc4c8601ec8c");
}

#[test]
fn printed_hash_is_fnv1a_of_the_full_join_line() {
    let fixture = Fixture::new("printed-hash");
    for index in [0, 1, 2] {
        assert_eq!(
            fixture.hash(&fixture.id(index)),
            oracle_fnv1a(&fixture.rows[index])
        );
    }
    assert_ne!(fixture.hash(&fixture.id(0)), fixture.hash(&fixture.id(1)));
}

#[test]
fn gating_rows_cover_required_ids_with_two_converted_rows() {
    let fixture = Fixture::new("pass");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[1].0, &rows[1].1),
        ("X63", &rows[0].0, &rows[0].1),
    ]);
    let text = stdout(fixture.gates());
    let plain = stdout(xtask(&["joins", DOCS, &fixture.joins()]));
    assert_eq!(text, format!("{}gate\trows\nX54\t2\nX63\t1\n", plain));
}

#[test]
fn gating_rows_cover_required_ids_rejects_an_unmapped_id() {
    let fixture = Fixture::new("unmapped");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", "NOPE999", &rows[1].1),
    ]);
    let error = fixture.error();
    assert!(error.contains("gating row NOPE999 is not in"), "{error}");
}

#[test]
fn gating_rows_cover_required_ids_rejects_an_unmarked_row() {
    let fixture = Fixture::new("unmarked");
    let rows = correct(&fixture);
    let plain = fixture.id(2);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &plain, &fixture.hash(&plain)),
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!("gating row {plain} has status paper")),
        "{error}"
    );
}

#[test]
fn gating_rows_cover_required_ids_rejects_a_stale_hash() {
    let mut fixture = Fixture::new("stale");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[1].0, &rows[1].1),
    ]);
    assert!(fixture.gates().status.success());
    fixture.rows[1] = converted(&rows[1].0, "gray frame");
    fixture.write_join();
    let error = fixture.error();
    assert!(
        error.contains(&format!("stale hash for {}", rows[1].0)),
        "{error}"
    );
    assert!(!error.contains(&format!("stale hash for {}", rows[0].0)));
}

#[test]
fn gating_rows_cover_required_ids_rejects_a_malformed_hash() {
    let fixture = Fixture::new("malformed-hash");
    let rows = correct(&fixture);
    let upper = rows[0].1.to_uppercase();
    fixture.manifest(&[("X54", &rows[0].0, &upper)]);
    assert!(fixture.error().contains("is not 16 lower-case hex digits"));
}

#[test]
fn gating_rows_cover_required_ids_rejects_a_repeated_pair() {
    let fixture = Fixture::new("repeated");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[0].0, &rows[0].1),
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!("repeats gate X54 row {}", rows[0].0)),
        "{error}"
    );
}

#[test]
fn gating_rows_cover_required_ids_rejects_an_empty_or_missing_manifest() {
    let fixture = Fixture::new("empty");
    assert!(fixture.error().contains("No such file"));
    fixture.manifest(&[]);
    assert!(fixture.error().contains("no gate rows"));
}

#[test]
fn gates_still_run_the_join_checks() {
    let mut fixture = Fixture::new("join-checks");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[0].0, &rows[0].1)]);
    fixture.rows[5] = row(&fixture.id(5), "unknown", "null: x");
    fixture.write_join();
    assert!(fixture.error().contains("status \"unknown\""));
}

#[test]
fn hash_rejects_an_unknown_row_and_a_path_like_study() {
    let fixture = Fixture::new("hash-errors");
    let out = xtask(&[
        "joins",
        DOCS,
        "--hash",
        "effectcraft",
        "NOPE999",
        &fixture.joins(),
    ]);
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("no row NOPE999")
    );
    let out = xtask(&[
        "joins",
        DOCS,
        "--hash",
        "../effectcraft",
        "x",
        &fixture.joins(),
    ]);
    assert!(!out.status.success());
    let out = xtask(&["joins", DOCS, "--gates"]);
    assert!(String::from_utf8(out.stderr).unwrap().starts_with("usage:"));
}

#[test]
fn gating_rows_cover_required_ids_rejects_a_converted_row_the_manifest_omits() {
    let fixture = Fixture::new("omitted");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[0].0, &rows[0].1)]);
    let error = fixture.error();
    assert!(
        error.contains(&format!(
            "converted row {} is not named in its gate manifest",
            rows[1].0
        )),
        "{error}"
    );
}

#[test]
fn plain_joins_rejects_converted_rows_without_a_manifest() {
    let fixture = Fixture::new("no-manifest");
    let out = xtask(&["joins", DOCS, &fixture.joins()]);
    assert!(!out.status.success());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(
        error.contains("converted rows need a gate manifest naming them"),
        "{error}"
    );
}

#[test]
fn gates_reads_the_manifest_beside_the_named_joins_path_not_its_symlink_target() {
    let fixture = Fixture::new("symlink");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[1].0, &rows[1].1),
    ]);
    let apparent = fixture.base.join("apparent");
    fs::create_dir_all(apparent.join("gates")).unwrap();
    std::os::unix::fs::symlink(fixture.base.join("joins"), apparent.join("joins")).unwrap();
    fs::write(
        apparent.join("gates/effectcraft.tsv"),
        format!(
            "{GATE}\nX54\t{}\t0000000000000000\nX54\t{}\t{}\n",
            rows[0].0, rows[1].0, rows[1].1
        ),
    )
    .unwrap();
    let out = xtask(&[
        "joins",
        DOCS,
        "--gates",
        "effectcraft",
        apparent.join("joins").to_str().unwrap(),
    ]);
    assert!(!out.status.success());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("stale hash"), "{error}");
}

#[test]
fn hash_rejects_a_row_with_an_extra_column() {
    let mut fixture = Fixture::new("extra-column");
    fixture.rows[2].push('\t');
    fixture.write_join();
    let out = xtask(&[
        "joins",
        DOCS,
        "--hash",
        "effectcraft",
        &fixture.id(2),
        &fixture.joins(),
    ]);
    assert!(!out.status.success());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("expected 12 columns"), "{error}");
}

#[test]
fn a_joins_folder_whose_name_starts_with_dashes_still_runs() {
    let fixture = Fixture::new("dash-name");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[1].0, &rows[1].1),
    ]);
    std::os::unix::fs::symlink(fixture.base.join("joins"), fixture.base.join("--fixture")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&fixture.base)
        .args(["joins", DOCS, "--fixture"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
