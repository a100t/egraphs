pub mod dsl;

use dsl::{Item, lex, normalize, parse};
use std::fs;
use std::io::{self, IsTerminal};

fn main() -> Result<(), String> {
    let src = match fs::read_to_string("main.eg") {
        Ok(src) => src,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if io::stdin().is_terminal() {
                eprintln!("No main.eg found. Create it or pipe DSL input to stdin.");
                return Ok(());
            }
            io::read_to_string(io::stdin()).map_err(|e| format!("stdin: {e}"))?
        }
        Err(e) => return Err(format!("main.eg: {e}")),
    };

    let toks = lex(&src)?;
    let items = normalize(parse(&toks)?);

    for item in items {
        match item {
            Item::Import(path) => println!("Import file: {path}"),
            Item::Extract(target) => println!("Extract target: {target:?}"),
            Item::Form(expr) => println!("Rule/Expr: {expr:?}"),
        }
    }

    Ok(())
}
