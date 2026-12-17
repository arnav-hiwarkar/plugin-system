use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
const JOIN: &str = "id\toperations\tscopes\tui\tseams\tcompute\trefusal\tsaved\tcomparison\tacceptance\tstatus\tevidence";
const SEAMS: &str = "seam\thost\trepo\trev\tpath\tsymbol\ttoday\tcontract\tsize\trisk";

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .unwrap()
}

fn sample(study: &str) -> Vec<String> {
    let out = xtask(&["products", DOCS, study]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .skip(1)
        .filter(|row| row.split('\t').nth(10) == Some("sample"))
        .map(|row| row.split('\t').nth(1).unwrap().to_owned())
        .collect()
}

struct Fixture(PathBuf);

impl Fixture {
    fn new(test: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("joins-{test}-{}", std::process::id()))
            .join("joins");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("seams.tsv"),
            format!(
                "{SEAMS}\nS-01\teffectcraft\tplugins-effectcraft\tc365cc90aa69\tcrates/a.rs\tfn a\tRenders\tsdk §7\tM\tlow\nF-01\tfilmcraft\tplugins-filmcraft\t05825bc05f5a\tcrates/b.rs\tfn b\tWrites\tsdk §9\tL\thigh\n"
            ),
        )
        .unwrap();
        Fixture(dir)
    }

    fn join(&self, study: &str, rows: &[String]) {
        let mut text = format!("{JOIN}\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        fs::write(self.0.join(format!("{study}.tsv")), text).unwrap();
    }

    fn run(&self) -> Output {
        xtask(&["joins", DOCS, self.0.to_str().unwrap()])
    }

    fn gate_every_converted_row(&self, study: &str, ids: &[&str]) {
        let gates = self.0.with_file_name("gates");
        fs::create_dir_all(&gates).unwrap();
        let mut text = "gate\trow\thash\treviews\n".to_owned();
        for id in ids {
            let out = xtask(&["joins", DOCS, "--hash", study, id, self.0.to_str().unwrap()]);
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let hash = String::from_utf8(out.stdout).unwrap();
            text.push_str(&format!("X63\t{id}\t{}\tRA.md,RB.md\n", hash.trim_end()));
        }
        fs::write(gates.join(format!("{study}.tsv")), text).unwrap();
    }

    fn error(&self) -> String {
        let out = self.run();
        assert!(!out.status.success());
        String::from_utf8(out.stderr).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(base) = self.0.parent() {
            let _ = fs::remove_dir_all(base);
        }
    }
}

fn row(id: &str, seams: &str, status: &str, evidence: &str) -> String {
    row_with_acceptance(
        id,
        seams,
        status,
        evidence,
        &format!("exported pixels match; null: pass-through leaves {id} unchanged"),
    )
}

fn row_with_acceptance(
    id: &str,
    seams: &str,
    status: &str,
    evidence: &str,
    acceptance: &str,
) -> String {
    format!(
        "{id}\traster.effect,missing:mask.read\tcommon::OwnData\tinspector\t{seams}\twasm,gpu-plan\tstale frame\tparams\tnative glow\t{acceptance}\t{status}\t{evidence}"
    )
}

fn complete(seams: &str) -> Vec<String> {
    sample("effectcraft")
        .iter()
        .map(|id| row(id, seams, "paper", "source:c365cc90aa69"))
        .collect()
}

fn join_with_acceptance(test: &str, status: &str, acceptance: &str) -> Fixture {
    let fixture = Fixture::new(test);
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap();
    rows[0] = row_with_acceptance(id, "none", status, "paper", acceptance);
    fixture.join("effectcraft", &rows);
    fixture
}

#[test]
fn a_converted_row_needs_two_cases() {
    let fixture = join_with_acceptance(
        "converted-one-case",
        "partial+converted",
        "case: black frame => white frame; null: black frame",
    );
    assert!(fixture.error().contains("at least two case: clauses"));
}

#[test]
fn a_converted_row_rejects_identical_expected_outputs() {
    let fixture = join_with_acceptance(
        "converted-same-output",
        "partial+converted",
        "case: black frame => white frame; case: gray frame => white  frame; null: first frame stays black",
    );
    assert!(fixture.error().contains("distinct expected outputs"));
}

