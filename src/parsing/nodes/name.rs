use crate::{
    error::ToyLangErr,
    parsing::nodes::spanned::Spanned,
    tokenisation::token::{SpannedToken, Token},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name<'src> {
    pub(crate) text: &'src str,
}

impl<'src> Name<'src> {
    pub(crate) fn new(text: &'src str) -> Self {
        Self { text }
    }
}

pub(crate) type NameNode<'src> = Spanned<Name<'src>>;

impl<'src> NameNode<'src> {
    pub(crate) fn from_token(token: SpannedToken<'src>) -> Result<Self, ToyLangErr> {
        match token.token {
            Token::Name(text) => Ok(Spanned::new(Name::new(text), token.span)),
            _ => Err(ToyLangErr::Parser),
        }
    }
}
