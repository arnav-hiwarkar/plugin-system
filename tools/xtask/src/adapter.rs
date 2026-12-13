use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub const DEFAULT_LIMIT: usize = 2_500;
const ADAPTER_DIR: &str = "crates/plugin-adapter";
const HOOKS_HEADER: &str = "path\tstart\tend";

type Sources = BTreeMap<PathBuf, String>;
type Tokens<'a> = [(Token<'a>, usize)];

pub fn run(dirs: &[OsString]) -> Result<String, String> {
    let mut tree = Tree::default();
    for dir in dirs {
        let root = canonical(Path::new(dir))?;
        tree.collect(&root, &|dir| test_dir(dir))?;
    }
    let mut rows = vec!["path\tlines".to_owned()];
    let mut total = 0;
    for (path, source) in &tree.rust {
        let name = path
            .to_str()
            .filter(|name| !name.contains(['\t', '\n', '\r']))
            .ok_or_else(|| format!("path cannot be written as TSV: {path:?}"))?;
        let lines = count_lines(source);
        total += lines;
        rows.push(format!("{name}\t{lines}"));
    }
    rows.push(format!("total\t{total}"));
    Ok(rows.join("\n"))
}

pub fn budget(app_root: &Path, limit: usize) -> Result<String, String> {
    let root = canonical(app_root)?;
    let adapter_dir = canonical(&root.join(ADAPTER_DIR))?;
    let src = canonical(&adapter_dir.join("src"))?;
    let mut adapter = Tree::default();
    adapter.collect(&src, &|dir| test_dir(relative(&root, dir)))?;
    let mut app = Tree::default();
    app.collect(&root, &|dir| {
        dir == adapter_dir || {
            let parts = relative(&root, dir);
            test_dir(parts)
                || parts.iter().any(|part| {
                    part == "target" || part.to_str().is_some_and(|p| p.starts_with('.'))
                })
        }
    })?;

    let mut errors = Vec::new();
    let cargo_path = adapter_dir.join("Cargo.toml");
    let cargo =
        fs::read_to_string(&cargo_path).map_err(|e| format!("{}: {e}", cargo_path.display()))?;
    let crates = adapter_crates(
        &cargo,
        &label(&root, &cargo_path),
        &app.manifests,
        &mut errors,
    )?;
    for (path, source) in &adapter.rust {
        hidden_wiring(
            &label(&root, path),
            path,
            source,
            &adapter.rust,
            &mut errors,
        );
    }
    let formal = adapter
        .rust
        .values()
        .map(|source| count_lines(source))
        .sum();

    let hooks_path = adapter_dir.join("hooks.tsv");
    let ranges = match fs::read_to_string(&hooks_path) {
        Ok(text) => HookRange::parse_manifest(&text)
            .map_err(|e| format!("{}:{e}", label(&root, &hooks_path)))?,
        Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", hooks_path.display())),
    };
    let files = app
        .rust
        .iter()
        .map(|(path, source)| Ok(HookFile::scan(slash_path(&root, path)?, source)))
        .collect::<Result<Vec<_>, String>>()?;
    let seeds = crates.iter().map(String::as_str).collect();
    let references = references(&files, &seeds, &mut errors);
    let hooks = classify(&files, &references, ranges, &mut errors);

    if !errors.is_empty() {
        errors.sort();
        errors.dedup();
        return Err(errors.join("\n"));
    }
    Budget {
        formal,
        hooks,
        limit,
    }
    .verdict()
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn relative<'a>(root: &Path, path: &'a Path) -> &'a Path {
    path.strip_prefix(root).unwrap_or(path)
}

fn label(root: &Path, path: &Path) -> String {
    relative(root, path).display().to_string()
}

fn slash_path(root: &Path, path: &Path) -> Result<String, String> {
    relative(root, path)
        .iter()
        .map(|part| part.to_str().filter(|p| !p.contains(['\t', '\n', '\r'])))
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
        .ok_or_else(|| format!("path cannot be written as TSV: {path:?}"))
}

fn test_dir(parts: &Path) -> bool {
    parts
        .iter()
        .any(|part| part == "tests" || part == "examples")
}

