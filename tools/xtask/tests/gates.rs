use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
const JOIN: &str = "id\toperations\tscopes\tui\tseams\tcompute\trefusal\tsaved\tcomparison\tacceptance\tstatus\tevidence";
const SEAMS: &str = "seam\thost\trepo\trev\tpath\tsymbol\ttoday\tcontract\tsize\trisk";
const GATE: &str = "gate\trow\thash\treviews";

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
        fs::create_dir_all(base.join("work")).unwrap();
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
        let mut verdicts = String::new();
        for (_, id, hash) in rows {
            let line = format!("Verdict {id}: accept {hash}\n");
            if !verdicts.contains(&line) {
                verdicts.push_str(&line);
            }
        }
        self.review("RA.md", &verdicts);
        self.review("RB.md", &verdicts);
        self.reviewed(
            &rows
                .iter()
                .map(|(gate, id, hash)| {
                    (*gate, *id, *hash, "RA.md=correctness,RB.md=recomputation")
                })
                .collect::<Vec<_>>(),
        );
    }

    fn reviewed(&self, rows: &[(&str, &str, &str, &str)]) {
        let mut text = format!("{GATE}\n");
        for (gate, id, hash, reviews) in rows {
            text.push_str(&format!("{gate}\t{id}\t{hash}\t{reviews}\n"));
        }
        fs::write(self.base.join("gates/effectcraft.tsv"), text).unwrap();
    }

    fn review(&self, name: &str, text: &str) {
        fs::write(self.base.join("work").join(name), text).unwrap();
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
            "{GATE}\nX54\t{}\t0000000000000000\tRA.md=correctness,RB.md=recomputation\nX54\t{}\t{}\tRA.md=correctness,RB.md=recomputation\n",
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

#[test]
fn gating_rows_need_two_distinct_accepting_reviews_of_the_current_hash() {
    let fixture = Fixture::new("reviews-pass");
    let rows = correct(&fixture);
    let accept = format!("Verdict {}: accept {}\n", rows[0].0, rows[0].1);
    fixture.review("R1.md", &accept);
    fixture.review("R2.md", &accept);
    fixture.reviewed(&[(
        "X54",
        &rows[0].0,
        &rows[0].1,
        "R1.md=correctness,R2.md=recomputation",
    )]);
    let both = format!(
        "Verdict {}: reject {}\nVerdict {}: accept {}\n",
        rows[0].0, rows[0].1, rows[1].0, rows[1].1
    );
    fixture.review("R3.md", &both);
    fixture.review("R4.md", &both);
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=correctness,R2.md=recomputation",
        ),
        (
            "X54",
            &rows[1].0,
            &rows[1].1,
            "R3.md=correctness,R4.md=correctness",
        ),
    ]);
    assert!(
        fixture.gates().status.success(),
        "{}",
        String::from_utf8_lossy(&fixture.gates().stderr)
    );
}

#[test]
fn gating_rows_reject_a_single_or_repeated_review() {
    let fixture = Fixture::new("reviews-one");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    fixture.reviewed(&[
        ("X54", &rows[0].0, &rows[0].1, "RA.md=correctness"),
        (
            "X54",
            &rows[1].0,
            &rows[1].1,
            "RA.md=correctness,RA.md=correctness",
        ),
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!(
            "gating row {} needs at least two distinct reviews",
            rows[0].0
        )),
        "{error}"
    );
    assert!(
        error.contains(&format!(
            "gating row {} needs at least two distinct reviews",
            rows[1].0
        )),
        "{error}"
    );
}

#[test]
fn gating_rows_reject_a_review_that_does_not_accept_the_current_hash() {
    let mut fixture = Fixture::new("reviews-stale");
    let rows = correct(&fixture);
    fixture.manifest(&[
        ("X54", &rows[0].0, &rows[0].1),
        ("X54", &rows[1].0, &rows[1].1),
    ]);
    assert!(fixture.gates().status.success());
    fixture.rows[1] = converted(&rows[1].0, "gray frame");
    fixture.write_join();
    let rehashed = fixture.hash(&rows[1].0);
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "RA.md=correctness,RB.md=recomputation",
        ),
        (
            "X54",
            &rows[1].0,
            &rehashed,
            "RA.md=correctness,RB.md=recomputation",
        ),
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!("review RA.md does not accept {rehashed}")),
        "{error}"
    );
    assert!(!error.contains("stale hash"), "{error}");
}

#[test]
fn gating_rows_reject_a_rejecting_review() {
    let fixture = Fixture::new("reviews-reject");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    fixture.review(
        "R1.md",
        &format!("Verdict {}: accept {}\n", rows[0].0, rows[0].1),
    );
    fixture.review(
        "R2.md",
        &format!("Verdict {}: reject {}\n", rows[0].0, rows[0].1),
    );
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=correctness,R2.md=recomputation",
        ),
        (
            "X54",
            &rows[1].0,
            &rows[1].1,
            "RA.md=correctness,RB.md=recomputation",
        ),
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!("review R2.md does not accept {}", rows[0].1)),
        "{error}"
    );
}

