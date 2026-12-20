use std::fmt;

use crate::lexer::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub sections: Vec<Section>,
    pub functions: Vec<Function>,
    pub main: Option<Vec<Vec<Token>>>,
    pub entry: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub lines: Vec<Vec<Token>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub body: Vec<Vec<Token>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

impl std::error::Error for ParseError {}

#[derive(Clone, Copy)]
enum Block {
    Function(usize),
    Main,
}

fn identifier(token: &Token) -> Option<&str> {
    match &token.kind {
        TokenKind::Identifier(value) => Some(value),
        _ => None,
    }
}

fn keyword(line: &[Token], word: &str) -> bool {
    line.first()
        .and_then(identifier)
        .is_some_and(|value| value.eq_ignore_ascii_case(word))
}

fn error(message: impl Into<String>, line: &[Token]) -> ParseError {
    let token = line.first();
    ParseError {
        message: message.into(),
        line: token.map_or(1, |t| t.line),
        column: token.map_or(1, |t| t.column),
    }
}

pub fn parse(tokens: &[Token]) -> Result<Program, ParseError> {
    let mut lines: Vec<Vec<Token>> = Vec::new();
    let mut current = Vec::new();

    for token in tokens {
        if token.kind == TokenKind::Newline {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
        } else {
            current.push(token.clone());
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }

    let mut program_name = None;
    let mut sections: Vec<Section> = Vec::new();
    let mut functions: Vec<Function> = Vec::new();
    let mut main_body: Option<Vec<Vec<Token>>> = None;
    let mut entry: Option<String> = None;
    let mut active_section: Option<usize> = None;
    let mut active_block: Option<Block> = None;

    for line in &lines {
        if program_name.is_none() {
            if !keyword(line, "PROGRAM") || line.len() != 2 {
                return Err(error("expected 'PROGRAM <name>' as the first declaration", line));
            }
            let Some(name) = identifier(&line[1]) else {
                return Err(error("program name must be an identifier", line));
            };
            program_name = Some(name.to_string());
            continue;
        }

        if keyword(line, "SECTION") {
            if active_block.is_some() {
                return Err(error("cannot start a section inside a function or MAIN block", line));
            }
            if line.len() != 2 {
                return Err(error("expected 'SECTION <name>'", line));
            }
            let Some(name) = identifier(&line[1]) else {
                return Err(error("section name must be an identifier", line));
            };
            sections.push(Section { name: name.to_string(), lines: Vec::new() });
            active_section = Some(sections.len() - 1);
            continue;
        }

        if keyword(line, "FUNCTION") {
            if active_block.is_some() {
                return Err(error("nested function or MAIN blocks are not allowed", line));
            }
            if line.len() != 2 {
                return Err(error("expected 'FUNCTION <name>'", line));
            }
            let Some(name) = identifier(&line[1]) else {
                return Err(error("function name must be an identifier", line));
            };
            if functions.iter().any(|f| f.name == name) {
                return Err(error(format!("duplicate function '{name}'"), line));
            }
            functions.push(Function { name: name.to_string(), body: Vec::new() });
            active_block = Some(Block::Function(functions.len() - 1));
            continue;
        }

        if keyword(line, "ENDFUNCTION") {
            match active_block {
                Some(Block::Function(_)) => active_block = None,
                _ => return Err(error("'ENDFUNCTION' without an open FUNCTION", line)),
            }
            continue;
        }

        if keyword(line, "MAIN") {
            if active_block.is_some() {
                return Err(error("nested function or MAIN blocks are not allowed", line));
            }
            if line.len() != 1 {
                return Err(error("'MAIN' does not take arguments", line));
            }
            if main_body.is_some() {
                return Err(error("only one MAIN block is allowed", line));
            }
            main_body = Some(Vec::new());
            active_block = Some(Block::Main);
            continue;
        }

        if keyword(line, "ENDMAIN") {
            match active_block {
                Some(Block::Main) => active_block = None,
                _ => return Err(error("'ENDMAIN' without an open MAIN block", line)),
            }
            continue;
        }

        if keyword(line, "ENTRY") {
            if active_block.is_some() {
                return Err(error("ENTRY must be declared outside a function or MAIN block", line));
            }
            if line.len() != 2 {
                return Err(error("expected 'ENTRY <function-name>'", line));
            }
            let Some(name) = identifier(&line[1]) else {
                return Err(error("entry target must be an identifier", line));
            };
            if entry.replace(name.to_string()).is_some() {
                return Err(error("ENTRY may only be declared once", line));
            }
            continue;
        }

        match active_block {
            Some(Block::Function(index)) => functions[index].body.push(line.clone()),
            Some(Block::Main) => main_body.as_mut().expect("MAIN body exists").push(line.clone()),
            None => {
                let Some(index) = active_section else {
                    return Err(error("content must appear inside a SECTION, FUNCTION, or MAIN block", line));
                };
                sections[index].lines.push(line.clone());
            }
        }
    }

    if let Some(block) = active_block {
        let message = match block {
            Block::Function(index) => format!("FUNCTION '{}' is missing ENDFUNCTION", functions[index].name),
            Block::Main => "MAIN block is missing ENDMAIN".into(),
        };
        return Err(ParseError { message, line: 1, column: 1 });
    }

    let name = program_name.ok_or_else(|| ParseError {
        message: "missing PROGRAM declaration".into(),
        line: 1,
        column: 1,
    })?;

    if let Some(entry_name) = &entry {
        if !functions.iter().any(|function| &function.name == entry_name) {
            return Err(ParseError {
                message: format!("ENTRY target '{entry_name}' is not a declared function"),
                line: 1,
                column: 1,
            });
        }
    }

    Ok(Program { name, sections, functions, main: main_body, entry })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    #[test]
    fn parses_program_sections_and_functions() {
        let source = "PROGRAM Demo\nSECTION CODE\nFUNCTION start\nRET\nENDFUNCTION\nENTRY start\n";
        let program = parse(&lex(source).unwrap()).unwrap();
        assert_eq!(program.name, "Demo");
        assert_eq!(program.sections[0].name, "CODE");
        assert_eq!(program.functions[0].name, "start");
        assert_eq!(program.entry.as_deref(), Some("start"));
    }

    #[test]
    fn rejects_unclosed_function() {
        let source = "PROGRAM Demo\nSECTION CODE\nFUNCTION start\nRET\n";
        assert!(parse(&lex(source).unwrap()).is_err());
    }

    #[test]
    fn parses_main_block() {
        let source = "PROGRAM Demo\nSECTION CODE\nMAIN\nRET\nENDMAIN\n";
        let program = parse(&lex(source).unwrap()).unwrap();
        assert!(program.main.is_some());
    }
}
