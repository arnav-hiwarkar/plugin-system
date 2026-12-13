use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const PRODUCTS: &str =
    "id\tname\ttype\tworkflow\tverdict\troute\tchange\taccess\tproof\tsource\tevidence";
const EFFECTS: &str =
    "id\tname\tgroup\tinputs\tmocha\troute\teffectcraft\tfilmcraft\tmethod\tproof\tsource";
const MANUAL: &str = "https://borisfx.com/documentation/sapphire/ae/";
const ROUTES: &[&str] = &[
    "aperture", "asset", "builder", "curve", "cutsort", "cuttime", "designer", "field", "global",
    "graph", "history", "map", "mix", "plane", "probe", "scan", "stroke", "time", "track", "wipe",
];

fn matches(query: &str, id: &str, row: &str) -> bool {
    if let Some(("ae" | "pr" | "sp", digits)) = query.split_at_checked(2)
        && digits.len() == 3
        && digits.bytes().all(|b| b.is_ascii_digit())
    {
        id.eq_ignore_ascii_case(query)
    } else {
        row.to_lowercase().contains(query)
    }
}

fn table(
    prefix: &str,
    text: &str,
    query: Option<&str>,
    output: &mut Vec<String>,
) -> Result<(), String> {
    let effects = prefix == "SP";
    let (header, limit) = if effects {
        (EFFECTS, 298)
    } else {
        (PRODUCTS, 100)
    };
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err(format!("1: expected header {header}"));
    }

    let mut names = BTreeSet::new();
    let mut proofs = BTreeSet::new();
    let mut sources = BTreeSet::new();
    let mut counts = BTreeMap::new();
    let mut show_header = effects || output.is_empty();
    for (i, row) in lines.enumerate() {
        let line = i + 2;
        let cells: Vec<_> = row.split('\t').collect();
        let [id, name, _, _, _, _, ec, fc, _, _, _] = cells.as_slice() else {
            return Err(format!("{line}: expected 11 columns, got {}", cells.len()));
        };
        let expected = format!("{prefix}{:03}", i + 1);
        if *id != expected {
            return Err(format!("{line}: expected id {expected}"));
        }
        if !names.insert(name.trim().to_lowercase()) {
            return Err(format!("{line}: duplicate name {name:?}"));
        }
        for (column, cell) in header.split('\t').zip(cells.iter().copied()) {
            super::check_cell(cell).map_err(|reason| format!("{line}: {column} {reason}"))?;
            let valid = match column {
                "type" => matches!(
                    cell,
                    "plugin" | "suite" | "panel" | "script" | "integration"
                ),
                "verdict" => matches!(cell, "full" | "partial" | "blocked"),
                "evidence" => matches!(cell, "opened" | "excerpt" | "prior" | "lead"),
                "route" if effects => ROUTES.contains(&cell),
                "mocha" => matches!(cell, "listed" | "unlisted"),
                "effectcraft" => matches!(cell, "core" | "gap"),
                "filmcraft" => matches!(cell, "core" | "gap" | "binding"),
                "proof" => {
                    if !proofs.insert(cell.trim().to_lowercase()) {
                        return Err(format!("{line}: duplicate proof"));
                    }
                    true
                }
                "source" if effects => {
                    let slug = name.to_ascii_lowercase().replace(':', "");
                    !slug.is_empty()
                        && slug.bytes().all(|b| b.is_ascii_alphanumeric())
                        && super::valid_source(cell)
                        && sources.insert(cell)
                        && cell == format!("{MANUAL}{slug}/")
                }
                "source" => super::valid_source(cell),
                _ => true,
            };
            if !valid {
                return Err(format!("{line}: invalid {column} {cell:?}"));
            }
            if matches!(column, "verdict" | "evidence" | "effectcraft" | "filmcraft") {
                *counts.entry(format!("{column}\t{cell}")).or_insert(0) += 1;
            }
        }
        if effects {
            *counts.entry(format!("joint\t{ec}/{fc}")).or_insert(0) += 1;
        }
        if query.is_some_and(|q| matches(q, id, row)) {
            if show_header {
                output.push(header.to_owned());
                show_header = false;
            }
            output.push(row.to_owned());
        }
    }
    if names.len() != limit {
        return Err(format!(" expected {limit} rows, got {}", names.len()));
    }
    if !effects
        && names
            .iter()
            .filter(|name| name.split_whitespace().any(|w| w == "sapphire"))
            .count()
            != 1
    {
        return Err(" expected exactly one Sapphire product".into());
    }
    if query.is_none() {
        output.extend(
            counts
                .into_iter()
                .map(|(key, n)| format!("{prefix}\t{key}\t{n}")),
        );
    }
    Ok(())
}

pub fn run(dir: &Path, query: Option<&str>) -> Result<String, String> {
    let query = query.map(str::to_lowercase);
    let mut output = Vec::new();
    if query.is_none() {
        output.push("study\tfield\tvalue\tcount".to_owned());
    }
    for (file, prefix) in [("ae.tsv", "AE"), ("pr.tsv", "PR"), ("sapphire.tsv", "SP")] {
        let path = dir.join(file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        table(prefix, &text, query.as_deref(), &mut output)
            .map_err(|e| format!("{}:{e}", path.display()))?;
    }
    Ok(output.join("\n"))
}
