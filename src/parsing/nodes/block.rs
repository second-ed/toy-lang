use crate::parsing::nodes::{expr::ExprNode, spanned::Spanned, stmt::StmtNode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Block {
    statements: Vec<StmtNode>,
    result: Box<ExprNode>,
}
pub(crate) type BlockNode = Spanned<Block>;
