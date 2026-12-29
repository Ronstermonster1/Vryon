mod lexer;
mod parser;
use crate::lexer::lexer::Lexer;

fn main() {
    let source = r#"
        make health =! 75;
        health ::? 75;
        health := 100;
        health :: 100;       
    "#;


    let mut lexer = Lexer::new(source.to_string());

    match lexer.tokenize() {
        Ok(tokens) => {
            println!("Tokens:");
            for token_info in tokens {
                println!("{:?} at line {}, col {}", token_info.token, token_info.line, token_info.column);

            }
        }
        Err(e) => {
            eprintln!("Lexer error: {}", e);
        }
    }
    

}