#[test]
fn gating_rows_accept_only_one_exact_verdict_line_for_the_row() {
    let fixture = Fixture::new("reviews-verdict");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    let (id, hash) = (&rows[0].0, &rows[0].1);
    let other = (
        "X54",
        rows[1].0.as_str(),
        rows[1].1.as_str(),
        "RA.md=correctness,RB.md=recomputation",
    );
    let cases = [
        format!("Verdict {id}: reject {hash}. I do not accept {hash}.\n"),
        format!("I accept {hash} on paper.\n"),
        format!("Verdict: accept {hash}\n"),
        format!("Verdict {id}: accept {hash}\nVerdict {id}: reject {hash}\n"),
        format!("Verdict {id}: accept {hash}.\n"),
        format!("Verdict {}: accept {hash}\n", rows[1].0),
    ];
    fixture.review("R1.md", &format!("Verdict {id}: accept {hash}\n"));
    for (index, text) in cases.iter().enumerate() {
        fixture.review("R2.md", text);
        fixture.reviewed(&[
            ("X54", id, hash, "R1.md=correctness,R2.md=recomputation"),
            other,
        ]);
        let error = fixture.error();
        assert!(error.contains("review R2.md"), "case {index}: {error}");
        assert!(!error.contains("review R1.md"), "case {index}: {error}");
    }
    fixture.review(
        "R2.md",
        &format!("Findings mention accept {hash}.\n\n  Verdict {id}: accept {hash}  \n"),
    );
    fixture.reviewed(&[
        ("X54", id, hash, "R1.md=correctness,R2.md=recomputation"),
        other,
    ]);
    let out = fixture.gates();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn gating_rows_reject_a_missing_or_escaping_review_path() {
    let fixture = Fixture::new("reviews-path");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    fs::write(
        fixture.base.join("outside.md"),
        format!("accept {}\n", rows[0].1),
    )
    .unwrap();
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "RA.md=correctness,ghost.md=recomputation",
        ),
        (
            "X54",
            &rows[1].0,
            &rows[1].1,
            "RA.md=correctness,../outside.md=recomputation",
        ),
    ]);
    let error = fixture.error();
    assert!(error.contains("review ghost.md"), "{error}");
    assert!(
        error.contains("review ../outside.md is not a file name in work/"),
        "{error}"
    );
}

#[test]
fn gating_rows_reject_two_recomputation_reviews_without_a_correctness_review() {
    let fixture = Fixture::new("reviews-roles");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    let accept = format!("Verdict {}: accept {}\n", rows[0].0, rows[0].1);
    fixture.review("R1.md", &accept);
    fixture.review("R2.md", &accept);
    let other = (
        "X54",
        rows[1].0.as_str(),
        rows[1].1.as_str(),
        "RA.md=correctness,RB.md=recomputation",
    );
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=recomputation,R2.md=recomputation",
        ),
        other,
    ]);
    let error = fixture.error();
    assert!(
        error.contains(&format!(
            "gating row {} needs at least one correctness review",
            rows[0].0
        )),
        "{error}"
    );
    assert!(
        !error.contains(&format!("gating row {} needs", rows[1].0)),
        "{error}"
    );
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=correctness,R2.md=correctness",
        ),
        other,
    ]);
    let out = fixture.gates();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn gating_rows_reject_a_review_without_a_known_role() {
    let fixture = Fixture::new("reviews-unroled");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    let accept = format!("Verdict {}: accept {}\n", rows[0].0, rows[0].1);
    fixture.review("R1.md", &accept);
    fixture.review("R2.md", &accept);
    let other = (
        "X54",
        rows[1].0.as_str(),
        rows[1].1.as_str(),
        "RA.md=correctness,RB.md=recomputation",
    );
    for (reviews, entry) in [
        ("R1.md=correctness,R2.md", "\"R2.md\""),
        ("R1.md=correctness,R2.md=skim", "\"R2.md=skim\""),
    ] {
        fixture.reviewed(&[("X54", &rows[0].0, &rows[0].1, reviews), other]);
        let error = fixture.error();
        assert!(
            error.contains(&format!("review entry {entry} needs a role")),
            "{reviews}: {error}"
        );
    }
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=correctness,R1.md=recomputation,R2.md=recomputation",
        ),
        other,
    ]);
    let error = fixture.error();
    assert!(
        error.contains("review R1.md is named twice with different roles"),
        "{error}"
    );
}

#[test]
fn gating_rows_reject_one_review_file_named_two_ways() {
    let fixture = Fixture::new("reviews-aliases");
    let rows = correct(&fixture);
    fixture.manifest(&[("X54", &rows[1].0, &rows[1].1)]);
    let accept = format!("Verdict {}: accept {}\n", rows[0].0, rows[0].1);
    fs::create_dir_all(fixture.base.join("work/a")).unwrap();
    fixture.review("a/r.md", &accept);
    fixture.review("R1.md", &accept);
    fixture.review("r1.md", &accept);
    let other = (
        "X54",
        rows[1].0.as_str(),
        rows[1].1.as_str(),
        "RA.md=correctness,RB.md=recomputation",
    );
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "a/r.md=correctness,a/./r.md=correctness",
        ),
        other,
    ]);
    let error = fixture.error();
    assert!(
        error.contains("review a/r.md is not a file name in work/"),
        "{error}"
    );
    assert!(
        error.contains("review a/./r.md is not a file name in work/"),
        "{error}"
    );
    fixture.reviewed(&[
        (
            "X54",
            &rows[0].0,
            &rows[0].1,
            "R1.md=correctness,r1.md=correctness",
        ),
        other,
    ]);
    let error = fixture.error();
    assert!(
        error.contains("review r1.md names the same file as R1.md"),
        "{error}"
    );
    assert!(
        error.contains(&format!(
            "gating row {} needs at least two distinct reviews",
            rows[0].0
        )),
        "{error}"
    );
}
