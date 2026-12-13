use super::{STUDIES, check_cell, products};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const JOIN: &str = "id\toperations\tscopes\tui\tseams\tcompute\trefusal\tsaved\tcomparison\tacceptance\tstatus\tevidence";
const SEAMS: &str = "seam\thost\trepo\trev\tpath\tsymbol\ttoday\tcontract\tsize\trisk";
const STATUSES: &[&str] = &["paper", "partial", "blocked", "host-only", "verified"];
const CONVERTED: &str = "+converted";
const GATE: &str = "gate\trow\thash\treviews";
const USAGE: &str = "usage: xtask joins <docs-directory> [--gates <study> | --hash <study> <row>] [joins-directory]";
const COMPUTE: &[&str] = &[
    "none",
    "host-kernel",
    "wasm",
    "gpu-plan",
    "native-helper",
    "job",
];
const SIZES: &[&str] = &["S", "M", "L"];
const SCOPES: &[&str] = &[
    "common::OwnData",
    "common::OwnFrames",
    "Derived::People",
    "document.read",
    "document.propose",
    "document.edit",
    "media.read",
    "files",
    "clipboard",
    "network",
    "local-service",
    "devices",
    "transfer",
    "background",
    "ui.replace",
    "native",
];
const GUEST_OFFLINE: &[&str] = &["network", "local-service", "devices"];
const MAX_REPEATED_NULLS: usize = 10;
const EXTENSION_TABLE: &str = "| Extension | Applies to | Adds | Hosts |";
const CHAPTERS: &[&str] = &[
    "sdk",
    "kinds",
    "ui",
    "compute",
    "document-api",
    "permissions",
    "persistence",
    "engine",
];

fn normalize_term(term: &str) -> String {
    let mut text = term.to_lowercase();
    while let Some(open) = text.rfind('(') {
        let Some(length) = text[open..].find(')') else {
            text.truncate(open);
            break;
        };
        text.replace_range(open..=open + length, "");
    }
    let end = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || "_.:-@".contains(c)))
        .unwrap_or(text.len());
    text.truncate(end);
    text.trim_end_matches(['.', ':']).to_owned()
}

fn defined_operations(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut terms = BTreeSet::new();
    for chapter in CHAPTERS {
        let path = root.join(format!("system/{chapter}.md"));
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (index, span) in text.split('`').enumerate() {
            if index % 2 == 1 {
                let nested = span
                    .split(['<', '>', ',', ' ', '&'])
                    .filter(|part| part.contains("::") || part.contains('.') || part.contains('@'));
                for term in std::iter::once(span).chain(nested).map(normalize_term) {
                    if !term.is_empty() {
                        terms.insert(term);
                    }
                }
            }
        }
    }
    Ok(terms)
}

fn extension_key(token: &str) -> String {
    match token.split_once('@') {
        Some((base, version)) => {
            let major = version.split('.').next().unwrap_or(version);
            format!("{base}@{major}")
        }
        None => token.to_owned(),
    }
}

fn extension_offers(root: &Path) -> Result<BTreeMap<String, BTreeSet<&'static str>>, String> {
    let path = root.join("system/kinds.md");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut offers = BTreeMap::new();
    let rows = text
        .lines()
        .skip_while(|line| !line.starts_with(EXTENSION_TABLE))
        .skip(2)
        .take_while(|line| line.starts_with("| `"));
    for row in rows {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let [_, name, _, adds, hosts, ..] = cells.as_slice() else {
            return Err(format!(
                "{}: malformed extension row {row:?}",
                path.display()
            ));
        };
        let codes = if adds.starts_with("Withheld") || adds.starts_with("Reserved") {
            BTreeSet::new()
        } else if hosts.contains("All 22") {
            host_codes().collect()
        } else {
            hosts
                .split(|c: char| !c.is_ascii_uppercase())
                .filter_map(|word| host_codes().find(|code| *code == word))
                .collect()
        };
        offers.insert(extension_key(name.trim_matches('`')), codes);
    }
    if offers.is_empty() {
        return Err(format!("{}: extension table not found", path.display()));
    }
    Ok(offers)
}