#[test]
fn a_converted_row_accepts_distinct_cases_and_equal_output_controls() {
    let pair =
        "case: black frame at frame 1 => white frame; case: white frame at frame 1 => black frame";
    for (test, cases) in [
        ("converted-distinct", pair.to_owned()),
        (
            "converted-control",
            format!("{pair}; case: black frame at frame 2 => white frame"),
        ),
    ] {
        let fixture = join_with_acceptance(
            test,
            "partial+converted",
            &format!("{cases}; held: dot at seeded x => halo at x; null: first frame stays black"),
        );
        let id = complete("none")[0].split('\t').next().unwrap().to_owned();
        fixture.gate_every_converted_row("effectcraft", &[&id]);
        let out = fixture.run();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8(out.stdout)
                .unwrap()
                .lines()
                .any(|line| line == "effectcraft\t100\t99\t1\t0\t0\t0\t100\t1\t0")
        );
    }
}

#[test]
fn an_unconverted_row_can_keep_legacy_acceptance() {
    let fixture = join_with_acceptance(
        "unconverted",
        "partial",
        "Invert a black frame to white; null: first frame stays black",
    );
    assert!(fixture.run().status.success());
}

#[test]
fn converted_cases_need_well_formed_distinct_inputs_and_a_null_outcome() {
    for (name, acceptance, error) in [
        (
            "duplicate",
            "case: black frame => white frame; case: black  frame => black frame; null: first frame stays black",
            "repeats a case input",
        ),
        (
            "empty-input",
            "case: black frame => white frame; case: => black frame; null: first frame stays black",
            "case: <input> => <expected output>",
        ),
        (
            "empty-output",
            "case: black frame => white frame; case: white frame => ; null: first frame stays black",
            "case: <input> => <expected output>",
        ),
        (
            "empty-null",
            "case: black frame => white frame; case: white frame => black frame; null:",
            "nonempty null: outcome",
        ),
    ] {
        let fixture = join_with_acceptance(name, "partial+converted", acceptance);
        assert!(fixture.error().contains(error));
    }
}

#[test]
fn conversion_keeps_existing_status_requirements() {
    let cases = "case: black frame => white frame; case: white frame => black frame; held: dot at seeded x => halo at x; null: first frame stays black";
    for (test, status, error) in [
        (
            "converted-blocked",
            "blocked+converted",
            "blocked status cannot be converted",
        ),
        (
            "converted-unmeasured",
            "verified+converted",
            "verified needs evidence",
        ),
    ] {
        let fixture = join_with_acceptance(test, status, cases);
        assert!(fixture.error().contains(error));
    }
}

#[test]
fn a_complete_join_reports_statuses_missing_operations_and_seam_use() {
    let fixture = Fixture::new("complete");
    let ids = sample("effectcraft");
    assert_eq!(ids.len(), 100);
    fixture.join("effectcraft", &complete("S-01"));
    let out = fixture.run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.lines()
            .any(|l| l == "effectcraft\t100\t100\t0\t0\t0\t0\t100\t1\t0")
    );
    assert!(text.lines().any(|l| l == "filmcraft\tpending"));
    assert!(text.lines().any(|l| l == "S-01\t100"));
}

#[test]
fn a_missing_or_foreign_case_is_rejected() {
    let fixture = Fixture::new("coverage");
    let mut rows = complete("none");
    rows.pop();
    fixture.join("effectcraft", &rows);
    assert!(fixture.error().contains("missing"));
    rows.push(row("PR001", "none", "paper", "paper"));
    fixture.join("effectcraft", &rows);
    assert!(
        fixture
            .error()
            .contains("PR001 is not in the effectcraft sample")
    );
}

#[test]
fn verified_requires_a_measurement() {
    let fixture = Fixture::new("verified");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    rows[0] = row(&id, "none", "verified", "source:c365cc90aa69");
    fixture.join("effectcraft", &rows);
    assert!(fixture.error().contains("verified needs evidence"));
    rows[0] = row(&id, "none", "verified", "measured:run-1");
    fixture.join("effectcraft", &rows);
    assert!(fixture.run().status.success());
}

#[test]
fn seams_must_exist_and_belong_to_the_host() {
    let fixture = Fixture::new("seams");
    fixture.join("effectcraft", &complete("S-99"));
    assert!(fixture.error().contains("unknown seam S-99"));
    fixture.join("effectcraft", &complete("F-01"));
    assert!(fixture.error().contains("belongs to filmcraft"));
}

