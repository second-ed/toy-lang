use crate::parsing::nodes::{
    block::BlockNode, name::NameNode, op_binary::BinaryOperator, op_unary::UnaryOperator,
    spanned::Spanned,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Expr<'src> {
    Unit,
    Integer(&'src str),
    Float(&'src str),
    StringLiteral(&'src str),
    Boolean(bool),
    Name(NameNode<'src>),
    Binary {
        left: Box<ExprNode<'src>>,
        operator: BinaryOperator,
        right: Box<ExprNode<'src>>,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<ExprNode<'src>>,
    },
    Call {
        func: Box<ExprNode<'src>>,
        args: Vec<ExprNode<'src>>,
    },
    Member {
        object: Box<ExprNode<'src>>,
        name: NameNode<'src>,
    },
    If {
        condition: Box<ExprNode<'src>>,
        then_block: BlockNode<'src>,
        else_block: Option<BlockNode<'src>>,
    },
    Parenthesised(Box<ExprNode<'src>>),
}

pub(crate) type ExprNode<'src> = Spanned<Expr<'src>>;
