use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(f64),
    Param(String),
    Sym(String),
    Node(String),
    Stat(String, String),
    Px(Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    Image,
    Stats,
    Sink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Image,
    Scalar,
    Input,
    Stream,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Read,
    Highlights,
    MaskIfBound,
    Blur,
    History,
    AddScaled,
    Keep,
    AddLight,
    Statistics,
    Exposure,
}

impl Op {
    pub const ALL: [Op; 10] = [
        Op::Read,
        Op::Highlights,
        Op::MaskIfBound,
        Op::Blur,
        Op::History,
        Op::AddScaled,
        Op::Keep,
        Op::AddLight,
        Op::Statistics,
        Op::Exposure,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Op::Read => "read",
            Op::Highlights => "highlights",
            Op::MaskIfBound => "mask_if_bound",
            Op::Blur => "blur",
            Op::History => "history",
            Op::AddScaled => "add_scaled",
            Op::Keep => "keep",
            Op::AddLight => "add_light",
            Op::Statistics => "statistics",
            Op::Exposure => "exposure",
        }
    }

    pub fn parse(name: &str) -> Result<Op, IrError> {
        Op::ALL
            .into_iter()
            .find(|op| op.name() == name)
            .ok_or_else(|| IrError::UnknownOp(name.to_owned()))
    }

    pub fn signature(self) -> (&'static [(&'static str, Slot)], Ty) {
        match self {
            Op::Read => (&[("input", Slot::Input)], Ty::Image),
            Op::Highlights => (
                &[("in", Slot::Image), ("threshold", Slot::Scalar)],
                Ty::Image,
            ),
            Op::MaskIfBound => (&[("in", Slot::Image), ("coverage", Slot::Input)], Ty::Image),
            Op::Blur => (&[("in", Slot::Image), ("radius", Slot::Scalar)], Ty::Image),
            Op::History => (
                &[("stream", Slot::Stream), ("back", Slot::Scalar)],
                Ty::Image,
            ),
            Op::AddScaled => (
                &[("in", Slot::Image), ("b", Slot::Image), ("k", Slot::Scalar)],
                Ty::Image,
            ),
            Op::Keep => (&[("stream", Slot::Stream), ("in", Slot::Image)], Ty::Sink),
            Op::AddLight => (
                &[
                    ("base", Slot::Image),
                    ("in", Slot::Image),
                    ("strength", Slot::Scalar),
                ],
                Ty::Image,
            ),
            Op::Statistics => (&[("in", Slot::Image)], Ty::Stats),
            Op::Exposure => (&[("in", Slot::Image), ("gain", Slot::Scalar)], Ty::Image),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParamDecl {
    pub name: String,
    pub px: bool,
    pub default: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InputDecl {
    pub name: String,
    pub optional: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreamDecl {
    pub name: String,
    pub depth: u8,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Header {
    pub params: Vec<ParamDecl>,
    pub inputs: Vec<InputDecl>,
    pub streams: Vec<StreamDecl>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub op: Op,
    pub args: BTreeMap<String, Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub header: Header,
    pub nodes: Vec<Node>,
    pub output: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub label: Option<String>,
    pub op: Op,
    pub args: BTreeMap<String, Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub header: Header,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IrError {
    UnknownOp(String),
    Syntax(String),
    MissingArg { node: String, arg: String },
    ExtraArg { node: String, arg: String },
    WrongType { node: String, arg: String },
    Undefined(String),
    DuplicateId(String),
    Cycle(Vec<String>),
    UseBeforeDefinition { node: String, uses: String },
    KeepCount(String),
    HistoryTooDeep(String),
    ProbeRounds(usize),
    ChainStartsWithoutImage,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Env {
    pub params: BTreeMap<String, f64>,
    pub scale: f64,
    pub bound: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    pub output: String,
    pub keeps: BTreeMap<String, String>,
    pub rounds: usize,
}

fn refs(expr: &Expr, out: &mut Vec<String>) {
    match expr {
        Expr::Node(id) | Expr::Stat(id, _) => out.push(id.clone()),
        Expr::Px(e) => refs(e, out),
        Expr::Mul(a, b) | Expr::Div(a, b) => {
            refs(a, out);
            refs(b, out);
        }
        Expr::Lit(_) | Expr::Param(_) | Expr::Sym(_) => {}
    }
}

fn node_refs(node: &Node) -> Vec<String> {
    let mut out = Vec::new();
    for expr in node.args.values() {
        refs(expr, &mut out);
    }
    out
}

impl Recipe {
    pub fn check(&self) -> Result<(), IrError> {
        let mut types = BTreeMap::new();
        for node in &self.nodes {
            if types
                .insert(node.id.clone(), node.op.signature().1)
                .is_some()
            {
                return Err(IrError::DuplicateId(node.id.clone()));
            }
        }
        let params: BTreeSet<_> = self.header.params.iter().map(|p| p.name.as_str()).collect();
        let inputs: BTreeSet<_> = self.header.inputs.iter().map(|i| i.name.as_str()).collect();
        for node in &self.nodes {
            let (slots, _) = node.op.signature();
            for (name, slot) in slots {
                let expr = node.args.get(*name).ok_or_else(|| IrError::MissingArg {
                    node: node.id.clone(),
                    arg: (*name).to_owned(),
                })?;
                let wrong = || IrError::WrongType {
                    node: node.id.clone(),
                    arg: (*name).to_owned(),
                };
                match (slot, expr) {
                    (Slot::Image, Expr::Node(id)) => match types.get(id) {
                        Some(Ty::Image) => {}
                        Some(_) => return Err(wrong()),
                        None => return Err(IrError::Undefined(id.clone())),
                    },
                    (Slot::Input, Expr::Sym(s)) if inputs.contains(s.as_str()) => {}
                    (Slot::Stream, Expr::Sym(s)) if self.stream(s).is_some() => {}
                    (Slot::Scalar, e) => {
                        self.check_scalar(e, &types, &params).map_err(|_| wrong())?
                    }
                    _ => return Err(wrong()),
                }
            }
            if let Some(extra) = node
                .args
                .keys()
                .find(|k| !slots.iter().any(|(n, _)| n == k))
            {
                return Err(IrError::ExtraArg {
                    node: node.id.clone(),
                    arg: extra.clone(),
                });
            }
            if node.op == Op::History {
                let stream = self.sym(node, "stream");
                let back = match node.args.get("back") {
                    Some(Expr::Lit(v)) => *v,
                    _ => {
                        return Err(IrError::WrongType {
                            node: node.id.clone(),
                            arg: "back".into(),
                        });
                    }
                };
                if back < 1.0 || back > f64::from(self.stream(&stream).map_or(0, |s| s.depth)) {
                    return Err(IrError::HistoryTooDeep(stream));
                }
            }
        }
        for stream in &self.header.streams {
            let keeps = self
                .nodes
                .iter()
                .filter(|n| n.op == Op::Keep && self.sym(n, "stream") == stream.name)
                .count();
            if keeps != 1 {
                return Err(IrError::KeepCount(stream.name.clone()));
            }
        }
        match types.get(&self.output) {
            Some(Ty::Image) => Ok(()),
            Some(_) => Err(IrError::WrongType {
                node: self.output.clone(),
                arg: "output".into(),
            }),
            None => Err(IrError::Undefined(self.output.clone())),
        }
    }

    fn check_scalar(
        &self,
        expr: &Expr,
        types: &BTreeMap<String, Ty>,
        params: &BTreeSet<&str>,
    ) -> Result<(), ()> {
        match expr {
            Expr::Lit(v) if v.is_finite() => Ok(()),
            Expr::Param(p) if params.contains(p.as_str()) => Ok(()),
            Expr::Stat(id, field)
                if types.get(id) == Some(&Ty::Stats)
                    && matches!(field.as_str(), "mean_luma" | "max") =>
            {
                Ok(())
            }
            Expr::Px(e) => self.check_scalar(e, types, params),
            Expr::Mul(a, b) | Expr::Div(a, b) => {
                self.check_scalar(a, types, params)?;
                self.check_scalar(b, types, params)
            }
            _ => Err(()),
        }
    }

    fn stream(&self, name: &str) -> Option<&StreamDecl> {
        self.header.streams.iter().find(|s| s.name == name)
    }

    fn sym(&self, node: &Node, arg: &str) -> String {
        match node.args.get(arg) {
            Some(Expr::Sym(s)) => s.clone(),
            _ => String::new(),
        }
    }

    pub fn canonical(&self) -> Result<Recipe, IrError> {
        self.check()?;
        let ids: BTreeSet<String> = self.nodes.iter().map(|n| n.id.clone()).collect();
        let mut pending: BTreeMap<String, BTreeSet<String>> = self
            .nodes
            .iter()
            .map(|n| {
                (
                    n.id.clone(),
                    node_refs(n)
                        .into_iter()
                        .filter(|r| ids.contains(r))
                        .collect(),
                )
            })
            .collect();
        let mut order = Vec::new();
        while !pending.is_empty() {
            let ready = pending
                .iter()
                .find(|(_, deps)| deps.is_empty())
                .map(|(id, _)| id.clone());
            let Some(id) = ready else {
                return Err(IrError::Cycle(pending.keys().cloned().collect()));
            };
            pending.remove(&id);
            for deps in pending.values_mut() {
                deps.remove(&id);
            }
            order.push(id);
        }
        let by_id: BTreeMap<_, _> = self
            .nodes
            .iter()
            .map(|n| (n.id.clone(), n.clone()))
            .collect();
        Ok(Recipe {
            header: self.header.clone(),
            nodes: order
                .into_iter()
                .map(|id| by_id.get(&id).cloned().ok_or(IrError::Undefined(id)))
                .collect::<Result<_, _>>()?,
            output: self.output.clone(),
        })
    }

    pub fn evaluate(&self, env: &Env) -> Result<Evaluation, IrError> {
        self.check()?;
        let mut terms: BTreeMap<String, (String, usize)> = BTreeMap::new();
        let mut keeps = BTreeMap::new();
        for node in &self.nodes {
            for used in node_refs(node) {
                if !terms.contains_key(&used) {
                    return Err(IrError::UseBeforeDefinition {
                        node: node.id.clone(),
                        uses: used,
                    });
                }
            }
            let mut round = 1;
            let mut parts = Vec::new();
            for (name, expr) in &node.args {
                let (text, r) = self.term(expr, env, &terms)?;
                round = round.max(r);
                parts.push(format!("{name}={text}"));
            }
            let term =
                if node.op == Op::MaskIfBound && !env.bound.contains(&self.sym(node, "coverage")) {
                    match node.args.get("in") {
                        Some(input) => self.term(input, env, &terms)?.0,
                        None => {
                            return Err(IrError::MissingArg {
                                node: node.id.clone(),
                                arg: "in".to_owned(),
                            });
                        }
                    }
                } else {
                    format!("{}({})", node.op.name(), parts.join(","))
                };
            if node.op == Op::Keep {
                keeps.insert(self.sym(node, "stream"), term.clone());
            }
            terms.insert(node.id.clone(), (term, round));
        }
        let rounds = terms.values().map(|(_, r)| *r).max().unwrap_or(1);
        if rounds > 2 {
            return Err(IrError::ProbeRounds(rounds));
        }
        Ok(Evaluation {
            output: terms
                .get(&self.output)
                .map(|(t, _)| t.clone())
                .ok_or_else(|| IrError::Undefined(self.output.clone()))?,
            keeps,
            rounds,
        })
    }

    fn term(
        &self,
        expr: &Expr,
        env: &Env,
        terms: &BTreeMap<String, (String, usize)>,
    ) -> Result<(String, usize), IrError> {
        let known = |id: &String| {
            terms
                .get(id)
                .cloned()
                .ok_or_else(|| IrError::Undefined(id.clone()))
        };
        Ok(match expr {
            Expr::Lit(v) => (fmt_num(*v), 1),
            Expr::Param(p) => {
                let default = self
                    .header
                    .params
                    .iter()
                    .find(|d| &d.name == p)
                    .map_or(0.0, |d| d.default);
                (fmt_num(*env.params.get(p).unwrap_or(&default)), 1)
            }
            Expr::Sym(s) => (format!(":{s}"), 1),
            Expr::Node(id) => known(id)?,
            Expr::Stat(id, field) => {
                let (t, r) = known(id)?;
                (format!("probe[{t}].{field}"), r + 1)
            }
            Expr::Px(e) => {
                let (t, r) = self.term(e, env, terms)?;
                match t.parse::<f64>() {
                    Ok(v) => (fmt_num(v * env.scale), r),
                    Err(_) => (format!("px({t})"), r),
                }
            }
            Expr::Mul(a, b) | Expr::Div(a, b) => {
                let (ta, ra) = self.term(a, env, terms)?;
                let (tb, rb) = self.term(b, env, terms)?;
                let op = if matches!(expr, Expr::Mul(..)) {
                    "mul"
                } else {
                    "div"
                };
                (format!("{op}({ta},{tb})"), ra.max(rb))
            }
        })
    }
}

impl Chain {
    pub fn lower(&self) -> Result<Recipe, IrError> {
        let mut nodes = Vec::new();
        let mut current: Option<String> = None;
        for (i, step) in self.steps.iter().enumerate() {
            let id = step.label.clone().unwrap_or_else(|| format!("s{}", i + 1));
            let mut args = step.args.clone();
            let takes_in = step.op.signature().0.iter().any(|(n, _)| *n == "in");
            if takes_in && !args.contains_key("in") {
                let prev = current.clone().ok_or(IrError::ChainStartsWithoutImage)?;
                args.insert("in".into(), Expr::Node(prev));
            }
            if step.op.signature().1 == Ty::Image {
                current = Some(id.clone());
            }
            nodes.push(Node {
                id,
                op: step.op,
                args,
            });
        }
        let output = current.ok_or(IrError::ChainStartsWithoutImage)?;
        let recipe = Recipe {
            header: self.header.clone(),
            nodes,
            output,
        };
        recipe.check()?;
        Ok(recipe)
    }
}

pub fn fmt_num(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('.') || s.contains('e') || s.contains("inf") || s.contains("NaN") {
        s
    } else {
        format!("{s}.0")
    }
}

fn print_expr(e: &Expr, out: &mut String) {
    match e {
        Expr::Lit(v) => out.push_str(&fmt_num(*v)),
        Expr::Param(p) => out.push_str(&format!("${p}")),
        Expr::Sym(s) => out.push_str(&format!(":{s}")),
        Expr::Node(id) => out.push_str(&format!("#{id}")),
        Expr::Stat(id, f) => out.push_str(&format!("#{id}.{f}")),
        Expr::Px(a) => {
            out.push_str("px(");
            print_expr(a, out);
            out.push(')');
        }
        Expr::Mul(a, b) | Expr::Div(a, b) => {
            out.push_str(if matches!(e, Expr::Mul(..)) {
                "mul("
            } else {
                "div("
            });
            print_expr(a, out);
            out.push(',');
            print_expr(b, out);
            out.push(')');
        }
    }
}

fn print_args(args: &BTreeMap<String, Expr>, out: &mut String) {
    for (k, v) in args {
        out.push_str(&format!(" {k}="));
        print_expr(v, out);
    }
}

fn print_header(h: &Header, out: &mut String) {
    for p in &h.params {
        out.push_str(&format!(
            concat!("param {}{} {}", "\n"),
            p.name,
            if p.px { " px" } else { "" },
            fmt_num(p.default)
        ));
    }
    for i in &h.inputs {
        out.push_str(&format!(
            concat!("input {}{}", "\n"),
            i.name,
            if i.optional { " optional" } else { "" }
        ));
    }
    for s in &h.streams {
        out.push_str(&format!(concat!("stream {} {}", "\n"), s.name, s.depth));
    }
}

pub fn print_recipe(r: &Recipe) -> String {
    let mut out = String::from("recipe 1\n");
    print_header(&r.header, &mut out);
    for n in &r.nodes {
        out.push_str(&format!("node {} {}", n.id, n.op.name()));
        print_args(&n.args, &mut out);
        out.push('\n');
    }
    out.push_str(&format!(concat!("output {}", "\n"), r.output));
    out
}

pub fn print_chain(c: &Chain) -> String {
    let mut out = String::from("chain 1\n");
    print_header(&c.header, &mut out);
    for s in &c.steps {
        out.push_str(&format!(
            "step {} {}",
            s.label.as_deref().unwrap_or("-"),
            s.op.name()
        ));
        print_args(&s.args, &mut out);
        out.push('\n');
    }
    out
}

fn syntax(msg: &str) -> IrError {
    IrError::Syntax(msg.to_owned())
}

fn split_call(body: &str) -> Result<(&str, &str), IrError> {
    let mut depth = 0;
    for (i, c) in body.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => return Ok((&body[..i], &body[i + 1..])),
            _ => {}
        }
    }
    Err(syntax(body))
}

pub fn parse_expr(s: &str) -> Result<Expr, IrError> {
    if let Some(rest) = s.strip_prefix('$') {
        return Ok(Expr::Param(rest.to_owned()));
    }
    if let Some(rest) = s.strip_prefix(':') {
        return Ok(Expr::Sym(rest.to_owned()));
    }
    if let Some(rest) = s.strip_prefix('#') {
        return Ok(match rest.split_once('.') {
            Some((id, f)) => Expr::Stat(id.to_owned(), f.to_owned()),
            None => Expr::Node(rest.to_owned()),
        });
    }
    for (name, binary) in [("px(", false), ("mul(", true), ("div(", true)] {
        if let Some(body) = s.strip_prefix(name).and_then(|b| b.strip_suffix(')')) {
            if !binary {
                return Ok(Expr::Px(Box::new(parse_expr(body)?)));
            }
            let (a, b) = split_call(body)?;
            let (a, b) = (Box::new(parse_expr(a)?), Box::new(parse_expr(b)?));
            return Ok(if name == "mul(" {
                Expr::Mul(a, b)
            } else {
                Expr::Div(a, b)
            });
        }
    }
    s.parse::<f64>().map(Expr::Lit).map_err(|_| syntax(s))
}

fn parse_args<'a>(words: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, Expr>, IrError> {
    let mut args = BTreeMap::new();
    for w in words {
        let (k, v) = w.split_once('=').ok_or_else(|| syntax(w))?;
        if args.insert(k.to_owned(), parse_expr(v)?).is_some() {
            return Err(syntax(w));
        }
    }
    Ok(args)
}

fn parse_header_line(h: &mut Header, words: &[&str]) -> Result<bool, IrError> {
    match words {
        ["param", name, "px", d] => h.params.push(ParamDecl {
            name: (*name).into(),
            px: true,
            default: d.parse().map_err(|_| syntax(d))?,
        }),
        ["param", name, d] => h.params.push(ParamDecl {
            name: (*name).into(),
            px: false,
            default: d.parse().map_err(|_| syntax(d))?,
        }),
        ["input", name] => h.inputs.push(InputDecl {
            name: (*name).into(),
            optional: false,
        }),
        ["input", name, "optional"] => h.inputs.push(InputDecl {
            name: (*name).into(),
            optional: true,
        }),
        ["stream", name, depth] => h.streams.push(StreamDecl {
            name: (*name).into(),
            depth: depth.parse().map_err(|_| syntax(depth))?,
        }),
        _ => return Ok(false),
    }
    Ok(true)
}

pub fn parse_recipe(text: &str) -> Result<Recipe, IrError> {
    let mut lines = text.lines();
    if lines.next() != Some("recipe 1") {
        return Err(syntax("header"));
    }
    let mut header = Header::default();
    let mut nodes = Vec::new();
    let mut output = None;
    for line in lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        if parse_header_line(&mut header, &words)? {
            continue;
        }
        match words.as_slice() {
            ["node", id, op, rest @ ..] => nodes.push(Node {
                id: (*id).into(),
                op: Op::parse(op)?,
                args: parse_args(rest.iter().copied())?,
            }),
            ["output", id] => output = Some((*id).to_owned()),
            _ => return Err(syntax(line)),
        }
    }
    Ok(Recipe {
        header,
        nodes,
        output: output.ok_or_else(|| syntax("output"))?,
    })
}

pub fn parse_chain(text: &str) -> Result<Chain, IrError> {
    let mut lines = text.lines();
    if lines.next() != Some("chain 1") {
        return Err(syntax("header"));
    }
    let mut header = Header::default();
    let mut steps = Vec::new();
    for line in lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        if parse_header_line(&mut header, &words)? {
            continue;
        }
        match words.as_slice() {
            ["step", label, op, rest @ ..] => steps.push(Step {
                label: (*label != "-").then(|| (*label).to_owned()),
                op: Op::parse(op)?,
                args: parse_args(rest.iter().copied())?,
            }),
            _ => return Err(syntax(line)),
        }
    }
    Ok(Chain { header, steps })
}
