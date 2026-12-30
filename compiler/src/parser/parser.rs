use crate::lexer::token::Token::Type;
use crate::parser::ast::*;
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
            return Err(self.error("Expected Identifier"));
        };

        self.consume(Token::LeftParen, "Expected '(' before type ")?;

        let type_anotation = self.parse_type()?;

        self.consume(Token::RightParen, "Expected ')' after type")?;

        match &mutability {
            Mutability::Mutable => {
                self.consume(Token::MutInitialise, "Expected ':=' for mutable variable",)?;
            }
            Mutability::Constant => {
                self.consume(Token::ConstInitialise, "Expected '::' for constant variable",)?;
            }
        }

        let value = self.parse_assignment()?;

        self.consume(Token::Semicolon, "Expected ';' after variable decleration")?;

        Ok(Stmt::Make {name, scope, mutability, type_annotation: Some(type_anotation), value,})
    }
    fn parse_fn(&mut self) -> Result<Stmt, String> {

    }
    fn parse_struct(&mut self) -> Result<Stmt, String> {

    } 
    fn parse_enum(&mut self) -> Result<Stmt, String> {

    }
    fn parse_trait(&mut self) -> Result<Stmt, String> {

    }
    fn parse_implement(&mut self) ->Result<Stmt, String> {

    }
    fn parse_event(&mut self) -> Result<Stmt, String> {

    }
    fn parse_if(&mut self) -> Result<Stmt, String> {

    }
    fn parse_while(&mut self) -> Result<Stmt, String> {

    }
    fn parse_for(&mut self) -> Result<Stmt, String> {

    }
    fn parse_return(&mut self) -> Result<Stmt, String> {

    }
    fn parse_break(&mut self) -> Result<Stmt, String> {

    }
    fn parse_continue(&mut self) -> Result<Stmt, String> {

    }
    fn parse_loop(&mut self) -> Result<Stmt, String> {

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

        if self.matches(&Token::Assign) {
            if let Expr::Identifier(name) = expr {
                let value = Box::new(self.parse_assignment()?);
                return Ok(Expr::Assign { name, value });
            } else {
                return Err(self.error("Invalid assignment target"));
            }
        }
        Ok(expr)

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
    fn parse_type(&mut self) ->Result<Types, String> {
        match &self.peek().token {
            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();
                match name.as_str() {
                    "int" => Ok(Types::Int),
                    "float" => Ok(Types::Float),
                    "bool" => Ok(Types::Bool),
                    "str" | "string" => Ok(Types::String),
                    "char" => Ok(Types::Char),
                    "void" => Ok(Types::Void),
                    _ => Ok(Types::Named(name)),
                }
            }
            _ => Err(self.error("Expected A type")),
        }
    }
}