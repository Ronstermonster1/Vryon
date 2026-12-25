//expression nodes
#[derive(Debug, Clone, PartailEq)]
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
        Index: Box<Expr>,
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
    Protectec,
}
//Statement Nodes
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    //Expression statement: expr;
    Expression(Expr),

    //Variable 
    make {
        type
    }
}