#[test]
fn unknown_status_compute_and_study_are_rejected() {
    let fixture = Fixture::new("vocabulary");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    rows[0] = row(&id, "none", "done", "paper");
    fixture.join("effectcraft", &rows);
    assert!(fixture.error().contains("status \"done\""));
    rows[0] = row(&id, "none", "paper", "paper").replace("wasm,gpu-plan", "cloud");
    fixture.join("effectcraft", &rows);
    assert!(fixture.error().contains("compute \"cloud\""));
    fixture.join("effectcraft", &complete("none"));
    fixture.join("photoshop", &[]);
    assert!(fixture.error().contains("unknown study"));
}

#[test]
fn a_seam_needs_a_pinned_revision_and_a_relative_path() {
    let fixture = Fixture::new("revision");
    let path = Path::new(&fixture.0).join("seams.tsv");
    fs::write(&path, format!("{SEAMS}\nS-01\teffectcraft\tplugins-effectcraft\tmain\tcrates/a.rs\tfn a\tRenders\tsdk\tM\tlow\n")).unwrap();
    fixture.join("effectcraft", &complete("S-01"));
    assert!(
        fixture
            .error()
            .contains("is not a 12–40 digit hex revision")
    );
    fs::write(&path, format!("{SEAMS}\nS-01\teffectcraft\tplugins-effectcraft\tc365cc90aa69\t../x.rs\tfn a\tRenders\tsdk\tM\tlow\n")).unwrap();
    assert!(fixture.error().contains("must stay inside the repository"));
}

#[test]
fn seam_symbols_are_checked_at_their_pinned_revision() {
    let fixture = Fixture::new("git");
    let workspace = fixture.0.parent().unwrap();
    let repo = workspace.join("plugins-home");
    fs::create_dir_all(repo.join("tools/xtask/src")).unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&repo)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    git(&["init", "--object-format=sha1"]);
    let source = repo.join("tools/xtask/src/main.rs");
    fs::write(&source, "fn main() {}").unwrap();
    git(&["add", "tools/xtask/src/main.rs"]);
    git(&["commit", "-m", "Pinned symbol"]);
    let revision = git(&["rev-parse", "HEAD"]);
    let rev = revision.trim();
    fs::write(source, "fn joins_did_not_exist_at_this_revision() {}").unwrap();
    git(&["commit", "-am", "Change symbol after pin"]);
    let write = |symbol: &str| {
        fs::write(
            fixture.0.join("seams.tsv"),
            format!("{SEAMS}\nS-01\teffectcraft\tplugins-home\t{rev}\ttools/xtask/src/main.rs\t{symbol}\tRuns\tnone\tS\tlow\n"),
        )
        .unwrap();
        xtask(&[
            "seams",
            fixture.0.to_str().unwrap(),
            workspace.to_str().unwrap(),
        ])
    };
    let found = write("fn main()");
    assert!(
        found.status.success(),
        "{}",
        String::from_utf8_lossy(&found.stderr)
    );
    assert_eq!(
        String::from_utf8(found.stdout).unwrap().trim(),
        "seams\t1\tverified"
    );
    let absent = write("fn joins_did_not_exist_at_this_revision");
    assert!(!absent.status.success());
    assert!(
        String::from_utf8(absent.stderr)
            .unwrap()
            .contains("not found in plugins-home")
    );
}