fn host_codes() -> impl Iterator<Item = &'static str> {
    STUDIES
        .iter()
        .filter(|(study, _)| host(study) == *study)
        .map(|(_, code)| *code)
}

fn host_code(study: &str) -> &'static str {
    STUDIES
        .iter()
        .find(|(name, _)| *name == host(study))
        .map_or("", |(_, code)| *code)
}

fn split_top_level(cell: &str) -> Result<Vec<&str>, String> {
    let mut items = Vec::new();
    let mut open = Vec::new();
    let mut start = 0;
    for (index, c) in cell.char_indices() {
        match c {
            '(' => open.push(')'),
            '[' => open.push(']'),
            ')' | ']' => {
                if open.pop() != Some(c) {
                    return Err(format!("unbalanced {c:?}"));
                }
            }
            ',' if open.is_empty() => {
                items.push(cell[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    if !open.is_empty() {
        return Err("unclosed qualifier".to_owned());
    }
    items.push(cell[start..].trim());
    Ok(items)
}

fn qualifiers_only(rest: &str) -> bool {
    let mut rest = rest.strip_prefix(' ').unwrap_or(rest);
    while !rest.is_empty() {
        let close = match rest.chars().next() {
            Some('(') => ')',
            Some('[') => ']',
            _ => return false,
        };
        let mut depth = 0usize;
        let mut end = None;
        for (index, c) in rest.char_indices() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = Some((index, c));
                        break;
                    }
                }
                _ => {}
            }
        }
        match end {
            Some((index, c)) if c == close => rest = &rest[index + 1..],
            _ => return false,
        }
    }
    true
}

fn scope_families(cell: &str) -> Result<Vec<&'static str>, String> {
    if cell == "none" {
        return Ok(Vec::new());
    }
    split_top_level(cell)?
        .into_iter()
        .map(|item| {
            let family = SCOPES
                .iter()
                .find(|family| {
                    item.strip_prefix(**family)
                        .is_some_and(|rest| rest.is_empty() || qualifiers_only(rest))
                })
                .ok_or_else(|| {
                    format!(
                        "scope {item:?} is not none or a family from permissions.md §2 ({}) with optional (…) or […] qualifiers",
                        SCOPES.join(", ")
                    )
                })?;
            Ok(*family)
        })
        .collect()
}

fn host(study: &str) -> &str {
    match study {
        "soundcraft-protools" => "soundcraft",
        "solidcraft-fusion" => "solidcraft",
        other => other,
    }
}

struct Seam {
    host: String,
    repo: String,
    rev: String,
    path: String,
    symbol: String,
}

fn table(path: &Path, header: &str) -> Result<Vec<Vec<String>>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err(format!("{}:1: expected header {header}", path.display()));
    }
    let width = header.split('\t').count();
    lines
        .enumerate()
        .map(|(index, row)| {
            let context = format!("{}:{}", path.display(), index + 2);
            let cells: Vec<String> = row.split('\t').map(str::to_owned).collect();
            if cells.len() != width {
                return Err(format!(
                    "{context}: expected {width} columns, got {}",
                    cells.len()
                ));
            }
            for (column, cell) in header.split('\t').zip(&cells) {
                check_cell(cell).map_err(|reason| format!("{context}: {column} {reason}"))?;
            }
            Ok(cells)
        })
        .collect()
}

fn is_name(token: &str) -> bool {
    let token = token.strip_prefix("missing:").unwrap_or(token);
    token.starts_with(|c: char| c.is_ascii_lowercase())
        && token
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.:-@".contains(c))
}

fn is_rev(rev: &str) -> bool {
    (12..=40).contains(&rev.len()) && rev.bytes().all(|b| b.is_ascii_hexdigit())
}

