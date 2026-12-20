use std::{env, fs, process};

fn main() {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: olu <source-file>");
        process::exit(2);
    };

    if args.next().is_some() {
        eprintln!("error: this first version accepts one source file");
        process::exit(2);
    }

    let source = fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("error: could not read '{path}': {error}");
        process::exit(1);
    });

    let tokens = olussembly::lex(&source).unwrap_or_else(|error| {
        eprintln!("lexer error: {error}");
        process::exit(1);
    });

    match olussembly::parse(&tokens) {
        Ok(program) => {
            println!("Parsed OLUSSEMBLY program '{}'.", program.name);
            println!("Sections: {}", program.sections.len());
            println!("Functions: {}", program.functions.len());
            println!("MAIN block: {}", if program.main.is_some() { "yes" } else { "no" });
            println!("Explicit entry: {}", program.entry.as_deref().unwrap_or("(automatic)"));
        }
        Err(error) => {
            eprintln!("parser error: {error}");
            process::exit(1);
        }
    }
}
