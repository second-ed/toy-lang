use crate::parsing::nodes::{expr::ExprNode, spanned::Spanned, stmt::StmtNode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Block<'src> {
    pub(crate) statements: Vec<StmtNode<'src>>,
    pub(crate) result: Box<ExprNode<'src>>,
}

impl<'src> Block<'src> {
    pub(crate) fn new(statements: Vec<StmtNode<'src>>, result: Box<ExprNode<'src>>) -> Self {
        Self { statements, result }
    }
}

pub(crate) type BlockNode<'src> = Spanned<Block<'src>>;