fn load_seams(dir: &Path) -> Result<BTreeMap<String, Seam>, String> {
    let path = dir.join("seams.tsv");
    let mut seams = BTreeMap::new();
    for (index, cells) in table(&path, SEAMS)?.into_iter().enumerate() {
        let context = format!("{}:{}", path.display(), index + 2);
        let [seam, host, repo, rev, file, symbol, _, _, size, _] = cells.as_slice() else {
            return Err(format!("{context}: malformed row"));
        };
        if !is_rev(rev) {
            return Err(format!(
                "{context}: rev {rev:?} is not a 12–40 digit hex revision"
            ));
        }
        if !SIZES.contains(&size.as_str()) {
            return Err(format!("{context}: size {size:?}, choose from S, M, L"));
        }
        if file.starts_with('/') || file.split('/').any(|part| part == "..") {
            return Err(format!(
                "{context}: path {file:?} must stay inside the repository"
            ));
        }
        let record = Seam {
            host: host.clone(),
            repo: repo.clone(),
            rev: rev.clone(),
            path: file.clone(),
            symbol: symbol.clone(),
        };
        if seams.insert(seam.clone(), record).is_some() {
            return Err(format!("{context}: repeated seam {seam}"));
        }
    }
    Ok(seams)
}

fn sample(root: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let mut studies: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in products::run(root, Some("--sample"))?.lines().skip(1) {
        let mut cells = row.split('\t');
        if let (Some(study), Some(id)) = (cells.next(), cells.next()) {
            studies
                .entry(study.to_owned())
                .or_default()
                .insert(id.to_owned());
        }
    }
    Ok(studies)
}

#[derive(Default)]
struct Tally {
    statuses: BTreeMap<&'static str, usize>,
    missing: usize,
    shapes: BTreeSet<(String, String)>,
    nulls: BTreeMap<String, usize>,
    converted: BTreeSet<String>,
}

impl Tally {
    fn repeated_nulls(&self) -> usize {
        self.nulls.values().filter(|n| **n > 1).sum()
    }
}

fn split_case<'a>(clause: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    clause
        .strip_prefix(prefix)
        .and_then(|case| case.split_once("=>"))
        .filter(|(input, output)| {
            !input.trim().is_empty() && !output.trim().is_empty() && !output.contains("=>")
        })
}

fn converted_null(acceptance: &str) -> Result<&str, &'static str> {
    let mut clauses = acceptance.split(';').map(str::trim);
    let null = clauses
        .next_back()
        .and_then(|clause| clause.strip_prefix("null:"))
        .map(str::trim)
        .filter(|outcome| !outcome.is_empty())
        .ok_or("converted acceptance must end with a nonempty null: outcome")?;
    let mut inputs = BTreeSet::new();
    let mut outputs = BTreeSet::new();
    let mut held = 0;
    for clause in clauses {
        if clause.starts_with("held:") {
            split_case(clause, "held:").ok_or(
                "converted acceptance needs held: <input drawn after freeze> => <property>",
            )?;
            held += 1;
            continue;
        }
        let (input, output) = split_case(clause, "case:")
            .ok_or("converted acceptance needs case: <input> => <expected output> for each case")?;
        if !inputs.insert(input.split_whitespace().collect::<Vec<_>>()) {
            return Err("converted acceptance repeats a case input");
        }
        outputs.insert(output.split_whitespace().collect::<Vec<_>>());
    }
    if inputs.len() < 2 {
        return Err("converted acceptance needs at least two case: clauses");
    }
    if outputs.len() < 2 {
        return Err("converted acceptance needs at least two distinct expected outputs");
    }
    if held == 0 {
        return Err("converted acceptance needs a held: case whose input is drawn after freeze");
    }
    Ok(null)
}