#[test]
fn scopes_are_permission_families_and_guest_network_is_blocked() {
    let fixture = Fixture::new("scopes");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    let with = |scopes: &str, status: &str| {
        row(&id, "none", status, "paper").replace("\tcommon::OwnData\t", &format!("\t{scopes}\t"))
    };
    for accepted in [
        "none",
        "document.read (admitted text, language),document.propose (findings and fixes)",
        "media.read(Layers)[target], common::OwnData, document.read[mask-pairs]",
        "common::OwnFrames, files[output-and-reopen]",
    ] {
        rows[0] = with(accepted, "paper");
        fixture.join("effectcraft", &rows);
        let out = fixture.run();
        assert!(
            out.status.success(),
            "{accepted}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    for (rejected, reason) in [
        ("None", "is not none or a family"),
        ("placement", "is not none or a family"),
        ("filesystem", "is not none or a family"),
        ("document.read and edit", "is not none or a family"),
        ("document.read (open", "unclosed qualifier"),
        ("document.read [a)", "unbalanced"),
    ] {
        rows[0] = with(rejected, "paper");
        fixture.join("effectcraft", &rows);
        let error = fixture.error();
        assert!(error.contains(reason), "{rejected}: {error}");
    }
    rows[0] = with("document.read, network[api.example]", "partial");
    fixture.join("effectcraft", &rows);
    assert!(
        fixture
            .error()
            .contains("scope network is unavailable to plugins")
    );
    rows[0] = with("document.read, network[api.example]", "blocked");
    fixture.join("effectcraft", &rows);
    assert!(fixture.run().status.success());
}

#[test]
fn acceptance_without_a_null_outcome_is_rejected_unless_blocked() {
    let fixture = Fixture::new("null");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    let bare = row(&id, "none", "paper", "paper")
        .replace(&format!("; null: pass-through leaves {id} unchanged"), "");
    rows[0] = bare.clone();
    fixture.join("effectcraft", &rows);
    assert!(fixture.error().contains("acceptance needs a null: outcome"));
    rows[0] = bare.replace("\tpaper\tpaper", "\tblocked\tpaper");
    fixture.join("effectcraft", &rows);
    let out = fixture.run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn more_than_ten_rows_sharing_a_null_outcome_are_rejected() {
    let fixture = Fixture::new("repeated-null");
    let shared = |count: usize| {
        let mut rows = complete("none");
        for row in rows.iter_mut().take(count) {
            let id = row.split('\t').next().unwrap().to_owned();
            *row = row.replace(
                &format!("null: pass-through leaves {id} unchanged"),
                "null: the source is unchanged",
            );
        }
        rows
    };
    fixture.join("effectcraft", &shared(10));
    let out = fixture.run();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.lines()
            .any(|l| l == "effectcraft\t100\t100\t0\t0\t0\t0\t100\t1\t10"),
        "{text}"
    );
    fixture.join("effectcraft", &shared(11));
    assert!(
        fixture
            .error()
            .contains("11 rows share a null: outcome with another row, allowed 10")
    );
}

#[test]
fn an_operation_no_chapter_defines_must_be_marked_missing() {
    let fixture = Fixture::new("operations");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    rows[0] = row(&id, "none", "paper", "paper").replace(
        "raster.effect,missing:mask.read",
        "raster.effect,text.layout",
    );
    fixture.join("effectcraft", &rows);
    assert!(
        fixture
            .error()
            .contains("operation text.layout is not defined in the SDK chapters")
    );
    rows[0] = row(&id, "none", "paper", "paper").replace(
        "raster.effect,missing:mask.read",
        "raster.effect,missing:text.layout,layers@1,ui.page,text::replacerange",
    );
    fixture.join("effectcraft", &rows);
    let out = fixture.run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn an_extension_must_be_offered_on_the_study_host() {
    let fixture = Fixture::new("offers");
    let mut rows = complete("none");
    let id = rows[0].split('\t').next().unwrap().to_owned();
    let with = |operations: &str| {
        row(&id, "none", "paper", "paper").replace("raster.effect,missing:mask.read", operations)
    };
    for (operations, reason) in [
        (
            "raster.effect,raw@1",
            "extension raw@1 is not offered on EC",
        ),
        (
            "raster.effect,scene@1",
            "extension scene@1 is not offered on EC",
        ),
    ] {
        rows[0] = with(operations);
        fixture.join("effectcraft", &rows);
        let error = fixture.error();
        assert!(error.contains(reason), "{operations}: {error}");
    }
    for operations in [
        "raster.effect,draw@1",
        "raster.effect,missing:raw@1",
        "raster.effect,missing:scene@1",
    ] {
        rows[0] = with(operations);
        fixture.join("effectcraft", &rows);
        let out = fixture.run();
        assert!(
            out.status.success(),
            "{operations}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn a_converted_row_needs_a_held_case_drawn_after_freeze() {
    let fixture = join_with_acceptance(
        "converted-no-held",
        "partial+converted",
        "case: black frame => white frame; case: white frame => black frame; null: first frame stays black",
    );
    assert!(fixture.error().contains("needs a held: case"));
    let fixture = join_with_acceptance(
        "converted-bad-held",
        "partial+converted",
        "case: black frame => white frame; case: white frame => black frame; held: dot at seeded x; null: first frame stays black",
    );
    assert!(
        fixture
            .error()
            .contains("held: <input drawn after freeze> => <property>")
    );
}