#[derive(Default)]
struct Tree {
    visited: BTreeSet<PathBuf>,
    rust: Sources,
    manifests: Sources,
}

impl Tree {
    fn collect(&mut self, dir: &Path, skip: &dyn Fn(&Path) -> bool) -> Result<(), String> {
        if skip(dir) || !self.visited.insert(dir.to_owned()) {
            return Ok(());
        }
        let dir_error = |e: std::io::Error| format!("{}: {e}", dir.display());
        for entry in fs::read_dir(dir).map_err(dir_error)? {
            let entry = entry.map_err(dir_error)?;
            let path = entry.path();
            let file_error = |e: std::io::Error| format!("{}: {e}", path.display());
            let kind = entry.file_type().map_err(file_error)?;
            let rust = path.extension().is_some_and(|ext| ext == "rs");
            if kind.is_dir() {
                self.collect(&path, skip)?;
            } else if kind.is_symlink() {
                if fs::metadata(&path).is_ok_and(|target| target.is_dir() || rust) {
                    return Err(format!(
                        "{}: a symlinked source is not counted; use a real file",
                        path.display()
                    ));
                }
            } else if kind.is_file() && entry.file_name() == "Cargo.toml" {
                let text = fs::read_to_string(&path).map_err(file_error)?;
                self.manifests.insert(path, text);
            } else if kind.is_file() && rust && entry.file_name() != "tests.rs" {
                let source = fs::read_to_string(&path).map_err(file_error)?;
                if !source.contains("@generated") {
                    self.rust.insert(path, source);
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct HookRange {
    path: String,
    start: usize,
    end: usize,
}

impl HookRange {
    fn parse_manifest(text: &str) -> Result<Vec<Self>, String> {
        let mut lines = text.lines();
        if lines.next() != Some(HOOKS_HEADER) {
            return Err(format!("1: expected header {HOOKS_HEADER}"));
        }
        let mut ranges = lines
            .enumerate()
            .map(|(index, row)| Self::parse(row).map_err(|e| format!("{}: {e}", index + 2)))
            .collect::<Result<Vec<_>, _>>()?;
        ranges.sort();
        for pair in ranges.windows(2) {
            if let [first, second] = pair
                && first.path == second.path
                && second.start <= first.end
            {
                return Err(format!(
                    " hook ranges {first} and {second} overlap, which double counts lines"
                ));
            }
        }
        Ok(ranges)
    }

    fn parse(row: &str) -> Result<Self, String> {
        let [path, start, end] = row.split('\t').collect::<Vec<_>>()[..] else {
            return Err("expected 3 columns: path, start, end".into());
        };
        if path.is_empty()
            || !Path::new(path)
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(format!("path {path:?} must be relative to the app root"));
        }
        let line = |cell: &str| {
            cell.parse::<usize>()
                .ok()
                .filter(|&n| n > 0)
                .ok_or_else(|| format!("{cell:?} is not a line number"))
        };
        let (start, end) = (line(start)?, line(end)?);
        if start > end {
            return Err(format!("start {start} is after end {end}"));
        }
        Ok(Self {
            path: path.to_owned(),
            start,
            end,
        })
    }

    fn contains(&self, path: &str, line: usize) -> bool {
        self.path == path && (self.start..=self.end).contains(&line)
    }
}

impl std::fmt::Display for HookRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}-{}", self.path, self.start, self.end)
    }
}

struct Hook {
    range: HookRange,
    lines: usize,
}

struct Budget {
    formal: usize,
    hooks: Vec<Hook>,
    limit: usize,
}

impl Budget {
    fn hook_lines(&self) -> usize {
        self.hooks.iter().map(|hook| hook.lines).sum()
    }

    fn conservative(&self) -> usize {
        self.formal + self.hook_lines()
    }