fn check_join(
    path: &Path,
    study: &str,
    expected: &BTreeSet<String>,
    seams: &BTreeMap<String, Seam>,
    defined: &BTreeSet<String>,
    offers: &BTreeMap<String, BTreeSet<&str>>,
    usage: &mut BTreeMap<String, usize>,
) -> Result<Tally, String> {
    let mut tally = Tally::default();
    let mut seen = BTreeSet::new();
    for (index, cells) in table(path, JOIN)?.into_iter().enumerate() {
        let context = format!("{}:{}", path.display(), index + 2);
        let [
            id,
            operations,
            scopes,
            _,
            links,
            compute,
            _,
            _,
            _,
            acceptance,
            status,
            evidence,
        ] = cells.as_slice()
        else {
            return Err(format!("{context}: malformed row"));
        };
        if !expected.contains(id) {
            return Err(format!("{context}: {id} is not in the {study} sample"));
        }
        if !seen.insert(id.clone()) {
            return Err(format!("{context}: repeated {id}"));
        }
        let (base_status, converted) = status
            .strip_suffix(CONVERTED)
            .map_or((status.as_str(), false), |base| (base, true));
        let status = STATUSES
            .iter()
            .find(|s| **s == base_status)
            .ok_or_else(|| {
                format!(
                    "{context}: status {status:?}, choose from {} (unblocked statuses may end in {CONVERTED})",
                    STATUSES.join(", ")
                )
            })?;
        if converted && *status == "blocked" {
            return Err(format!("{context}: blocked status cannot be converted"));
        }
        if converted {
            tally.converted.insert(id.clone());
        }
        if *status == "verified" && !evidence.starts_with("measured:") {
            return Err(format!(
                "{context}: verified needs evidence starting with measured:"
            ));
        }
        for token in operations.split(',').map(str::trim) {
            if !is_name(token) {
                return Err(format!(
                    "{context}: operation {token:?} is not a lower-case name"
                ));
            }
            match token.strip_prefix("missing:") {
                Some(_) => tally.missing += 1,
                None if !defined.contains(token) => {
                    return Err(format!(
                        "{context}: operation {token} is not defined in the SDK chapters; prefix it with missing:"
                    ));
                }
                None => {
                    if let Some(hosts) = offers.get(&extension_key(token))
                        && !hosts.contains(host_code(study))
                    {
                        return Err(format!(
                            "{context}: extension {token} is not offered on {} (kinds.md §3.2); prefix it with missing:",
                            host_code(study)
                        ));
                    }
                }
            }
        }
        let families = scope_families(scopes).map_err(|reason| format!("{context}: {reason}"))?;
        if let Some(family) = families.iter().find(|f| GUEST_OFFLINE.contains(f))
            && *status != "blocked"
        {
            return Err(format!(
                "{context}: scope {family} is unavailable to plugins, so status must be blocked"
            ));
        }
        for item in compute.split(',').map(str::trim) {
            if !COMPUTE.contains(&item) {
                return Err(format!(
                    "{context}: compute {item:?}, choose from {}",
                    COMPUTE.join(", ")
                ));
            }
        }
        if links != "none" {
            for seam in links.split(',').map(str::trim) {
                let record = seams
                    .get(seam)
                    .ok_or_else(|| format!("{context}: unknown seam {seam}"))?;
                if record.host != host(study) {
                    return Err(format!(
                        "{context}: seam {seam} belongs to {}, not {}",
                        record.host,
                        host(study)
                    ));
                }
                *usage.entry(seam.to_owned()).or_default() += 1;
            }
        }
        if *status != "blocked" {
            let null = if converted {
                converted_null(acceptance).map_err(|reason| format!("{context}: {reason}"))?
            } else {
                let (_, null) = acceptance.split_once("null:").ok_or_else(|| {
                    format!("{context}: acceptance needs a null: outcome naming what a do-nothing plugin leaves")
                })?;
                null
            };
            *tally.nulls.entry(null.trim().to_owned()).or_default() += 1;
        }
        tally.shapes.insert((operations.clone(), links.clone()));
        *tally.statuses.entry(status).or_default() += 1;
    }
    if let Some(id) = expected.difference(&seen).next() {
        return Err(format!(
            "{}: missing {id} and {} other sample rows",
            path.display(),
            expected.difference(&seen).count() - 1
        ));
    }
    if tally.repeated_nulls() > MAX_REPEATED_NULLS {
        return Err(format!(
            "{}: {} rows share a null: outcome with another row, allowed {MAX_REPEATED_NULLS}",
            path.display(),
            tally.repeated_nulls()
        ));
    }
    Ok(tally)
}

