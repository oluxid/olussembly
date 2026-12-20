use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Number(String),
    StringLiteral(String),
    Colon,
    Comma,
    LeftBracket,
    RightBracket,
    Plus,
    Star,
    Newline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

impl std::error::Error for LexError {}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < chars.len() {
        let ch = chars[i];

        if ch == '\n' {
            tokens.push(Token { kind: TokenKind::Newline, line, column });
            i += 1;
            line += 1;
            column = 1;
            continue;
        }

        if ch.is_whitespace() {
            i += 1;
            column += 1;
            continue;
        }

        if ch == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                column += 1;
            }
            continue;
        }

        let start_column = column;

        let punctuation = match ch {
            ':' => Some(TokenKind::Colon),
            ',' => Some(TokenKind::Comma),
            '[' => Some(TokenKind::LeftBracket),
            ']' => Some(TokenKind::RightBracket),
            '+' => Some(TokenKind::Plus),
            '*' => Some(TokenKind::Star),
            _ => None,
        };

        if let Some(kind) = punctuation {
            tokens.push(Token { kind, line, column });
            i += 1;
            column += 1;
            continue;
        }

        if ch == '"' {
            i += 1;
            column += 1;
            let mut value = String::new();
            let mut closed = false;

            while i < chars.len() {
                match chars[i] {
                    '"' => {
                        i += 1;
                        column += 1;
                        closed = true;
                        break;
                    }
                    '\\' => {
                        i += 1;
                        column += 1;
                        let Some(escaped) = chars.get(i).copied() else {
                            break;
                        };
                        let decoded = match escaped {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '"' => '"',
                            '\\' => '\\',
                            other => other,
                        };
                        value.push(decoded);
                        i += 1;
                        column += 1;
                    }
                    '\n' => {
                        return Err(LexError {
                            message: "newline in string literal".into(),
                            line,
                            column,
                        });
                    }
                    other => {
                        value.push(other);
                        i += 1;
                        column += 1;
                    }
                }
            }

            if !closed {
                return Err(LexError {
                    message: "unterminated string literal".into(),
                    line,
                    column: start_column,
                });
            }

            tokens.push(Token {
                kind: TokenKind::StringLiteral(value),
                line,
                column: start_column,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
                column += 1;
            }
            let value: String = chars[start..i].iter().collect();
            tokens.push(Token {
                kind: TokenKind::Number(value),
                line,
                column: start_column,
            });
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' || ch == '.' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric()
                    || matches!(chars[i], '_' | '.' | '$'))
            {
                i += 1;
                column += 1;
            }
            let value: String = chars[start..i].iter().collect();
            tokens.push(Token {
                kind: TokenKind::Identifier(value),
                line,
                column: start_column,
            });
            continue;
        }

        return Err(LexError {
            message: format!("unexpected character {ch:?}"),
            line,
            column,
        });
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_identifiers_numbers_and_punctuation() {
        let tokens = lex("MOV RAX, [RBX + 8]").unwrap();
        assert_eq!(tokens.len(), 8);
        assert_eq!(tokens[0].kind, TokenKind::Identifier("MOV".into()));
        assert_eq!(tokens[1].kind, TokenKind::Identifier("RAX".into()));
        assert_eq!(tokens[2].kind, TokenKind::Comma);
        assert_eq!(tokens[3].kind, TokenKind::LeftBracket);
        assert_eq!(tokens[4].kind, TokenKind::Identifier("RBX".into()));
        assert_eq!(tokens[5].kind, TokenKind::Plus);
        assert_eq!(tokens[6].kind, TokenKind::Number("8".into()));
        assert_eq!(tokens[7].kind, TokenKind::RightBracket);
    }

    #[test]
    fn ignores_line_comments() {
        let tokens = lex("MOV RAX, 1 // comment\nRET").unwrap();
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Newline));
        assert_eq!(tokens.last().unwrap().kind, TokenKind::Identifier("RET".into()));
    }

    #[test]
    fn reports_unterminated_strings() {
        assert!(lex("DB \"unfinished").is_err());
    }
}
