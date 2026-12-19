#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    LParen,
    RParen,
    LBrack,
    RBrack,
    LBrace,
    RBrace,
    Comma,
    Right,
    Left,
    Bi,
    Fat,
    Tilde,
    Int(i64),
    Tag(String),
    Str(String),
    Rest(String),
    Sym(String),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Sym(String),
    Tag(String),
    Int(i64),
    Rest(String),
    Call(Vec<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Eq(Vec<Expr>),
    Arrow(Box<Expr>, Vec<(Tok, Expr)>),
    Cascade(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Item {
    Import(String),
    Extract(Expr),
    Form(Expr),
}

pub fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let cs: Vec<char> = src.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);

    while i < cs.len() {
        match cs[i] {
            c if c.is_whitespace() => i += 1,
            '#' => {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1
                }
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            '[' => {
                out.push(Tok::LBrack);
                i += 1;
            }
            ']' => {
                out.push(Tok::RBrack);
                i += 1;
            }
            '{' => {
                out.push(Tok::LBrace);
                i += 1;
            }
            '}' => {
                out.push(Tok::RBrace);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            '~' => {
                out.push(Tok::Tilde);
                i += 1;
            }
            '"' => {
                i += 1;
                let s = i;
                while i < cs.len() && cs[i] != '"' {
                    i += 1;
                }
                if i >= cs.len() {
                    return Err("unterminated quote".into());
                }
                out.push(Tok::Str(cs[s..i].iter().collect()));
                i += 1;
            }
            _ => {
                let s = i;
                while i < cs.len() && !cs[i].is_whitespace() && !"()[]{},~#\"".contains(cs[i]) {
                    i += 1
                }
                let a: String = cs[s..i].iter().collect();

                out.push(match a.as_str() {
                    "->" => Tok::Right,
                    "<-" => Tok::Left,
                    "<->" => Tok::Bi,
                    "=>" => Tok::Fat,
                    _ if a.starts_with(':') => Tok::Tag(a[1..].into()),
                    _ if a.starts_with('*') && a.len() > 1 => Tok::Rest(a[1..].into()),
                    _ => match a.parse::<i64>() {
                        Ok(n) => Tok::Int(n),
                        Err(_) => Tok::Sym(a),
                    },
                })
            }
        }
    }
    Ok(out)
}

pub fn parse(toks: &[Tok]) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    let mut p = 0;

    while p < toks.len() {
        out.push(parse_top(toks, &mut p)?);
    }

    Ok(out)
}

fn parse_top(t: &[Tok], p: &mut usize) -> Result<Item, String> {
    if let [Tok::Sym(s), Tok::Str(path), ..] = &t[*p..]
        && s == "import"
    {
        *p += 2;
        return Ok(Item::Import(path.clone()));
    }
    if matches!(t.get(*p), Some(Tok::Sym(s)) if s == "extract") {
        *p += 1;
        return Ok(Item::Extract(parse_atom(t, p)?));
    }
    Ok(Item::Form(parse_expr(t, p)?))
}

fn parse_expr(t: &[Tok], p: &mut usize) -> Result<Expr, String> {
    let lhs = parse_arrow(t, p)?;
    if matches!(t.get(*p), Some(Tok::Fat)) {
        *p += 1;
        Ok(Expr::Cascade(Box::new(lhs), Box::new(parse_expr(t, p)?)))
    } else {
        Ok(lhs)
    }
}

fn parse_arrow(t: &[Tok], p: &mut usize) -> Result<Expr, String> {
    let first = parse_eq(t, p)?;
    let mut steps = Vec::new();
    while let Some(op @ (Tok::Right | Tok::Left | Tok::Bi)) = t.get(*p) {
        *p += 1;
        steps.push((op.clone(), parse_eq(t, p)?));
    }
    Ok(if steps.is_empty() {
        first
    } else {
        Expr::Arrow(Box::new(first), steps)
    })
}

fn parse_eq(t: &[Tok], p: &mut usize) -> Result<Expr, String> {
    let mut items = vec![parse_atom(t, p)?];
    while matches!(t.get(*p), Some(Tok::Tilde)) {
        *p += 1;
        items.push(parse_atom(t, p)?);
    }
    Ok(if items.len() == 1 {
        items.pop().unwrap()
    } else {
        Expr::Eq(items)
    })
}

fn parse_atom(t: &[Tok], p: &mut usize) -> Result<Expr, String> {
    let tok = t.get(*p).ok_or("unexpected EOF")?.clone();
    *p += 1;
    match tok {
        Tok::LParen => {
            let mut xs = Vec::new();
            while !matches!(t.get(*p), Some(Tok::RParen) | None) {
                xs.push(parse_atom(t, p)?);
            }
            if !matches!(t.get(*p), Some(Tok::RParen)) {
                return Err("expected ')'".into());
            }
            *p += 1;
            Ok(Expr::Call(xs))
        }
        Tok::LBrack => Ok(Expr::And(parse_list(t, p, &Tok::RBrack)?)),
        Tok::LBrace => Ok(Expr::Or(parse_list(t, p, &Tok::RBrace)?)),
        Tok::Int(n) => Ok(Expr::Int(n)),
        Tok::Tag(s) => Ok(Expr::Tag(s)),
        Tok::Rest(s) => Ok(Expr::Rest(s)),
        Tok::Sym(s) => Ok(Expr::Sym(s)),
        _ => Err(format!("unexpected token {tok:?}")),
    }
}

fn parse_list(t: &[Tok], p: &mut usize, end: &Tok) -> Result<Vec<Expr>, String> {
    let mut xs = Vec::new();
    while t.get(*p) != Some(end) {
        xs.push(parse_expr(t, p)?);
        if matches!(t.get(*p), Some(Tok::Comma)) {
            *p += 1;
        } else {
            break;
        }
    }
    if t.get(*p) != Some(end) {
        return Err(format!("expected {end:?}"));
    }
    *p += 1;
    Ok(xs)
}
