use crate::ast::*;
use crate::lexer::token::{self, *};

pub struct Parser {
    tokens: Vec<TokenInfo>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<TokenInfo>) ->Self {
        Parser {tokens, current: 0}
    }
    //Parse the entire program
    pub fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            statements.push(self.parse_statement()?);

        }
        Ok(statements)
    }
    //Statements 
    fn parse_statement(&mut self) ->Result<Stmt, String> {
        match &self.peek().token {
            Token::Make => self.parse_make(),
            _ => self.parse
        }
    }

    fn parse_make(&mut self) -> Result<Stmt, String> {
        self.consume(Token::Make, "Expected 'make'")?;

        let scope = self.parse_scope()?;
        let mutability = self.parse_mutability()?;
        
        let name = if let Token::Identifier(n) = &self.peek().token {
            let name = n.clone();
            self.advance();
            name
        } else {
            return Err(self.error("Expected identifier"));
        }

    }

    fn parse_expression_statement(&mut self) -> Result<Stmt, String> {
        let expr = self.parse_expression()?;
        self.consume(Token::Semicolon, "Expected ';' after expression")?;
        Ok(Stmt::Expression(expr))
    }

    //Expressions (with precedence)

    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, String> {
        let expr = self.parse_or()?;

        if self.matches(&Token::Eq)

    }

    //Helper methods

    fn matches(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn match_tokens(&mut self, tokens: &[Token]) ->Option<Token> {
        for token in tokens {
            if self.check(token) {
                let matched = self.peek().token.clone();
                self.advance();
                return Some(matched);
            }
        }
        None
    }
    fn check(&self, token: &Token) ->bool {
        if self.is_at_end() {
            return false;
        }
        std::mem::discriminant(&self.peek().token) == std::mem::discriminant(token)
    }
    fn advance (&mut self) {
        if !self.is_at_end() {
            self.current += 1;
        }
    }
    fn is_at_end(&self) ->bool {
        matches!(self.peek().token, Token::Eof)
    }
    fn peek(&self) -> &TokenInfo {
        &self.tokens[self.current]
    }
    fn consume(&mut self, token: Token, message: &str) -> Result<(), String> {
        if self.check(&token) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }
    fn error(&self, message: &str) -> String {
        let token_info = self.peek();
        format!("{} at line {}, column{}", message, token_info.line, token_info.column)
    }
    fn parse_scope(&mut self) -> Result<Scope, String> {
        match &self.peek().token {
            Token::Pub => {
                self.advance();
                Ok(Scope::Public)
            }
            Token::Local => {
                self.advance();
                Ok(Scope::Local)
            }
            Token::Protected => {
                self.advance();
                Ok(Scope::Protected)
            }
            _ => Err(self.error("Expected Scope")),
        }
    }
    fn parse_mutability(&mut self) ->Result<Mutability, String> {
        match &self.peek().token {
            Token::Mut => {
                self.advance();
                Ok(Mutability::Mutable)
            }
            Token::Constant => {
                self.advance();
                Ok(Mutability::Constant)
            }
            _ => Err(self.error("Expected Mutability")),
        }
    }
}