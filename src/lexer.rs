use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenKind {
    Let,
    Fn,
    If,
    Else,
    While,
    Return,
    And,
    Or,
    True,
    False,
    Nil,
    Identifier,
    Int,
    Float,
    String,
    Equal,
    EqualEqual,
    NotEqual,
    Bang,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Semicolon,
    Comma,
    Assign,
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LexError {
    pub span: Span,
    pub message: String,
}

pub fn lex(input: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    let mut line = 1;
    let mut column = 1;

    while index < chars.len() {
        let ch = chars[index];
        if ch.is_ascii_whitespace() {
            if ch == '\n' {
                line += 1;
                column = 1;
            } else if ch == '\r' {
                if chars.get(index + 1) == Some(&'\n') {
                    index += 1;
                }
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
            index += 1;
            continue;
        }

        if ch == '/' && chars.get(index + 1) == Some(&'/') {
            while index < chars.len() && chars[index] != '\n' && chars[index] != '\r' {
                index += 1;
                column += 1;
            }
            continue;
        }

        let span = Span::new(line, column);

        if ch == '"' {
            let mut value = String::new();
            index += 1;
            column += 1;
            let mut closed = false;
            while index < chars.len() {
                let current = chars[index];
                if current == '"' {
                    index += 1;
                    column += 1;
                    closed = true;
                    break;
                }
                if current == '\n' || current == '\r' {
                    return Err(LexError {
                        span,
                        message: "unterminated string".to_string(),
                    });
                }
                if current == '\\' {
                    index += 1;
                    column += 1;
                    if index >= chars.len() {
                        return Err(LexError {
                            span,
                            message: "unterminated string".to_string(),
                        });
                    }
                    let escaped = chars[index];
                    let decoded = match escaped {
                        'n' => '\n',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        _ => {
                            return Err(LexError {
                                span: Span::new(line, column),
                                message: format!("invalid escape \\{escaped}"),
                            })
                        }
                    };
                    value.push(decoded);
                    index += 1;
                    column += 1;
                } else {
                    value.push(current);
                    index += 1;
                    column += 1;
                }
            }
            if !closed {
                return Err(LexError {
                    span,
                    message: "unterminated string".to_string(),
                });
            }
            tokens.push(Token {
                kind: TokenKind::String,
                lexeme: value,
                span,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let start = index;
            let start_column = column;
            while index < chars.len() && chars[index].is_ascii_digit() {
                index += 1;
                column += 1;
            }
            if chars.get(index) == Some(&'.')
                && chars
                    .get(index + 1)
                    .is_some_and(|next| next.is_ascii_digit())
            {
                index += 1;
                column += 1;
                while index < chars.len() && chars[index].is_ascii_digit() {
                    index += 1;
                    column += 1;
                }
                let text: String = chars[start..index].iter().collect();
                tokens.push(Token {
                    kind: TokenKind::Float,
                    lexeme: text,
                    span: Span::new(line, start_column),
                });
            } else {
                let text: String = chars[start..index].iter().collect();
                tokens.push(Token {
                    kind: TokenKind::Int,
                    lexeme: text,
                    span: Span::new(line, start_column),
                });
            }
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = index;
            let start_column = column;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || chars[index] == '_')
            {
                index += 1;
                column += 1;
            }
            let text: String = chars[start..index].iter().collect();
            let kind = match text.as_str() {
                "let" => TokenKind::Let,
                "fn" => TokenKind::Fn,
                "如果" => TokenKind::If,
                "否则" => TokenKind::Else,
                "当" => TokenKind::While,
                "返回" => TokenKind::Return,
                "且" => TokenKind::And,
                "或" => TokenKind::Or,
                "true" => TokenKind::True,
                "false" => TokenKind::False,
                "nil" => TokenKind::Nil,
                _ => TokenKind::Identifier,
            };
            tokens.push(Token {
                kind,
                lexeme: text,
                span: Span::new(line, start_column),
            });
            continue;
        }

        if ch == '\u{6253}' && chars.get(index + 1) == Some(&'\u{5370}') {
            tokens.push(Token {
                kind: TokenKind::Identifier,
                lexeme: "打印".to_string(),
                span,
            });
            index += 2;
            column += 2;
            continue;
        }

        let two = chars.get(index + 1).map(|next| (ch, *next));
        let (kind, width) = match two {
            Some(('=', '=')) => (TokenKind::EqualEqual, 2),
            Some(('!', '=')) => (TokenKind::NotEqual, 2),
            Some(('<', '=')) => (TokenKind::LessEqual, 2),
            Some(('>', '=')) => (TokenKind::GreaterEqual, 2),
            _ => match ch {
                '=' => (TokenKind::Assign, 1),
                '!' => (TokenKind::Bang, 1),
                '<' => (TokenKind::Less, 1),
                '>' => (TokenKind::Greater, 1),
                '+' => (TokenKind::Plus, 1),
                '-' => (TokenKind::Minus, 1),
                '*' => (TokenKind::Star, 1),
                '/' => (TokenKind::Slash, 1),
                '%' => (TokenKind::Percent, 1),
                '(' => (TokenKind::LeftParen, 1),
                ')' => (TokenKind::RightParen, 1),
                '{' => (TokenKind::LeftBrace, 1),
                '}' => (TokenKind::RightBrace, 1),
                ';' => (TokenKind::Semicolon, 1),
                ',' => (TokenKind::Comma, 1),
                _ => {
                    return Err(LexError {
                        span,
                        message: format!("unexpected character '{ch}'"),
                    })
                }
            },
        };
        tokens.push(Token {
            kind,
            lexeme: chars[index..index + width].iter().collect(),
            span,
        });
        index += width;
        column += width;
    }
    tokens.push(Token {
        kind: TokenKind::Eof,
        lexeme: String::new(),
        span: Span::new(line, column),
    });
    Ok(tokens)
}
