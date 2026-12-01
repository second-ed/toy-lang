use crate::parsing::nodes::{
    block::BlockNode, op_binary::BinaryOperator, op_unary::UnaryOperator, spanned::Spanned,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Expr {
    Unit,
    Integer(String),
    Float(String),
    StringLiteral(String),
    Boolean(bool),
    Name(String),
    Binary {
        left: Box<ExprNode>,
        operator: BinaryOperator,
        right: Box<ExprNode>,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<ExprNode>,
    },
    Call {
        func: Box<ExprNode>,
        args: Vec<ExprNode>,
    },
    Member {
        object: Box<ExprNode>,
        name: String,
    },
    If {
        condition: Box<ExprNode>,
        then_block: BlockNode,
        else_block: Option<BlockNode>,
    },
    Parenthesised(Box<ExprNode>),
}

pub(crate) type ExprNode = Spanned<Expr>;
