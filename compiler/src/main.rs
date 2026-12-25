mod lexer;
mod token;

use lexer::Lexer;

fn main() {
    let source = r#"
        make mut pub := 20.0;
            
    "
}