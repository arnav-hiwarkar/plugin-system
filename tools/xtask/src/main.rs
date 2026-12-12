use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};
use xtask::STUDIES;

const HEADER: &str = "id\tname\tkind\tfamily\tworkflow\tneeds\taccess\tsource";
const KINDS: &[&str] = &[
    "plugin",
    "suite",
    "module",
    "script",
    "integration",
    "asset",
    "adjacent",
    "builtin",
];
const FAMILIES: &[&str] = &[
    "action",
    "panel",
    "tool",
    "observer",
    "raster",
    "timeline",
    "audio",
    "vector",
    "text",
    "graph",
    "brush",
    "scene",
    "codec",
    "data",
    "automation",
];
const ROWS: usize = 100;

fn valid_source(source: &str) -> bool {
    let Some(rest) = source.strip_prefix("https://") else {
        return false;
    };
    if rest.contains(char::is_whitespace)
        || rest.contains(['\\', '"', '<', '>', '`', '{', '}', '|', '^'])
        || rest.split('%').skip(1).any(|part| {
            !part
                .as_bytes()
                .get(..2)
                .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
        })
    {
        return false;
    }
    let Some(authority) = rest.split(['/', '?', '#']).next() else {
        return false;
    };
    let host = match authority.split_once(':') {
        Some((host, port))
            if port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok() =>
        {
            host
        }
        Some(_) => return false,
        None => authority,
    };
    host.len() <= 253
        && host.contains('.')
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

#[derive(Default)]
struct Inventory {
    sources: BTreeSet<String>,
    kinds: BTreeMap<String, usize>,
    families: BTreeMap<String, usize>,
    output: Vec<String>,
}

impl Inventory {
    fn add_app(
        &mut self,
        app: &str,
        prefix: &str,
        tsv: &str,
        query: Option<&str>,
    ) -> Result<(), String> {
        let mut lines = tsv.lines();
        if lines.next() != Some(HEADER) {
            return Err(format!("1: expected header {HEADER}"));
        }
        let mut names = BTreeMap::new();
        let mut sources = BTreeSet::new();
        for (index, row) in lines.enumerate() {
            let line = index + 2;
            let cells: Vec<_> = row.split('\t').collect();
            let [id, name, kind, family, _, _, _, source] = cells.as_slice() else {
                return Err(format!("{line}: expected 8 columns, got {}", cells.len()));
            };
            for (column, cell) in HEADER.split('\t').zip(&cells) {
                if cell.trim().is_empty() || cell.contains(char::is_control) {
                    return Err(format!(
                        "{line}: {column} is empty or contains control characters"
                    ));
                }
                if cell
                    .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
                    .starts_with(['=', '+', '-', '@'])
                {
                    return Err(format!(
                        "{line}: {column} starts with a spreadsheet formula marker"
                    ));
                }
            }
            let expected = format!("{prefix}{:03}", index + 1);
            if *id != expected {
                return Err(format!("{line}: expected id {expected}, got {id}"));
            }
            if let Some(first) = names.insert(name.trim().to_lowercase(), line) {
                return Err(format!("{line}: duplicate name {name:?} from line {first}"));
            }
            for (column, value, allowed) in [("kind", kind, KINDS), ("family", family, FAMILIES)] {
                if !allowed.contains(value) {
                    return Err(format!(
                        "{line}: invalid {column} {value:?}, choose from {}",
                        allowed.join(", ")
                    ));
                }
            }
            if !valid_source(source) {
                return Err(format!(
                    "{line}: expected a single HTTPS source URL, got {source:?}"
                ));
            }
            sources.insert(*source);
            *self.kinds.entry((*kind).to_owned()).or_default() += 1;
            *self.families.entry((*family).to_owned()).or_default() += 1;
            if query.is_some_and(|q| app.contains(q) || row.to_lowercase().contains(q)) {
                self.output.push(format!("{app}\t{row}"));
            }
        }
        if names.len() != ROWS {
            return Err(format!(" expected {ROWS} rows, got {}", names.len()));
        }
        if query.is_none() {
            self.output
                .push(format!("{app}\t{ROWS}\t{}", sources.len()));
        }
        self.sources.extend(sources.into_iter().map(str::to_owned));
        Ok(())
    }
}

fn inventory(dir: &Path, query: Option<&str>) -> Result<String, String> {
    let mut stats = Inventory::default();
    let mut errors = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|ext| ext == "tsv")
            && !STUDIES
                .iter()
                .any(|(app, _)| path.file_stem() == Some(app.as_ref()))
        {
            errors.push(format!("{}: unknown app", path.display()));
        }
    }
    let query = query.map(str::to_lowercase);
    stats.output.push(if query.is_some() {
        format!("study\t{HEADER}")
    } else {
        "study\trows\tunique_sources".into()
    });
    for &(app, prefix) in STUDIES {
        let report = dir.join(format!("{app}.md"));
        match fs::read_to_string(&report) {
            Ok(text) if text.trim().is_empty() => {
                errors.push(format!("{}: empty report", report.display()))
            }
            Err(e) => errors.push(format!("{}: {e}", report.display())),
            _ => {}
        }
        let path = dir.join(format!("{app}.tsv"));
        match fs::read_to_string(&path) {
            Ok(text) => {
                if let Err(e) = stats.add_app(app, prefix, &text, query.as_deref()) {
                    errors.push(format!("{}:{e}", path.display()));
                }
            }
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    if !errors.is_empty() {
        errors.sort();
        return Err(errors.join("\n"));
    }
    if query.is_none() {
        stats.output.push(format!(
            "total\t{}\t{}",
            STUDIES.len() * ROWS,
            stats.sources.len()
        ));
        for (label, counts) in [("kind", stats.kinds), ("family", stats.families)] {
            for (key, count) in counts {
                stats.output.push(format!("{label}\t{key}\t{count}"));
            }
        }
    }
    Ok(stats.output.join("\n"))
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [command, dir, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if command != "inventory" || rest.len() > 1 {
        return Err(USAGE.into());
    }
    let query = rest
        .first()
        .map(|s| s.to_str().ok_or("search text must be UTF-8"))
        .transpose()?;
    let output = inventory(Path::new(dir), query)?;
    writeln!(io::stdout().lock(), "{output}").map_err(|e| e.to_string())
}

const USAGE: &str = "usage: xtask inventory <apps-directory> [search-text]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::FAILURE
        }
    }
}
