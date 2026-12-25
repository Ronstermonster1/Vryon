mod lexer;
mod token;

use lexer::Lexer;

use crate::lexer::{lexer::Lexer, token::TokenInfo};

fn main() {
    let source = r#"
        make mut pub Amount(float) := 20.0;
        make pub Name(str) :: "Ronnie";

        make pu fn print(&Name) {
            return Name;
        }        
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