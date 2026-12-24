use crate::ast::{Token, TokenInfo};

pub struct Lexer {
    input: Vec<char>,
    position: usize, //current position in input
    read_position: usize,// Current reading position (after the current char) 
    ch: Option<char>, //current char under examination
    line: usize, //Current line number
    column: usize, //Current column number
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: None,
            line: 1,
            column: 0,
        };
        lexer.read_char();
        lexer
    }
    // read the next character and advance position
    fn read_char(&mut self){
        if self.read_position >= self.input.len() {
            self.ch = None;
        } else {
            self.ch = Some(self.input[self.read_position]);
        }
        self.position = self.read_position;
        self.read_position += 1;
        self.column += 1;
        
    }

    // peak at the next char withouth advancing 
    fn peek_char(&self) -> Option<char> {
        if self.read_position >= self.input.len() {
            None 
        } else {
            Some(self.input[self.read_position])
        }
    }

    //Main Tokenization method 
    pub fn tokenize(&mut self) -> Result<Vec<TokenInfo>, String> {
        let mut tokens = Vec::new()
    }
    
}
