use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

type Plans = BTreeMap<String, String>;

fn insert(plans: &mut Plans, id: &str, fields: [&str; 5]) -> Result<(), String> {
    for field in fields {
        super::check_cell(field).map_err(|reason| format!("{id}: plan field {reason}"))?;
    }
    if plans.insert(id.into(), fields.join("\t")).is_some() {
        return Err(format!("duplicate plan for {id}"));
    }
    Ok(())
}

fn pair(plans: &mut Plans, prefix: &str, source: &str) -> Result<(), String> {
    let mut lines = source.lines();
    if lines.next() != Some("id\trequires\tdelivery\tfirst_slice\trefusal") {
        return Err(format!("{prefix}: invalid plan header"));
    }
    let mut negatives = BTreeSet::new();
    for (i, line) in lines.enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, needs, policy, first, refusal] = fields.as_slice() else {
            return Err(format!("{prefix}: invalid plan row {}", i + 2));
        };
        if *id != format!("{prefix}{:03}", i + 1) {
            return Err(format!("unexpected ID {id}"));
        }
        if !matches!(*policy, "local" | "host" | "partial" | "excluded") {
            return Err(format!("{id}: invalid delivery"));
        }
        let mut groups = BTreeSet::new();
        for item in needs.split(',') {
            if !matches!(
                item,
                "pixels"
                    | "graph"
                    | "time"
                    | "history"
                    | "mix"
                    | "transition"
                    | "geometry"
                    | "scene"
                    | "motion"
                    | "timeline"
                    | "audio"
                    | "compute"
                    | "codec"
                    | "panel"
                    | "canvas"
                    | "action"
                    | "events"
                    | "assets"
                    | "output"
                    | "text"
                    | "table"
                    | "owned"
                    | "exchange"
                    | "device"
                    | "live"
            ) || !groups.insert(item)
            {
                return Err(format!("{id}: invalid or repeated group {item}"));
            }
        }
        if groups.contains("live") && *policy == "local" {
            return Err(format!("{id}: live service cannot be local"));
        }
        if !negatives.insert(*refusal) {
            return Err(format!("{id}: repeated refusal"));
        }
        insert(plans, id, ["individual", needs, policy, first, refusal])?;
    }
    Ok(())
}

fn identifier(id: &str) -> Result<(&str, u8), String> {
    let bad = || format!("bad workflow ID {id}");
    let (prefix, index) = id.split_at_checked(2).ok_or_else(bad)?;
    if !prefix.bytes().all(|b| b.is_ascii_uppercase())
        || index.len() != 3
        || !index.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(bad());
    }
    let n = index.parse().map_err(|_| bad())?;
    if !(1..=super::ROWS as u8).contains(&n) {
        return Err(bad());
    }
    Ok((prefix, n))
}

fn groups(plans: &mut Plans, source: &str, studio: bool) -> Result<(), String> {
    let mut pending = BTreeMap::new();
    for line in source.lines() {
        let Some(body) = line.strip_prefix('|').and_then(|s| s.strip_suffix('|')) else {
            continue;
        };
        let columns: Vec<_> = body.split('|').map(str::trim).collect();
        let ids = columns[0];
        if !ids.as_bytes().get(2).is_some_and(u8::is_ascii_digit)
            || !ids.as_bytes()[..2].iter().all(u8::is_ascii_uppercase)
        {
            continue;
        }
        let fields = match (studio, columns.as_slice()) {
            (true, [_, name, deps, first, negative]) => [*name, *deps, "group", *first, *negative],
            (false, [_, work, check]) => [ids, "documents.md", "group", *work, *check],
            _ => return Err(format!("invalid work table row {ids}")),
        };
        if studio {
            let (key, _) = fields[0]
                .split_once(" · ")
                .ok_or_else(|| format!("missing package ID for {ids}"))?;
            if pending.insert(key, fields[1]).is_some() {
                return Err(format!("duplicate package {key}"));
            }
        }
        for range in ids.split(',').map(str::trim) {
            let (from, to) = range.split_once('–').unwrap_or((range, range));
            let (p, start) = identifier(from)?;
            let (q, end) = identifier(to)?;
            if p != q || start > end || matches!(p, "EC" | "FC") {
                return Err(format!("invalid group {range}"));
            }
            for n in start..=end {
                insert(plans, &format!("{p}{n:03}"), fields)?;
            }
        }
    }
    let mut resolved = BTreeSet::from(["Pair", "Interaction", "Text", "Worker", "Compute"]);
    while !pending.is_empty() {
        let before = pending.len();
        pending.retain(|key, dependencies| {
            if dependencies
                .split(',')
                .all(|id| resolved.contains(id.trim()))
            {
                resolved.insert(*key);
                false
            } else {
                true
            }
        });
        if pending.len() == before {
            return Err(format!("unknown or circular dependencies: {pending:?}"));
        }
    }
    Ok(())
}

pub fn load(dir: &Path) -> Result<Plans, String> {
    let read = |name: &str| fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let mut plans = Plans::new();
    pair(&mut plans, "EC", &read("ec.tsv")?)?;
    pair(&mut plans, "FC", &read("fc.tsv")?)?;
    groups(&mut plans, &read("studio.md")?, true)?;
    groups(&mut plans, &read("documents.md")?, false)?;
    Ok(plans)
}

pub fn is_id(query: &str) -> bool {
    identifier(&query.to_ascii_uppercase()).is_ok()
}
