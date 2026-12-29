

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
    fn peek_char_ahead(&self, distance: usize) ->Option<char> {
        self.input.get(self.position + distance).copied()
    }
    // Main Tokenization method
    pub fn tokenize(&mut self) -> Result<Vec<TokenInfo>, String> {
        let mut tokens = Vec::new();

        // Operator lookup table (longest operators first)
        let operators: &[(&str, Token)] = &[
            // Three-character operators
            (":->", Token::PackageArrow),
            ("<=>", Token::ThreeWayCompare),
            ("**=", Token::PowerAssign),
            ("<<=", Token::LeftShiftAssign),
            (">>=", Token::RightShiftAssign),
            ("..=", Token::RangeInclusive),
            ("...", Token::Spread),
            (">>>", Token::UnsignedRightShift),
            ("::?", Token::EqualityComparison),

            // Two-character operators
            ("!=", Token::NotEqual),
            ("+=", Token::PlusAssign),
            ("-=", Token::MinusAssign),
            ("*=", Token::MultiplyAssign),
            ("/=", Token::DivideAssign),
            ("%=", Token::RemainderAssign),
            ("&=", Token::BitWiseAndAssign),
            ("|=", Token::BitWiseOrAssign),
            ("^=", Token::BitWiseXorAssign),
            ("++", Token::Increment),
            ("--", Token::Decrement),
            ("**", Token::Power),
            ("&&", Token::LogicalAnd),
            ("||", Token::LogicalOr),
            ("^^", Token::LogicalXor),
            ("<<", Token::LeftShift),
            (">>", Token::RightShift),
            ("??", Token::NullCoalesce),
            ("?.", Token::OptionalDot),
            ("?[", Token::OptionalBracket),
            ("..", Token::Range),
            ("|>", Token::Pipeline),
            ("->", Token::Arrow),
            ("=>", Token::StructArrow),
            (":=", Token::MutInitialise),
            ("::", Token::ConstInitialise),
            ("<=", Token::LessEqual),
            (">=", Token::GreaterEqual),
            ("=!", Token::Assign),

            // Single-character operators
            ("+", Token::Plus),
            ("-", Token::Minus),
            ("*", Token::Multiply),
            ("/", Token::Slash),
            ("%", Token::Percent),
            ("<", Token::LessThan),
            (">", Token::GreaterThan),
            ("&", Token::Ampersand),
            ("|", Token::Pipe),
            ("^", Token::Caret),
            ("~", Token::Tilde),
            ("!", Token::LogicalNot),
            ("?", Token::Question),
            (".", Token::Dot),
            (":", Token::Colon),
            ("@", Token::At),
            ("#", Token::Hash),
            ("\\", Token::BackSlash),

            ("(", Token::LeftParen),
            (")", Token::RightParen),
            ("{", Token::LeftBrace),
            ("}", Token::RightBrace),
            ("[", Token::LeftBracket),
            ("]", Token::RightBracket),
            (",", Token::Comma),
            (";", Token::Semicolon),

        ];

        loop {
            self.skip_whitespace_and_comments();

            let token_line = self.line;
            let token_column = self.column;

            // Find a matching operator
            let operator_match = operators.iter().find(|(symbol, _)| {
                symbol.chars().enumerate().all(|(i, expected)| {
                    self.input.get(self.position + i) == Some(&expected)
                })
            });

            let token = if let Some((symbol, operator_token)) = operator_match {
                let token = operator_token.clone();

                // Consume all characters belonging to the operator
                for _ in 0..symbol.chars().count() {
                    self.read_char();
                }

                token
            } else {
                match self.ch {
                    None => Token::Eof,

                    // String literals
                    Some('"') => self.read_string()?,

                    // Number literals
                    Some(c) if c.is_ascii_digit() => self.read_number()?,

                    // Identifiers and keywords
                    Some(c) if c.is_alphabetic() || c == '_' => {
                        self.read_identifier()
                    }

                    Some(c) => {
                        return Err(format!(
                            "Unexpected character '{}' at line {}, column {}",
                            c, self.line, self.column
                        ));
                    }
                }
            };

            tokens.push(TokenInfo {
                token: token.clone(),
                line: token_line,
                column: token_column,
            });

            if token == Token::Eof {
                break;
            }
        }

        Ok(tokens)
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
        self.read_char(); // consume opening "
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
        Ok(Token::StringLiteral)
    }
    // read a number literal
    fn read_number(&mut self) -> Result<Token, String> {
        let mut number = String::new();
        let mut is_float = false;

        while let Some(c) = self.ch {
            if c.is_ascii_digit() {
                number.push(c);
                self.read_char();
            } 
            else if c == '.'
                && !is_float
                && self.peek_char().map(|ch| ch.is_ascii_digit()).unwrap_or(false)
            {
                number.push(c);
                is_float = true;
                self.read_char();
            } 
            else {
                break;
            }
        }

        if is_float {
            Ok(Token::FloatLiteral(number))
        } else {
            Ok(Token::IntegerLiteral(number))
        }
    }

    //Read an identifier or keyword
    fn read_identifier(&mut self) ->Token {
        let mut identifier = String::new();
        while let Some(c) = self.ch {
            if c.is_alphanumeric() || c == '_' {
                identifier.push(c);
                self.read_char();
            } else {
                break;
            }
        }
        //check if its a keyword
        match identifier.as_str() {
            "make" => Token::Make,
            "mut" => Token::Mut,
            "pub" => Token::Pub,
            "local" => Token::Local,
            "protected" =>Token::Protected,
            "const" => Token::Constant, 
            "struct" => Token::Struct,
            "fn" => Token::Fn,
            "implement" =>Token::Implement,
            "enum" => Token::Enum,
            "trait" =>Token::Trait,
            "type" =>Token::Type,
            "Alias" =>Token::Alias,

            "eve" =>Token::Eve,
            "expect" =>Token::Expect,
            "call" => Token::Call,
            "if" => Token::If,
            "else" =>Token::Else,
            "match" => Token::Match,
            "case" => Token::Case,
            "default" => Token::Default,
            "for" => Token::For,
            "while" => Token::While,
            "loop" => Token::Loop,
            "in" => Token::In,
            "break" => Token::Break,
            "continue" => Token::Continue,
            "return" => Token::Return,
            "yield" => Token::Yield,
            "defer" => Token::Defer,

            "try" => Token::Try,
            "catch" => Token::Catch,
            "finally" => Token::Finally,
            "throw" => Token::Throw,
            "ensuring" => Token::Ensuring,

            "use"  => Token::Use,
            "module" => Token::Module,
            "ll"  => Token::Ll,
            "native"=> Token::Native,
            "package" => Token::Package,
            "import" => Token::Import,
            "export" => Token::Export,
            "as"  => Token::As,
            "async" => Token::Async,
            "await" => Token::Await,
            "spawn" => Token::Spawn,
            "thread"=> Token::Thread,
            "lock" => Token::Lock,
            "nil"  => Token::NilLiteral,
            "true" => Token::True,
            "false" => Token::False,
            _ => Token::Identifier(identifier),
        }
    }
}
