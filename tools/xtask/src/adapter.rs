use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

pub fn run(dirs: &[OsString]) -> Result<String, String> {
    let mut visited = BTreeSet::new();
    let mut files = BTreeMap::new();
    for dir in dirs {
        let dir = Path::new(dir);
        let root = fs::canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        visit(&root, &mut visited, &mut files)?;
    }
    let mut rows = vec!["path\tlines".to_owned()];
    let mut total = 0;
    for (path, lines) in files {
        let name = path
            .to_str()
            .filter(|name| !name.contains(['\t', '\n', '\r']))
            .ok_or_else(|| format!("path cannot be written as TSV: {path:?}"))?;
        total += lines;
        rows.push(format!("{name}\t{lines}"));
    }
    rows.push(format!("total\t{total}"));
    Ok(rows.join("\n"))
}

fn visit(
    dir: &Path,
    visited: &mut BTreeSet<PathBuf>,
    files: &mut BTreeMap<PathBuf, usize>,
) -> Result<(), String> {
    if dir.iter().any(|part| part == "tests" || part == "examples")
        || !visited.insert(dir.to_owned())
    {
        return Ok(());
    }
    let dir_error = |e: std::io::Error| format!("{}: {e}", dir.display());
    for entry in fs::read_dir(dir).map_err(dir_error)? {
        let entry = entry.map_err(dir_error)?;
        let path = entry.path();
        let file_error = |e: std::io::Error| format!("{}: {e}", path.display());
        let kind = entry.file_type().map_err(file_error)?;
        if kind.is_dir() {
            visit(&path, visited, files)?;
        } else if kind.is_file()
            && path.extension().is_some_and(|ext| ext == "rs")
            && entry.file_name() != "tests.rs"
        {
            let source = fs::read_to_string(&path).map_err(file_error)?;
            if !source.contains("@generated") {
                files.insert(path, count_lines(&source));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Token {
    Cfg,
    Test,
    Mod,
    Pub,
    Ident,
    Punct(char),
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
    fn line(&mut self, mut rest: &str, mut token: impl FnMut(Token)) {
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
                    if let Some((hashes, after)) = raw_start(rest) {
                        token(Token::Literal);
                        *self = Self::Raw(format!("\"{hashes}"));
                        rest = after;
                    } else if first == '"' {
                        token(Token::Literal);
                        *self = Self::Quoted;
                        rest = &rest[1..];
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
                            _ => Token::Ident,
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

fn after_group(tokens: &[(Token, usize)], open: char, close: char) -> Option<&[(Token, usize)]> {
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
                return body.get(i + 1..);
            }
        }
    }
    None
}

fn test_module(tokens: &[(Token, usize)]) -> Option<&[(Token, usize)]> {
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
        [(Mod, _), (Ident | Cfg | Test, _), (P(';'), _), rest @ ..] => Some(rest),
        [(Mod, _), (Ident | Cfg | Test, _), (P('{'), _), ..] => after_group(&next[2..], '{', '}'),
        _ => None,
    }
}

fn count_lines(source: &str) -> usize {
    let mut lexer = Lexer::default();
    let mut tokens = Vec::new();
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    for (i, line) in source.lines().enumerate() {
        if !line.trim().is_empty() {
            lexer.line(line, |token| tokens.push((token, i)));
        }
    }
    let mut rest = tokens.as_slice();
    let mut previous = None;
    let mut lines = 0;
    while let [(_, line), next @ ..] = rest {
        if let Some(after) = test_module(rest) {
            rest = after;
        } else {
            if previous != Some(*line) {
                lines += 1;
                previous = Some(*line);
            }
            rest = next;
        }
    }
    lines
}