    fn report(&self) -> String {
        let mut rows = vec![
            format!("formal\t{}", self.formal),
            format!("hooks\t{}", self.hook_lines()),
        ];
        rows.extend(
            self.hooks
                .iter()
                .map(|hook| format!("hook\t{}\t{}", hook.range, hook.lines)),
        );
        rows.push(format!("conservative\t{}", self.conservative()));
        rows.push(format!("limit\t{}", self.limit));
        rows.join("\n")
    }

    fn verdict(self) -> Result<String, String> {
        let report = self.report();
        if self.formal > self.limit || self.conservative() > self.limit {
            return Err(format!(
                "{report}\nover budget: formal {} and conservative {} must both fit in {}",
                self.formal,
                self.conservative(),
                self.limit
            ));
        }
        Ok(report)
    }
}

struct TomlEntry<'a> {
    line: usize,
    section: &'a str,
    key: &'a str,
    value: &'a str,
}

fn toml_entries(text: &str) -> Vec<TomlEntry<'_>> {
    let mut section = "";
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with('[') {
            let header = line.split_once('#').map_or(line, |(header, _)| header);
            section = header.trim().trim_matches(['[', ']']).trim();
        } else if !line.starts_with('#')
            && let Some((key, value)) = line.split_once('=')
        {
            entries.push(TomlEntry {
                line: index + 1,
                section,
                key: key.trim().trim_matches(['"', '\'']),
                value: value.trim(),
            });
        }
    }
    entries
}

fn toml_string(value: &str) -> Option<&str> {
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    value.get(1..)?.split_once(quote).map(|(text, _)| text)
}

fn identifier(name: &str) -> String {
    name.replace('-', "_")
}

fn adapter_crates(
    cargo: &str,
    cargo_label: &str,
    manifests: &Sources,
    errors: &mut Vec<String>,
) -> Result<BTreeSet<String>, String> {
    let entries = toml_entries(cargo);
    let named = |section: &str| {
        entries
            .iter()
            .find(|e| e.section == section && e.key == "name")
            .and_then(|e| toml_string(e.value))
    };
    let package =
        named("package").ok_or_else(|| format!("{cargo_label}: [package] name is missing"))?;
    let mut crates = BTreeSet::from([identifier(named("lib").unwrap_or(package))]);
    for entry in &entries {
        if !entry.section.contains("dependencies")
            && (entry.key == "path"
                || entry.key.ends_with(".path")
                || (entry.value.starts_with(['{', '[']) && entry.value.contains("path")))
        {
            errors.push(format!(
                "hidden wiring {cargo_label}:{}: {} moves a crate target out of the default layout",
                entry.line, entry.key
            ));
        }
    }
    let quoted = format!("\"{package}\"");
    for text in manifests.values() {
        for entry in toml_entries(text) {
            if !entry.section.contains("dependencies") {
                continue;
            }
            if entry.key == "package" && toml_string(entry.value) == Some(package) {
                if let Some((_, name)) = entry.section.rsplit_once('.')
                    && !name.ends_with("dependencies")
                {
                    crates.insert(identifier(name.trim_matches(['"', '\''])));
                }
            } else if entry.value.starts_with('{')
                && entry.value.contains("package")
                && entry.value.contains(&quoted)
            {
                crates.insert(identifier(entry.key));
            }
        }
    }
    Ok(crates)
}

