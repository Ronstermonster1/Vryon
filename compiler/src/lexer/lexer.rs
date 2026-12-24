use super::token::{Token, TokenInfo};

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
            column: 1,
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
    fn peek_char_ahead(&self, distance: usize) ->option<char> {
        self.input.get(self.position + distance).copied()
    }

    //Main Tokenization method 
    pub fn tokenize(&mut self) -> Result<Vec<TokenInfo>, String> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace_and_comments();

            let token_line = self.line;
            let token_column = self.column;

            let token = match self.ch {
                None => Token::Eof,
                
                // Single-character tokens
                Some('(') => {
                    self.read_char();
                    Token::LeftParen
                }
                Some(')') => {
                    self.read_char();
                    Token::RightParen
                }
                Some('{') => {
                    self.read_char();
                    Token::LeftBrace
                }
                Some('}') => {
                    self.read_char();
                    Token::RightBrace
                }
                Some('[') => {
                    self.read_char();
                    Token::LeftBracket
                }
                Some(']') => {
                    self.read_char();
                    Token::RightBracket
                }
                Some(',') => {
                    self.read_char();
                    Token::Comma
                }
                Some(';') => {
                    self.read_char();
                    Token::Semicolon
                }
                Some('+') => {
                    self.read_char();
                    Token::Plus
                }
                Some('-') => {
                    self.read_char();
                    Token::Minus
                }
                Some('*') => {
                    self.read_char();
                    Token::Multiply
                }
                Some('/') => {
                    self.read_char();
                    Token::Slash
                }
                Some('%') => {
                    self.read_char();
                    Token::Percent
                }
                Some('<') => {
                    self.read_char();
                    Token::GreaterThan
                }
                Some('>') => {
                    self.read_char();
                    Token::LessThan
                }

                // one or two character tokens
                Some('=') => {
                    if self.peek_char() == Some('?') {
                        self.read_char();
                        self.read_char();
                        Token::EqualEqual
                    }
                }
                Some('!') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::NotEqual
                    }
                }
                Some('+') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::PlusAssign
                    }
                }
                Some('-') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::MinusAssign
                    }
                }
                Some('*') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::MultiplyAssign
                    }
                }
                Some('/') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::DivideAssign
                    }
                }
                 Some('%') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::RemainderAssign
                    }
                }
                Some('*') => {
                    if self.peek_char() == Some('*') && self.peek_char_ahead(2) == some('=') => {
                        self.read_char();
                        self.read_char();
                        self.read_char();
                        Token::PowerAssign
                    }
                }
                Some('&') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::BitWiseAndAssign
                    }
                }
                Some('\'') => {
                    if self.peek_char() == Some('|') && self.peek_char_ahead(2) == some('=') => {
                        self.read_char();
                        self.read_char();
                        self.read_char();
                        Token::BitWiseOrAssigns
                    }
                }

                Some(':') => {
                    if self.peek_char() == Some('=') {
                       self.read_char();
                       self.read_char();
                       Token::MutInitialise 
                    }
                }
                Some(':') => {
                    if self.peek_char() == Some(':') {
                        self.read_char();
                        self.read_char();
                        Token::ConstInitialise
                    }
                }
                Some('<') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::GreaterEqual
                    }
                }
                Some('>') => {
                    if self.peek_char() == Some('=') {
                        self.read_char();
                        self.read_char();
                        Token::LessEqual
                    }
                }
                Some('<') => {
                    if self.peek_char() == Some('=') && self.peek_char_ahead(2) == some('>') => {
                        self.read_char();
                        self.read_char();
                        self.read_char();
                        Token::ThreeWayCompare
                    }
                }
            }
        }
    }
    // Skip whitespace and comments
    fn skip_whitespace_and_comments(&mut self) {
        loop{
            match self.ch {
                Some(' ') | Some('\t') | Some('\r') => {
                    self.read_char();
                }
                Some('\n') => {
                    self.line += 1;
                    self.column = 0;
                    self.read_char();
                }
                Some('/') if self.peek_char() == Some('/') => {
                    //Line comment
                    while self.ch.is_some() && self.ch != Some('\n') {
                        self.read_char();
                    }
                }
                Some('/') if self.peek_char() == Some('*') => {
                    //block comment
                    self.read_char(); //consume /
                    self.read_char(); //consume *
                    while self.ch.is_some() {
                        if self.ch == Some('*') && self.peek_char() == Some('/') {
                            self.read_char(); // consume *
                            self.read_char(); //consume /
                            break;
                        }
                        if self.ch == Some('\n') {
                            self.line += 1;
                            self.column = 0;
                        }
                        self.read_char();
                    }
                }
                _ => break,
            }
        }

    }

    //Read a string literal
    fn read_string(&mut self) ->Result<Token, String> {
        self.reach_char(); // consume opening "
        let start_line = self.line;
        let mut value = String::new();

        
        while self.ch.is_some() && self.ch != Some('"') {
            if self.ch == Some('\\') {
                self.read_char();
                match self.ch {
                    Some('n') => value.push('\n'),
                    Some('t') => value.push('\t'),
                    Some('r') => value.push('\r'),
                    Some('\\') => value.push('\\'),
                    Some('"') => value.push('"'),
                    Some(c) => {
                        return Err(format!(
                            "Invalid escape sequence '\\{}' at line {}",
                            c, self.line
                        ));
                    }
                    None => {
                        return Err(format!("Unterminated string at line {}", start_line));
                    }
                }
                self.read_char();
            } else {
                if self.ch == Some('\n') {
                    self.line += 1;
                    self.column = 0;
                }
                value.push(self.ch.unwrap());
                self.read_char();
            }
        }
        if self.ch.is_none() {
            return Err(format!("Unterminated string at line {}", start_line));
        }
        self.read_char(); // consume closing "
        Ok(Token::StringLiteral(value))
    }
    // read a number literal
    fn read_number(&mut self) ->Result<Token, String> {
        let mut number =  string::new();

        while let Some(c) = self.ch {
            if c.is_ascii_digit() {
                number.push(c);
                self.read_char();
            } else if c == '.' && self.peek_char().map(|ch| ch.is_ascii_digit()).unwrap_or(false){
                number.push(c);
                self.read_char();
            } else {
                break;
            }
        }

        number.parse::<f64>().map(Token::IntegerLiteral).map_err(|_| format!("Invalid number: {}", number))


    }
}
