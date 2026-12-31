use crate::ast::{BinaryOp, Expr, Statement, UnaryOp};
use crate::lexer::{LexError, Token, TokenKind};
use crate::span::Span;

#[derive(Clone, Debug)]
pub struct ParseError {
    pub span: Span,
    pub message: String,
}

pub fn parse(tokens: &[Token]) -> Result<Vec<Statement>, ParseError> {
    Parser {
        tokens,
        index: 0,
        function_depth: 0,
    }
    .parse_program()
}

struct Parser<'a> {
    tokens: &'a [Token],
    index: usize,
    function_depth: usize,
}

impl Parser<'_> {
    fn parse_program(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut statements = Vec::new();
        while !self.check(TokenKind::Eof) {
            statements.push(self.statement()?);
        }
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Statement, ParseError> {
        if self.check(TokenKind::Let) {
            self.advance();
            let name = self.identifier("expected variable name")?;
            self.consume(TokenKind::Assign, "expected '=' after variable name")?;
            let expr = self.expression()?;
            self.consume(
                TokenKind::Semicolon,
                "expected ';' after variable declaration",
            )?;
            Ok(Statement::Let { name, expr })
        } else if self.check(TokenKind::Fn) {
            self.advance();
            let name = self.identifier("expected function name")?;
            self.consume(TokenKind::LeftParen, "expected '(' after function name")?;
            let mut params = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    params.push(self.identifier("expected parameter name")?);
                    if !self.check(TokenKind::Comma) {
                        break;
                    }
                    self.advance();
                }
            }
            self.consume(TokenKind::RightParen, "expected ')' after parameters")?;
            self.function_depth += 1;
            let body = self.block()?;
            self.function_depth -= 1;
            Ok(Statement::Function { name, params, body })
        } else if self.check(TokenKind::If) {
            self.advance();
            let condition = self.expression()?;
            let then_branch = self.block()?;
            let else_branch = if self.check(TokenKind::Else) {
                self.advance();
                if self.check(TokenKind::If) {
                    Some(vec![self.statement()?])
                } else {
                    Some(self.block()?)
                }
            } else {
                None
            };
            Ok(Statement::If {
                condition,
                then_branch,
                else_branch,
            })
        } else if self.check(TokenKind::While) {
            self.advance();
            let condition = self.expression()?;
            let body = self.block()?;
            Ok(Statement::While { condition, body })
        } else if self.check(TokenKind::Return) {
            let span = self.current().span;
            self.advance();
            let expr = if self.check(TokenKind::Semicolon) {
                None
            } else {
                Some(self.expression()?)
            };
            self.consume(TokenKind::Semicolon, "expected ';' after return")?;
            if self.function_depth == 0 {
                return Err(ParseError {
                    span,
                    message: "return outside function".to_string(),
                });
            }
            Ok(Statement::Return(expr))
        } else if self.check(TokenKind::LeftBrace) {
            Ok(Statement::Block(self.block()?))
        } else {
            let expr = self.expression()?;
            if let (Expr::Identifier(name), true) = (&expr, self.check(TokenKind::Assign)) {
                self.advance();
                let value = self.expression()?;
                self.consume(TokenKind::Semicolon, "expected ';' after assignment")?;
                Ok(Statement::Assign {
                    name: name.clone(),
                    expr: value,
                })
            } else {
                self.consume(TokenKind::Semicolon, "expected ';' after expression")?;
                Ok(Statement::Expr(expr))
            }
        }
    }

    fn block(&mut self) -> Result<Vec<Statement>, ParseError> {
        self.consume(TokenKind::LeftBrace, "expected '{'")?;
        let mut statements = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.check(TokenKind::Eof) {
                return Err(self.error("expected '}'"));
            }
            statements.push(self.statement()?);
        }
        self.advance();
        Ok(statements)
    }

    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.and()?;
        while self.check(TokenKind::Or) {
            let span = self.advance().span;
            expr = Expr::Binary {
                left: Box::new(expr),
                op: BinaryOp::Or,
                right: Box::new(self.and()?),
                span,
            };
        }
        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.equality()?;
        while self.check(TokenKind::And) {
            let span = self.advance().span;
            expr = Expr::Binary {
                left: Box::new(expr),
                op: BinaryOp::And,
                right: Box::new(self.equality()?),
                span,
            };
        }
        Ok(expr)
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.comparison()?;
        while matches!(
            self.current().kind,
            TokenKind::EqualEqual | TokenKind::NotEqual
        ) {
            let token = self.advance();
            let op = if token.kind == TokenKind::EqualEqual {
                BinaryOp::Equal
            } else {
                BinaryOp::NotEqual
            };
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(self.comparison()?),
                span: token.span,
            };
        }
        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.term()?;
        while matches!(
            self.current().kind,
            TokenKind::Less | TokenKind::LessEqual | TokenKind::Greater | TokenKind::GreaterEqual
        ) {
            let token = self.advance();
            let op = match token.kind {
                TokenKind::Less => BinaryOp::Less,
                TokenKind::LessEqual => BinaryOp::LessEqual,
                TokenKind::Greater => BinaryOp::Greater,
                TokenKind::GreaterEqual => BinaryOp::GreaterEqual,
                _ => unreachable!(),
            };
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(self.term()?),
                span: token.span,
            };
        }
        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.factor()?;
        while matches!(self.current().kind, TokenKind::Plus | TokenKind::Minus) {
            let token = self.advance();
            let op = if token.kind == TokenKind::Plus {
                BinaryOp::Add
            } else {
                BinaryOp::Subtract
            };
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(self.factor()?),
                span: token.span,
            };
        }
        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.unary()?;
        while matches!(
            self.current().kind,
            TokenKind::Star | TokenKind::Slash | TokenKind::Percent
        ) {
            let token = self.advance();
            let op = match token.kind {
                TokenKind::Star => BinaryOp::Multiply,
                TokenKind::Slash => BinaryOp::Divide,
                TokenKind::Percent => BinaryOp::Modulo,
                _ => unreachable!(),
            };
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(self.unary()?),
                span: token.span,
            };
        }
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if matches!(self.current().kind, TokenKind::Bang | TokenKind::Minus) {
            let token = self.advance();
            let op = if token.kind == TokenKind::Bang {
                UnaryOp::Not
            } else {
                UnaryOp::Negate
            };
            return Ok(Expr::Unary {
                op,
                expr: Box::new(self.unary()?),
                span: token.span,
            });
        }
        self.call()
    }

    fn call(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.primary()?;
        while self.check(TokenKind::LeftParen) {
            let left = self.advance();
            let mut args = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    args.push(self.expression()?);
                    if !self.check(TokenKind::Comma) {
                        break;
                    }
                    self.advance();
                }
            }
            self.consume(TokenKind::RightParen, "expected ')' after arguments")?;
            expr = Expr::Call {
                callee: Box::new(expr),
                args,
                span: left.span,
            };
        }
        Ok(expr)
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let token = self.advance();
        match token.kind {
            TokenKind::Int => token
                .lexeme
                .parse::<i64>()
                .map(Expr::Int)
                .map_err(|_| ParseError {
                    span: token.span,
                    message: "integer literal out of range".to_string(),
                }),
            TokenKind::Float => {
                token
                    .lexeme
                    .parse::<f64>()
                    .map(Expr::Float)
                    .map_err(|_| ParseError {
                        span: token.span,
                        message: "invalid float literal".to_string(),
                    })
            }
            TokenKind::String => Ok(Expr::String(token.lexeme.clone())),
            TokenKind::True => Ok(Expr::Bool(true)),
            TokenKind::False => Ok(Expr::Bool(false)),
            TokenKind::Nil => Ok(Expr::Nil),
            TokenKind::Identifier => Ok(Expr::Identifier(token.lexeme.clone())),
            TokenKind::LeftParen => {
                let expr = self.expression()?;
                self.consume(TokenKind::RightParen, "expected ')' after expression")?;
                Ok(expr)
            }
            _ => Err(ParseError {
                span: token.span,
                message: "expected expression".to_string(),
            }),
        }
    }

    fn identifier(&mut self, message: &str) -> Result<String, ParseError> {
        if self.check(TokenKind::Identifier) {
            let name = self.current().lexeme.clone();
            self.index += 1;
            Ok(name)
        } else {
            Err(self.error(message))
        }
    }

    fn consume(&mut self, kind: TokenKind, message: &str) -> Result<Token, ParseError> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(self.error(message))
        }
    }

    fn check(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if self.index < self.tokens.len() {
            self.index += 1;
        }
        token
    }

    fn current(&self) -> &Token {
        &self.tokens[self.index.min(self.tokens.len().saturating_sub(1))]
    }

    fn error(&self, message: &str) -> ParseError {
        ParseError {
            span: self.current().span,
            message: message.to_string(),
        }
    }
}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> Self {
        ParseError {
            span: error.span,
            message: error.message,
        }
    }
}