pub fn run(root: &Path, joins: Option<&str>) -> Result<String, String> {
    let dir = joins_dir(root, joins);
    let studies = sample(root)?;
    let seams = load_seams(&dir)?;
    let defined = defined_operations(root)?;
    let offers = extension_offers(root)?;
    let mut usage = BTreeMap::new();
    let mut output = vec![format!(
        "study\trows\t{}\tmissing_operations\tdistinct_shapes\trepeated_nulls",
        STATUSES.join("\t")
    )];
    let mut errors = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if path.extension().is_some_and(|e| e == "tsv")
            && stem != "seams"
            && !studies.contains_key(stem)
        {
            errors.push(format!("{}: unknown study", path.display()));
        }
    }
    for (study, expected) in &studies {
        let path = dir.join(format!("{study}.tsv"));
        if !path.exists() {
            output.push(format!("{study}\tpending"));
            continue;
        }
        match check_join(
            &path, study, expected, &seams, &defined, &offers, &mut usage,
        ) {
            Ok(tally) => {
                errors.extend(unnamed_converted(&dir, study, &tally.converted));
                let counts: Vec<String> = STATUSES
                    .iter()
                    .map(|s| tally.statuses.get(s).copied().unwrap_or(0).to_string())
                    .collect();
                output.push(format!(
                    "{study}\t{}\t{}\t{}\t{}\t{}",
                    expected.len(),
                    counts.join("\t"),
                    tally.missing,
                    tally.shapes.len(),
                    tally.repeated_nulls()
                ));
            }
            Err(error) => errors.push(error),
        }
    }
    if !errors.is_empty() {
        errors.sort();
        return Err(errors.join("\n"));
    }
    let mut ranked: Vec<_> = usage.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    output.push("seam\tcases".into());
    output.extend(
        ranked
            .into_iter()
            .map(|(seam, cases)| format!("{seam}\t{cases}")),
    );
    Ok(output.join("\n"))
}

fn joins_dir(root: &Path, joins: Option<&str>) -> PathBuf {
    joins.map_or_else(
        || root.join("system/plan/joins"),
        |d| Path::new(d).to_path_buf(),
    )
}

