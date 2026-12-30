

//expression nodes
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    //Literals 
    Integer(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,

    //variable reference 
    Identifier(String),
    
    //unary operation: -x, not x
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },

    //Binary operation:x + y, x =? y
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>, 
    },
    //Grouping: (expr)
    Grouping(Box<Expr>),

    //Assignment: x = value
    Assign {
        name: String,
        value: Box<Expr>,
    },

    //Function call: func(arg1, arg2)
    Call {
        callee : Box<Expr>,
        args: Vec<Expr>,
    },

    //List indexgin: List[index]
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },

    //List literal: [1,2,3]
    List(Vec<Expr>),

    //Anonymous function: make pub fn(x) {return x * 2;}
    Lambda {
        params: Vec<String>,
        body: Vec<Stmt>,
    },
}
// Scope nodes
#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    Public,
    Local,
    Protected,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Mutability {
    Mutable,
    Constant,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub parameter_typee: Types,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ImportType {
    Native,
    LL, 

} // used for native and local library imports 
#[derive(Debug, Clone, PartialEq)]
pub enum Types {
    // Integer types 
    Int,
    Float,
    Bool,
    String,
    Char,

    //no return value
    Void,

    //user defined types
    Named(String),

}
//Statement Nodes
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    //Basics statements
    Expression(Expr),
    Return(Option<Expr>),
    Block(Option<Expr>),

    //Variable 
    Make { 
        name: String,
        scope: Scope,
        mutability: Mutability,
        type_annotation: Option<Types>,
        value: Expr, 
    },
    //If Statment: if expr {block} else {block}
    If {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },

    //Whole loop: while expr {block}
    While {
        condition: Expr,
        body: Box<Stmt>,
    },
    //For loop: for item in iterable {block}
    For {
        variable: String,
        iterable: Expr,
        body: Box<Stmt>,
    },
    //Function Decleration: fn name(params) {body}
    Fn {
        name: String,
        scope: Scope,
        params: Vec<Parameter>,
        return_type: Option<Types>,
        body: Vec<Stmt>,
    },
    Struct {
        name: String,
        scope: Scope,
        fields: Vec<Parameter>,
    },

    Implement {
        target: String, //What struct are we targeting?
        methods: Vec<Stmt>, //whats implemented into the struct 
    },

    Event {
        name: String,
        scope: Scope,
    },
    Enum {
        name: String,
        scope: Scope,
        variants: Vec<String>,
    },

    Trait {
        name: String,
        scope: Scope,
        methods: Vec<Stmt>,
    },

    //Return statement: return Expr;

}

//operators 
#[derive(Debug,Clone, PartialEq)]
pub enum UnaryOp {
    Minus, // -
    Not, // not
}
#[derive(Debug,Clone, PartialEq)]
pub enum BinaryOp {
    //Arithmetic 
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,

    //comparison
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    And,
    Or,
}

