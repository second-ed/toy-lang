use crate::parsing::nodes::{expr::ExprNode, spanned::Spanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stmt {
    Assignment { name: String, value: ExprNode },
    Expr(ExprNode),
    Return(Option<ExprNode>),
}
pub(crate) type StmtNode = Spanned<Stmt>;