fn hidden_wiring(
    file: &str,
    path: &Path,
    source: &str,
    counted: &Sources,
    errors: &mut Vec<String>,
) {
    use Token::{Ident, Mod, Punct as P, Str};
    let counted_target = |literal: &str| {
        path.parent()
            .and_then(|dir| fs::canonicalize(dir.join(literal)).ok())
            .is_some_and(|target| counted.contains_key(&target))
    };
    let tokens = live_tokens(source);
    let mut rest = tokens.as_slice();
    while let [(token, line), next @ ..] = rest {
        let problem = match (token, next) {
            (P('#'), [(P('!'), _), attribute @ ..] | attribute) => group(attribute, '[', ']')
                .and_then(|(body, _)| match path_value(body) {
                    Some(Some(literal)) if !counted_target(literal) => Some(format!(
                        "path attribute {literal:?} names a file outside the counted adapter source"
                    )),
                    Some(None) => Some("path attribute with a computed value".to_owned()),
                    _ => None,
                }),
            (
                Ident(name @ ("include" | "include_str")),
                [(P('!'), _), (P('(' | '[' | '{'), _), argument @ ..],
            ) => match (*name, argument) {
                (_, [(Str(literal), _), (P(')' | ']' | '}'), _), ..])
                    if (*name == "include" || literal.ends_with(".rs"))
                        && !counted_target(literal) =>
                {
                    Some(format!(
                        "{name}! of {literal:?} reads Rust outside the counted adapter source"
                    ))
                }
                ("include", [(Str(_), _), (P(')' | ']' | '}'), _), ..]) | ("include_str", _) => {
                    None
                }
                _ => Some("include! of a computed path".to_owned()),
            },
            (Mod, [(Ident(name @ ("tests" | "examples")), _), (P(';'), _), ..]) => {
                Some(format!("live module {name} loads a file the count skips"))
            }
            _ => None,
        };
        if let Some(problem) = problem {
            errors.push(format!("hidden wiring {file}:{line}: {problem}"));
        }
        rest = next;
    }
}

fn path_value<'a>(attribute: &Tokens<'a>) -> Option<Option<&'a str>> {
    use Token::{Ident, Punct as P, Str};
    let value = |token: &Token<'a>| match token {
        Str(literal) => Some(*literal),
        _ => None,
    };
    match attribute {
        [(Ident("path"), _), (P('='), _), (token, _), ..] => Some(value(token)),
        [(Ident("cfg_attr"), _), ..] => attribute.windows(4).find_map(|window| match window {
            [(P(','), _), (Ident("path"), _), (P('='), _), (token, _)] => Some(value(token)),
            _ => None,
        }),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Binding<'a> {
    Name(&'a str),
    Anonymous,
    Glob,
}

struct UseItem<'a> {
    line: usize,
    path: Vec<&'a str>,
    binding: Binding<'a>,
}

impl UseItem<'_> {
    fn active(&self, local: &BTreeSet<&str>, shared: &BTreeSet<&str>) -> bool {
        self.path.first().is_some_and(|first| local.contains(first))
            || self
                .path
                .iter()
                .skip(1)
                .any(|segment| shared.contains(segment))
    }
}

struct HookFile<'a> {
    path: String,
    tokens: Vec<(Token<'a>, usize)>,
    uses: Vec<UseItem<'a>>,
}

impl<'a> HookFile<'a> {
    fn scan(path: String, source: &'a str) -> Self {
        let tokens = live_tokens(source);
        let uses = use_items(&tokens);
        Self { path, tokens, uses }
    }

    fn bindings(&self, seeds: &BTreeSet<&'a str>, shared: &BTreeSet<&'a str>) -> BTreeSet<&'a str> {
        let mut local = seeds.clone();
        loop {
            let found: Vec<_> = self
                .uses
                .iter()
                .filter(|item| item.active(&local, shared))
                .filter_map(|item| match item.binding {
                    Binding::Name(name) => Some(name),
                    Binding::Anonymous | Binding::Glob => None,
                })
                .collect();
            let before = local.len();
            local.extend(found);
            if local.len() == before {
                return local;
            }
        }
    }

    fn reference_lines(&self, local: &BTreeSet<&str>, shared: &BTreeSet<&str>) -> BTreeSet<usize> {
        use Token::{Ident, Punct as P};
        let tokens = self.tokens.as_slice();
        tokens
            .iter()
            .enumerate()
            .filter(|&(index, (token, _))| match token {
                Ident(name) => {
                    local.contains(name)
                        || (shared.contains(name)
                            && index
                                .checked_sub(2)
                                .and_then(|start| tokens.get(start..index))
                                .is_some_and(|before| matches!(before, [(P(':'), _), (P(':'), _)])))
                }
                _ => false,
            })
            .map(|(_, &(_, line))| line)
            .collect()
    }
}

