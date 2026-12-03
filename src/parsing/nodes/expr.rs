use crate::{
    error::ToyLangErr,
    parsing::nodes::{
        Name, block::BlockNode, name::NameNode, op_binary::BinaryOperator, op_unary::UnaryOperator,
        spanned::Spanned,
    },
    tokenisation::{
        keyword::Keyword,
        token::{SpannedToken, Token},
    },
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

impl<'src> ExprNode<'src> {
    pub(crate) fn from_token(token: SpannedToken<'src>) -> Result<Self, ToyLangErr> {
        let span = token.span;

        let expr = match token.token {
            Token::Integer(text) => Expr::Integer(text),
            Token::Float(text) => Expr::Float(text),
            Token::StringLiteral(text) => Expr::StringLiteral(text),
            Token::Keyword(Keyword::True) => Expr::Boolean(true),
            Token::Keyword(Keyword::False) => Expr::Boolean(false),
            Token::Name(text) => Expr::Name(NameNode::new(Name::new(text), span.clone())),
            _ => return Err(ToyLangErr::Parser),
        };
        Ok(Spanned::new(expr, span))
    }
}
