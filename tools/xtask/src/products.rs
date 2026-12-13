use super::{FAMILIES, ROWS, STUDIES, check_cell, inventory, valid_source, video};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const ADDITIONS: &str = "id\tname\tkind\tfamily\tworkflow\tneeds\taccess\tsource\tevidence";
const EXCLUSIONS: &str = "id\treason\tsource";
const CORRECTIONS: &str = "id\tfield\tcurrent\tproposed\tsource";
const CORRECTABLE: &[(&str, usize)] = &[("name", 1), ("kind", 2), ("source", 7)];
const FUSION: (&str, &str) = ("solidcraft-fusion", "FU");
const PRODUCTS: &[&str] = &["plugin", "suite", "script", "integration"];

fn studies() -> impl Iterator<Item = (&'static str, &'static str)> {
    STUDIES.iter().copied().chain([FUSION])
}

fn records<const N: usize>(
    dir: &Path,
    file: &str,
    header: &str,
) -> Result<Vec<[String; N]>, String> {
    let path = dir.join(file);
    let contents = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = contents.lines();
    if lines.next() != Some(header) {
        return Err(format!("{file}: expected {header}"));
    }
    lines
        .enumerate()
        .map(|(index, row)| {
            let context = format!("{file}:{}", index + 2);
            let cells: [String; N] = row
                .split('\t')
                .map(str::to_owned)
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| format!("{context}: expected {N} columns"))?;
            for (key, cell) in header.split('\t').zip(&cells) {
                check_cell(cell).map_err(|e| format!("{context}: {key} {e}"))?;
                if key == "source" && !valid_source(cell) {
                    return Err(format!("{context}: invalid source"));
                }
            }
            Ok(cells)
        })
        .collect()
}

struct Product {
    study: &'static str,
    fields: [String; 9],
}

fn source(study: &str) -> Option<&'static str> {
    match study {
        "effectcraft" => Some("AE"),
        "filmcraft" => Some("PR"),
        _ => None,
    }
}

fn baseline(root: &Path) -> Result<Vec<Product>, String> {
    let apps = inventory(&root.join("redesign/apps"), Some(""), None)?;
    let video_dir = root.join("system/video");
    video::needs(&video_dir, None)?;
    let videos = video::run(&video_dir, Some(""))?;
    let mut products = Vec::new();
    for &(study, prefix) in STUDIES {
        if let Some(code) = source(study) {
            for row in videos.lines().filter(|row| row.starts_with(code)) {
                let cells: Vec<_> = row.split('\t').collect();
                let [
                    id,
                    name,
                    kind,
                    workflow,
                    _,
                    route,
                    change,
                    access,
                    _,
                    url,
                    evidence,
                ] = cells.as_slice()
                else {
                    return Err(format!("invalid video record for {study}"));
                };
                let needs = format!("{route}. {change}");
                products.push(Product {
                    study,
                    fields: [
                        *id, *name, *kind, "video", *workflow, &needs, *access, *url, *evidence,
                    ]
                    .map(str::to_owned),
                });
            }
        } else {
            for row in apps
                .lines()
                .filter(|row| row.split_once('\t').is_some_and(|(app, _)| app == study))
            {
                let cells: Vec<_> = row.split('\t').collect();
                let [_, id, name, kind, family, workflow, needs, access, url] = cells.as_slice()
                else {
                    return Err(format!("invalid inventory record for {study}"));
                };
                let study = if prefix == "SO" && *id <= "SO030" {
                    FUSION.0
                } else {
                    study
                };
                let kind = if prefix == "CA"
                    && url.starts_with("https://marketplace.visualstudio.com/items?itemName=")
                {
                    "reference"
                } else if PRODUCTS.contains(kind) {
                    kind
                } else {
                    continue;
                };
                products.push(Product {
                    study,
                    fields: [
                        *id, *name, kind, *family, *workflow, *needs, *access, *url, "prior",
                    ]
                    .map(str::to_owned),
                });
            }
        }
    }
    Ok(products)
}

fn correct(dir: &Path, items: &mut [Product]) -> Result<(), String> {
    let mut corrected = BTreeSet::new();
    for [id, field, current, proposed, _] in records::<5>(dir, "corrections.tsv", CORRECTIONS)? {
        let column = CORRECTABLE
            .iter()
            .find(|(name, _)| *name == field)
            .map(|(_, column)| *column)
            .ok_or_else(|| {
                format!("correction {id}: field {field}, choose from name, kind, source")
            })?;
        if !corrected.insert((id.clone(), column)) {
            return Err(format!("repeated correction {id} {field}"));
        }
        let item = items
            .iter_mut()
            .find(|item| item.fields[0] == id)
            .ok_or_else(|| format!("unknown correction {id}"))?;
        if item.fields[column] != current {
            return Err(format!(
                "stale correction {id} {field}: the table has {:?}",
                item.fields[column]
            ));
        }
        let valid = match field.as_str() {
            "kind" => PRODUCTS.contains(&proposed.as_str()) || proposed == "panel",
            "source" => valid_source(&proposed),
            _ => !proposed.is_empty(),
        };
        if !valid || proposed == current {
            return Err(format!(
                "correction {id} {field}: invalid or unchanged {proposed:?}"
            ));
        }
        item.fields[column] = proposed;
    }
    Ok(())
}