fn use_items<'a>(tokens: &Tokens<'a>) -> Vec<UseItem<'a>> {
    use Token::Ident;
    let mut items = Vec::new();
    let mut rest = tokens;
    while let [(token, _), next @ ..] = rest {
        rest = match (token, next) {
            (Ident("use"), _) => use_tree(next, Vec::new(), &mut items),
            (Ident("extern"), [(Ident("crate"), line), (Ident(name), _), after @ ..]) => {
                let (binding, after) = match after {
                    [(Ident("as"), _), (Ident("_"), _), after @ ..] => (Binding::Anonymous, after),
                    [(Ident("as"), _), (Ident(alias), _), after @ ..] => {
                        (Binding::Name(alias), after)
                    }
                    _ => (Binding::Name(name), after),
                };
                items.push(UseItem {
                    line: *line,
                    path: vec![name],
                    binding,
                });
                after
            }
            _ => next,
        };
    }
    items
}

fn use_tree<'t, 'a>(
    mut tokens: &'t Tokens<'a>,
    mut path: Vec<&'a str>,
    items: &mut Vec<UseItem<'a>>,
) -> &'t Tokens<'a> {
    use Token::{Ident, Punct as P};
    loop {
        match tokens {
            [(P(':'), _), (P(':'), _), rest @ ..] => tokens = rest,
            [(P('*'), line), rest @ ..] => {
                items.push(UseItem {
                    line: *line,
                    path,
                    binding: Binding::Glob,
                });
                return rest;
            }
            [(P('{'), _), rest @ ..] => {
                let mut inner = rest;
                loop {
                    match inner {
                        [(P('}'), _), after @ ..] => return after,
                        [(P(','), _), after @ ..] => inner = after,
                        [] => return inner,
                        [_, after @ ..] => {
                            let consumed = use_tree(inner, path.clone(), items);
                            inner = if consumed.len() < inner.len() {
                                consumed
                            } else {
                                after
                            };
                        }
                    }
                }
            }
            [(Ident(name), line), rest @ ..] => {
                if let [(P(':'), _), (P(':'), _), ..] = rest {
                    path.push(name);
                    tokens = rest;
                    continue;
                }
                let original = if *name == "self" {
                    path.last().copied()
                } else {
                    Some(*name)
                };
                if *name != "self" {
                    path.push(name);
                }
                let (binding, rest) = match rest {
                    [(Ident("as"), _), (Ident("_"), _), rest @ ..] => (Binding::Anonymous, rest),
                    [(Ident("as"), _), (Ident(alias), _), rest @ ..] => {
                        (Binding::Name(alias), rest)
                    }
                    _ => (original.map_or(Binding::Anonymous, Binding::Name), rest),
                };
                items.push(UseItem {
                    line: *line,
                    path,
                    binding,
                });
                return rest;
            }
            _ => return tokens,
        }
    }
}

fn references<'a>(
    files: &[HookFile<'a>],
    seeds: &BTreeSet<&'a str>,
    errors: &mut Vec<String>,
) -> Vec<BTreeSet<usize>> {
    let mut shared = seeds.clone();
    let locals = loop {
        let locals: Vec<_> = files
            .iter()
            .map(|file| file.bindings(seeds, &shared))
            .collect();
        let before = shared.len();
        shared.extend(locals.iter().flatten().copied());
        if shared.len() == before {
            break locals;
        }
    };
    files
        .iter()
        .zip(&locals)
        .map(|(file, local)| {
            for item in &file.uses {
                if matches!(item.binding, Binding::Glob) && item.active(local, &shared) {
                    errors.push(format!(
                        "glob import {}:{} hides adapter references; import names",
                        file.path, item.line
                    ));
                }
            }
            file.reference_lines(local, &shared)
        })
        .collect()
}

