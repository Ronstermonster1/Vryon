use crate::ast::{Token, TokenInfo};

pub struct Lexer {
    input: Vec<char>,
    Position: usize, //current position in input
    read_position: usize,// Current reading position (after the current char) 
    ch: Option<char>, //current char under examination
    line: usize, //Current line number
    column: usize, //Current column number
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            Position: 0,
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
    }

    // peak at the next char withouth advancing 
    fn peek_char(&self) -> Option<char> {
        
    }
    
}
