use crate::parsing::nodes::{expr::ExprNode, name::NameNode, spanned::Spanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stmt<'src> {
    Assignment {
        name: NameNode<'src>,
        value: ExprNode<'src>,
    },
    Expr(ExprNode<'src>),
    Return(Option<ExprNode<'src>>),
}

pub(crate) type StmtNode<'src> = Spanned<Stmt<'src>>;