pub fn command(root: &Path, operands: &[&str]) -> Result<String, String> {
    match operands {
        [] => run(root, None),
        [dir] if *dir != "--gates" && *dir != "--hash" => run(root, Some(dir)),
        ["--gates", study, rest @ ..] if rest.len() <= 1 => {
            gates(root, study, rest.first().copied())
        }
        ["--hash", study, id, rest @ ..] if rest.len() <= 1 => {
            row_hash(root, study, id, rest.first().copied())
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn is_hash(hash: &str) -> bool {
    hash.len() == 16
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn gates_dir(joins: &Path) -> Result<PathBuf, String> {
    let absolute = std::path::absolute(joins).map_err(|e| format!("{}: {e}", joins.display()))?;
    match absolute.components().next_back() {
        Some(Component::Normal(_)) => absolute
            .parent()
            .map(|parent| parent.join("gates"))
            .ok_or_else(|| format!("{}: joins folder has no parent", joins.display())),
        _ => Err(format!(
            "{}: name the joins folder itself, not . or ..",
            joins.display()
        )),
    }
}

fn work_dir(gates: &Path) -> Result<PathBuf, String> {
    gates
        .parent()
        .map(|parent| parent.join("work"))
        .ok_or_else(|| format!("{}: gates folder has no parent", gates.display()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewRole {
    Correctness,
    Recomputation,
}

impl ReviewRole {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "correctness" => Some(Self::Correctness),
            "recomputation" => Some(Self::Recomputation),
            _ => None,
        }
    }
}

fn is_review_file_name(name: &str) -> bool {
    name.len() > ".md".len()
        && name.ends_with(".md")
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn review_roles<'a>(
    reviews: &'a str,
    problems: &mut Vec<String>,
) -> BTreeMap<String, (&'a str, ReviewRole)> {
    let mut roles: BTreeMap<String, (&'a str, ReviewRole)> = BTreeMap::new();
    for entry in reviews.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        let parsed = entry
            .split_once('=')
            .and_then(|(name, role)| Some((name.trim(), ReviewRole::parse(role.trim())?)));
        let Some((name, role)) = parsed else {
            problems.push(format!(
                "review entry {entry:?} needs a role: write <file>=correctness or <file>=recomputation"
            ));
            continue;
        };
        if !is_review_file_name(name) {
            problems.push(format!(
                "review {name} is not a file name in work/: use letters, digits, '-', '_' and '.', ending .md"
            ));
            continue;
        }
        match roles.get(&name.to_ascii_lowercase()) {
            None => {
                roles.insert(name.to_ascii_lowercase(), (name, role));
            }
            Some((first, _)) if *first != name => problems.push(format!(
                "review {name} names the same file as {first} on a case-insensitive file system"
            )),
            Some((_, first_role)) if *first_role != role => {
                problems.push(format!("review {name} is named twice with different roles"))
            }
            Some(_) => {}
        }
    }
    roles
}

fn review_problems(work: &Path, id: &str, hash: &str, reviews: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let roles = review_roles(reviews, &mut problems);
    if roles.len() < 2 {
        problems.push(format!(
            "gating row {id} needs at least two distinct reviews in work/"
        ));
    }
    if !roles.is_empty()
        && !roles
            .values()
            .any(|(_, role)| *role == ReviewRole::Correctness)
    {
        problems.push(format!(
            "gating row {id} needs at least one correctness review; recomputation reviews only check figures"
        ));
    }
    let prefix = format!("Verdict {id}:");
    let accepting = format!("{prefix} accept {hash}");
    for (name, _) in roles.into_values() {
        match fs::read_to_string(work.join(name)) {
            Err(error) => problems.push(format!("review {name}: {error}")),
            Ok(text) => {
                let verdicts: Vec<&str> = text
                    .lines()
                    .map(str::trim)
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
                match verdicts.as_slice() {
                    [line] if *line == accepting => {}
                    [_] | [] => problems.push(format!(
                        "review {name} does not accept {hash}: it needs exactly one line \"{accepting}\""
                    )),
                    _ => problems.push(format!(
                        "review {name} has {} \"{prefix}\" lines; write exactly one",
                        verdicts.len()
                    )),
                }
            }
        }
    }
    problems
}

fn study_path(dir: &Path, study: &str) -> Result<PathBuf, String> {
    let valid = study.starts_with(|c: char| c.is_ascii_lowercase())
        && study
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        return Err(format!("study {study:?} is not a lower-case study name"));
    }
    Ok(dir.join(format!("{study}.tsv")))
}

fn read_join(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn join_lines(path: &Path, text: &str) -> Result<BTreeMap<String, String>, String> {
    let columns = JOIN.split('\t').count();
    let mut lines = text.lines();
    if lines.next() != Some(JOIN) {
        return Err(format!("{}:1: expected header {JOIN}", path.display()));
    }
    let mut rows = BTreeMap::new();
    for (index, line) in lines.enumerate() {
        if line.split('\t').count() != columns {
            return Err(format!(
                "{}:{}: expected {columns} columns",
                path.display(),
                index + 2
            ));
        }
        let id = line.split('\t').next().unwrap_or_default();
        if rows.insert(id.to_owned(), line.to_owned()).is_some() {
            return Err(format!("{}:{}: repeated {id}", path.display(), index + 2));
        }
    }
    Ok(rows)
}

fn unnamed_converted(dir: &Path, study: &str, converted: &BTreeSet<String>) -> Vec<String> {
    if converted.is_empty() {
        return Vec::new();
    }
    let named: Result<BTreeSet<String>, String> = gates_dir(dir)
        .and_then(|gates| study_path(&gates, study))
        .and_then(|manifest| table(&manifest, GATE))
        .map(|rows| {
            rows.into_iter()
                .filter_map(|cells| cells.get(1).cloned())
                .collect()
        });
    match named {
        Err(error) => vec![format!(
            "{study}: converted rows need a gate manifest naming them: {error}"
        )],
        Ok(named) => converted
            .iter()
            .filter(|id| !named.contains(*id))
            .map(|id| format!("{study}: converted row {id} is not named in its gate manifest"))
            .collect(),
    }
}

fn row_hash(root: &Path, study: &str, id: &str, joins: Option<&str>) -> Result<String, String> {
    let path = study_path(&joins_dir(root, joins), study)?;
    join_lines(&path, &read_join(&path)?)?
        .get(id)
        .map(|line| fnv1a(line))
        .ok_or_else(|| format!("{}: no row {id}", path.display()))
}

fn gates(root: &Path, study: &str, joins: Option<&str>) -> Result<String, String> {
    let dir = joins_dir(root, joins);
    let join = study_path(&dir, study)?;
    let text = read_join(&join)?;
    let report = run(root, joins);
    if read_join(&join)? != text {
        return Err(format!("{}: changed during the check", join.display()));
    }
    let lines = join_lines(&join, &text)?;
    let gates_folder = gates_dir(&dir)?;
    let work = work_dir(&gates_folder)?;
    let manifest = study_path(&gates_folder, study)?;
    let rows = table(&manifest, GATE)?;
    if rows.is_empty() {
        return Err(format!("{}: no gate rows", manifest.display()));
    }
    let mut pairs = BTreeSet::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut errors = Vec::new();
    for (index, cells) in rows.into_iter().enumerate() {
        let context = format!("{}:{}", manifest.display(), index + 2);
        let [gate, id, hash, reviews] = cells.as_slice() else {
            return Err(format!("{context}: malformed row"));
        };
        if !pairs.insert((gate.clone(), id.clone())) {
            errors.push(format!("{context}: repeats gate {gate} row {id}"));
            continue;
        }
        *counts.entry(gate.clone()).or_default() += 1;
        let Some(line) = lines.get(id) else {
            errors.push(format!(
                "{context}: gating row {id} is not in {}",
                join.display()
            ));
            continue;
        };
        let status = line.split('\t').nth(10).unwrap_or_default();
        if !status.ends_with(CONVERTED) {
            errors.push(format!(
                "{context}: gating row {id} has status {status}, which does not end in {CONVERTED}"
            ));
        }
        if !is_hash(hash) {
            errors.push(format!(
                "{context}: hash {hash:?} is not 16 lower-case hex digits"
            ));
        } else if fnv1a(line) != *hash {
            errors.push(format!(
                "{context}: stale hash for {id}: the join row changed after review"
            ));
        } else {
            errors.extend(
                review_problems(&work, id, hash, reviews)
                    .into_iter()
                    .map(|problem| format!("{context}: {problem}")),
            );
        }
    }
    let report = match report {
        Ok(report) if errors.is_empty() => report,
        Ok(_) => return Err(errors.join("\n")),
        Err(error) => {
            errors.insert(0, error);
            return Err(errors.join("\n"));
        }
    };
    let mut output = vec![report, "gate\trows".to_owned()];
    output.extend(counts.into_iter().map(|(gate, n)| format!("{gate}\t{n}")));
    Ok(output.join("\n"))
}

pub fn verify(dir: &Path, workspace: &str) -> Result<String, String> {
    let seams = load_seams(dir)?;
    let mut failures = Vec::new();
    for (seam, record) in &seams {
        let repo = Path::new(workspace).join(&record.repo);
        let found = Command::new("git")
            .arg("--no-lazy-fetch")
            .arg("-C")
            .arg(&repo)
            .args([
                "grep",
                "-q",
                "-F",
                "-e",
                &record.symbol,
                &record.rev,
                "--",
                &record.path,
            ])
            .status()
            .map_err(|e| format!("git: {e}"))?;
        if !found.success() {
            failures.push(format!(
                "{seam}: {} not found in {}:{} at {}",
                record.symbol, record.repo, record.path, record.rev
            ));
        }
    }
    if failures.is_empty() {
        Ok(format!("seams\t{}\tverified", seams.len()))
    } else {
        Err(failures.join("\n"))
    }
}