fn load(root: &Path) -> Result<Vec<Product>, String> {
    let dir = root.join("system/products");
    let mut items = baseline(root)?;
    let mut starts = BTreeMap::new();
    for (study, prefix) in studies() {
        starts.insert(source(study).unwrap_or(prefix), (study, ROWS + 1));
    }
    starts.insert("MN", ("materialcraft", 101));
    starts.insert("TG", ("texturecraft", 101));
    for fields in records::<9>(&dir, "additions.tsv", ADDITIONS)? {
        let [id, _, kind, family, _, _, _, _, evidence] = &fields;
        let (code, _) = id
            .split_at_checked(2)
            .ok_or_else(|| format!("invalid ID {id}"))?;
        let (study, next) = starts
            .get_mut(code)
            .ok_or_else(|| format!("unknown study {code}"))?;
        let valid_kind = if matches!(code, "MN" | "TG") {
            kind == "graph"
        } else {
            PRODUCTS.contains(&kind.as_str())
        };
        if id != &format!("{code}{next:03}")
            || !valid_kind
            || !FAMILIES.contains(&family.as_str())
            || !matches!(evidence.as_str(), "opened" | "excerpt")
        {
            return Err(format!(
                "invalid addition {id}, expected {code}{next:03}, valid kind, family and evidence"
            ));
        }
        *next += 1;
        let reference = code == "CA";
        let mut fields = fields;
        if reference {
            fields[2] = "reference".into();
        }
        items.push(Product { study, fields });
    }
    let mut exclusions = BTreeSet::new();
    for [id, _, _] in records::<3>(&dir, "exclusions.tsv", EXCLUSIONS)? {
        if !exclusions.insert(id.clone()) {
            return Err(format!("repeated exclusion {id}"));
        }
    }
    items.retain(|item| !exclusions.remove(&item.fields[0]));
    if let Some(id) = exclusions.first() {
        return Err(format!("unknown exclusion {id}"));
    }
    correct(&dir, &mut items)?;
    let mut names = BTreeMap::new();
    for Product { study, fields } in &items {
        let [id, name, ..] = fields;
        let key = name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if let Some(other) = names.insert((study, key), id) {
            return Err(format!("duplicate product names for {other} and {id}"));
        }
    }
    items.sort_by(|a, b| (a.study, &a.fields[0]).cmp(&(b.study, &b.fields[0])));
    Ok(items)
}

pub fn run(root: &Path, query: Option<&str>) -> Result<String, String> {
    let items = load(root)?;
    let dir = root.join("system/products");
    let index: BTreeMap<_, _> = items
        .iter()
        .map(|item| (item.fields[0].as_str(), item.study))
        .collect();
    let mut questions = BTreeSet::new();
    for [id, _, _] in records::<3>(&dir, "questions.tsv", EXCLUSIONS)? {
        if !index.contains_key(id.as_str()) || !questions.insert(id.clone()) {
            return Err(format!("unknown or repeated question {id}"));
        }
    }
    let mut reserves = BTreeSet::new();
    for [study, ids, _] in records::<3>(&dir, "reserves.tsv", "study\tids\treason")? {
        for id in ids.split_whitespace() {
            if index.get(id).copied() != Some(study.as_str()) || !reserves.insert(id.to_owned()) {
                return Err(format!("wrong study or repeated reserve {study} {id}"));
            }
        }
    }
    let mut output = Vec::new();
    for (study, _) in studies() {
        let group: Vec<_> = items.iter().filter(|item| item.study == study).collect();
        let sample: Vec<_> = group
            .iter()
            .filter(|item| !reserves.contains(&item.fields[0]))
            .collect();
        let total = sample.len();
        if total != group.len().min(ROWS) {
            return Err(format!(
                "{study}: select up to {ROWS} from {} candidates, got {total}",
                group.len()
            ));
        }
        let count = |column: usize, value: &str| {
            sample
                .iter()
                .filter(|item| item.fields[column] == value)
                .count()
        };
        let graph = count(2, "graph");
        let prior = count(8, "prior");
        let opened = count(8, "opened");
        let excerpt = count(8, "excerpt");
        if opened + excerpt + prior != total {
            return Err(format!("{study}: unclassified evidence"));
        }
        let open = sample
            .iter()
            .filter(|item| questions.contains(&item.fields[0]))
            .count();
        output.push(format!(
            "{study}\t{total}\t{}\t{graph}\t{}\t{}\t{open}\t{opened}\t{excerpt}\t{prior}",
            total - graph,
            group.len() - total,
            ROWS - total
        ));
    }
    if let Some(query) = query {
        output.clear();
        let q = query.to_lowercase();
        let exact_study = studies().any(|(study, _)| study == q);
        let exact_id = q.split_at_checked(2).is_some_and(|(prefix, number)| {
            prefix.bytes().all(|b| b.is_ascii_lowercase())
                && number.len() == 3
                && number.bytes().all(|b| b.is_ascii_digit())
        });
        output.push(format!("study\t{ADDITIONS}\tselection\tquestion"));
        for Product { study, fields } in items {
            let reserve = reserves.contains(&fields[0]);
            let selected = if q == "--sample" {
                !reserve
            } else if exact_study {
                study == q
            } else if exact_id {
                fields[0].eq_ignore_ascii_case(&q)
            } else {
                fields.iter().any(|field| field.to_lowercase().contains(&q))
            };
            if selected {
                let tier = if reserve { "reserve" } else { "sample" };
                let pending = questions.contains(&fields[0]);
                output.push(format!("{study}\t{}\t{tier}\t{pending}", fields.join("\t")));
            }
        }
        if output.len() == 1 {
            return Err(format!("no selected product matches {query}"));
        }
    } else {
        output.insert(
            0,
            "study\tsample\ttools\tgraphs\treserve\tshortfall\tquestions\topened\texcerpt\tprior"
                .into(),
        );
    }
    Ok(output.join("\n"))
}
