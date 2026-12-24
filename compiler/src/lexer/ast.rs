#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    //Keywords
    Make,
    Mut,
    Pub,
    Local,
    Protected,
    Constant,

    //structs and functions
    Struct,
    Fn,
    Implement,
    Return,

    //Modules and packages
    Use,
    Module,
    Ll,
    Native,
    Package,

    //event sys
    Eve,
    Expect,
    Call,

    //Concepts
    Ensuring,

    //Identifiers and literals
    Identifier,
    IntegerLiteral,
    FloatLiteral,
    StringLiteral,
    DirectiveString,
    NilLiteral,
    
}