fn classify(
    files: &[HookFile<'_>],
    references: &[BTreeSet<usize>],
    ranges: Vec<HookRange>,
    errors: &mut Vec<String>,
) -> Vec<Hook> {
    for (file, lines) in files.iter().zip(references) {
        for &line in lines {
            if !ranges.iter().any(|range| range.contains(&file.path, line)) {
                errors.push(format!("unclassified hook {}:{line}", file.path));
            }
        }
    }
    ranges
        .into_iter()
        .filter_map(|range| {
            let found = files
                .iter()
                .zip(references)
                .find(|(file, _)| file.path == range.path)
                .filter(|(_, lines)| lines.range(range.start..=range.end).next().is_some());
            let Some((file, _)) = found else {
                errors.push(format!(
                    "stale hook range {range} contains no adapter reference"
                ));
                return None;
            };
            let lines = file
                .tokens
                .iter()
                .map(|&(_, line)| line)
                .filter(|line| (range.start..=range.end).contains(line))
                .collect::<BTreeSet<_>>()
                .len();
            Some(Hook { range, lines })
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Cfg,
    Test,
    Mod,
    Pub,
    Ident(&'a str),
    Punct(char),
    Str(&'a str),
    Literal,
}

#[derive(Default)]
enum Lexer {
    #[default]
    Code,
    Block(usize),
    Quoted,
    Raw(String),
}

impl Lexer {
    fn line<'a>(&mut self, mut rest: &'a str, mut token: impl FnMut(Token<'a>)) {
        while !rest.is_empty() {
            match self {
                Self::Block(depth) => {
                    let Some(start) = rest.find(['/', '*']) else {
                        break;
                    };
                    rest = &rest[start..];
                    if let Some(after) = rest.strip_prefix("*/") {
                        *depth -= 1;
                        if *depth == 0 {
                            *self = Self::Code;
                        }
                        rest = after;
                    } else if let Some(after) = rest.strip_prefix("/*") {
                        *depth += 1;
                        rest = after;
                    } else {
                        rest = &rest[1..];
                    }
                }
                Self::Quoted => {
                    token(Token::Literal);
                    let Some(index) = rest.find(['"', '\\']) else {
                        break;
                    };
                    let (special, after) = rest.split_at(index + 1);
                    if special.ends_with('"') {
                        *self = Self::Code;
                        rest = after;
                    } else {
                        rest = after.chars().next().map_or("", |c| &after[c.len_utf8()..]);
                    }
                }
                Self::Raw(delimiter) => {
                    token(Token::Literal);
                    let Some((_, after)) = rest.split_once(delimiter.as_str()) else {
                        break;
                    };
                    *self = Self::Code;
                    rest = after;
                }
                Self::Code => {
                    rest = rest.trim_start();
                    let Some(first) = rest.chars().next() else {
                        break;
                    };
                    if rest.starts_with("//") {
                        break;
                    }
                    if let Some(after) = rest.strip_prefix("/*") {
                        *self = Self::Block(1);
                        rest = after;
                        continue;
                    }
                    if let Some((hashes, body)) = raw_start(rest) {
                        let delimiter = format!("\"{hashes}");
                        if let Some((text, after)) = body.split_once(delimiter.as_str()) {
                            token(Token::Str(text));
                            rest = after;
                        } else {
                            token(Token::Literal);
                            *self = Self::Raw(delimiter);
                            rest = body;
                        }
                    } else if let Some(body) = rest.strip_prefix('"') {
                        let closed = body
                            .find(['"', '\\'])
                            .map(|index| body.split_at(index))
                            .and_then(|(text, tail)| Some((text, tail.strip_prefix('"')?)));
                        if let Some((text, after)) = closed {
                            token(Token::Str(text));
                            rest = after;
                        } else {
                            token(Token::Literal);
                            *self = Self::Quoted;
                            rest = body;
                        }
                    } else if let Some(after) = char_end(rest) {
                        token(Token::Literal);
                        rest = after;
                    } else if identifier_char(first) {
                        let identifier = rest.strip_prefix("r#").unwrap_or(rest);
                        let (word, after) = identifier.split_at(
                            identifier
                                .find(|c| !identifier_char(c))
                                .unwrap_or(identifier.len()),
                        );
                        token(match (identifier == rest, word) {
                            (true, "cfg") => Token::Cfg,
                            (true, "test") => Token::Test,
                            (true, "mod") => Token::Mod,
                            (true, "pub") => Token::Pub,
                            _ => Token::Ident(word),
                        });
                        rest = after;
                    } else {
                        token(Token::Punct(first));
                        rest = &rest[first.len_utf8()..];
                    }
                }
            }
        }
    }
}

fn identifier_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn raw_start(input: &str) -> Option<(&str, &str)> {
    let prefix = input
        .strip_prefix("br")
        .or_else(|| input.strip_prefix("cr"))
        .or_else(|| input.strip_prefix('r'))?;
    let after_hashes = prefix.trim_start_matches('#');
    let after_quote = after_hashes.strip_prefix('"')?;
    Some((&prefix[..prefix.len() - after_hashes.len()], after_quote))
}

fn char_end(input: &str) -> Option<&str> {
    let body = input.strip_prefix('\'')?;
    let after = if let Some(escaped) = body.strip_prefix('\\') {
        if let Some(unicode) = escaped.strip_prefix("u{") {
            unicode.split_once('}')?.1
        } else if escaped.starts_with('x') {
            escaped.get(3..)?
        } else {
            &escaped[escaped.chars().next()?.len_utf8()..]
        }
    } else {
        let first = body.chars().next()?;
        if first == '\'' {
            return None;
        }
        &body[first.len_utf8()..]
    };
    after.strip_prefix('\'')
}

fn group<'t, 'a>(
    tokens: &'t Tokens<'a>,
    open: char,
    close: char,
) -> Option<(&'t Tokens<'a>, &'t Tokens<'a>)> {
    let (first, body) = tokens.split_first()?;
    if first.0 != Token::Punct(open) {
        return None;
    }
    let mut depth = 1;
    for (i, &(token, _)) in body.iter().enumerate() {
        if token == Token::Punct(open) {
            depth += 1;
        } else if token == Token::Punct(close) {
            depth -= 1;
            if depth == 0 {
                return Some((body.get(..i)?, body.get(i + 1..)?));
            }
        }
    }
    None
}

fn after_group<'t, 'a>(tokens: &'t Tokens<'a>, open: char, close: char) -> Option<&'t Tokens<'a>> {
    group(tokens, open, close).map(|(_, after)| after)
}

fn test_module<'t, 'a>(tokens: &'t Tokens<'a>) -> Option<&'t Tokens<'a>> {
    use Token::{Cfg, Ident, Mod, Pub, Punct as P, Test};
    let mut next = tokens;
    let mut test = false;
    while let [(P('#'), _), attribute @ ..] = next {
        if let [_, (Cfg, _), (P('('), _), (Test, _), suffix @ ..] = attribute {
            let suffix = match suffix {
                [(P(','), _), rest @ ..] => rest,
                _ => suffix,
            };
            test |= matches!(suffix, [(P(')'), _), (P(']'), _), ..]);
        }
        next = after_group(attribute, '[', ']')?;
    }
    if !test {
        return None;
    }
    if let [(Pub, _), rest @ ..] = next {
        next = if matches!(rest.first(), Some((P('('), _))) {
            after_group(rest, '(', ')')?
        } else {
            rest
        };
    }
    match next {
        [(Mod, _), (Ident(_) | Cfg | Test, _), (P(';'), _), rest @ ..] => Some(rest),
        [(Mod, _), (Ident(_) | Cfg | Test, _), (P('{'), _), ..] => {
            after_group(next.get(2..)?, '{', '}')
        }
        _ => None,
    }
}

fn live_tokens(source: &str) -> Vec<(Token<'_>, usize)> {
    let mut lexer = Lexer::default();
    let mut tokens = Vec::new();
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    for (index, line) in source.lines().enumerate() {
        if !line.trim().is_empty() {
            lexer.line(line, |token| tokens.push((token, index + 1)));
        }
    }
    let mut live = Vec::new();
    let mut rest = tokens.as_slice();
    while let [first, next @ ..] = rest {
        if let Some(after) = test_module(rest) {
            rest = after;
        } else {
            live.push(*first);
            rest = next;
        }
    }
    live
}

fn count_lines(source: &str) -> usize {
    live_tokens(source)
        .iter()
        .map(|&(_, line)| line)
        .collect::<BTreeSet<_>>()
        .len()
}
