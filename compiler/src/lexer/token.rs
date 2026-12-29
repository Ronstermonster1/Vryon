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
    Enum, 
    Trait,
    Type,
    Alias,

    //event sys
    Eve,
    Expect,
    Call,


    //Identifiers and literals
    Identifier(String),
    IntegerLiteral(String),
    FloatLiteral(String),
    StringLiteral,
    DirectiveString,
    NilLiteral,

    //Initialisation and assignment 
    Assign, //=!
    PlusAssign, // +=
    MinusAssign, // -=
    MultiplyAssign, // *=
    DivideAssign, // /= 
    RemainderAssign,// %=
    PowerAssign, // **=
    BitWiseAndAssign, //&=
    BitWiseOrAssign,//|=
    BitWiseXorAssign,// ^=
    LeftShiftAssign,// <<=
    RightShiftAssign, // >>=
    MutInitialise, // :=
    ConstInitialise, // ::
    
    //Arrows
    StructArrow, // =>
    PackageArrow, // :->
    
    //References and packag selection
    Reference, // &

    //Arithemetic operators 
    Plus,
    Minus,
    Slash,
    Multiply,
    Percent,
    Power,
    Increment,
    Decrement,

    //Logical operators
    LogicalAnd,
    LogicalOr,
    LogicalNot,
    LogicalXor,

    //Comparison Operators
    LessThan,
    GreaterThan,
    EqualityComparison, // ::?
    NotEqual,
    LessEqual,
    GreaterEqual,
    ThreeWayCompare,

    //Bitwise Operators
    Ampersand, //&
    Pipe, // |
    Caret, // ^
    Tilde, // ~
    LeftShift, // <<
    RightShift, // >>
    UnsignedRightShift, // >>> 

    //Useful operators
    Question, // ?
    NullCoalesce,// ??
    OptionalDot,// ?.
    OptionalBracket, // ?[
    Range, //..
    RangeInclusive, //..=
    Spread,//...
    Pipeline, // |>
    At, // @
    Hash, // #
    FatArrow, // =>
    Arrow, // ->

    //Control Flow Keywords
    If,
    Else,
    Match,
    Case,
    Default,
    For,
    While,
    Loop,
    In,
    Break,
    Continue,
    Return,
    Yield,
    Defer,

    //error Handling keywords
    Try,
    Catch,
    Finally,
    Throw,
    Ensuring,

    //Modules, Packages and concurrency
    Use,
    Module,
    Ll,
    Native,
    Package,
    Import,
    Export,
    As,
    Async,
    Await,
    Spawn,
    Thread,
    Lock,

    //Punctuation and delimiters
    LeftParen,
    RightParen,
    LeftBrace, // [
    RightBrace, // ]
    LeftBracket,
    RightBracket,
    Comma,
    Semicolon,
    Dot,
    Colon,
    BackSlash,

    //Literal Token Types
    CharacterLiteral,
    BooleanLiteral(bool),
    HexLiteral,
    BinaryLiteral,
    OctalLiteral,
    RawStringLiteral,
    True,
    False,
    

    //Special Tokens
    Eof,
}

#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}