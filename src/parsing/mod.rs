use crate::{
    error::ToyLangErr, parsing::ast::Ast, parsing::parser::Parser,
    tokenisation::token::SpannedToken,
};
pub(crate) mod ast;
pub(crate) mod nodes;
pub(crate) mod parser;

pub(crate) fn parse(tokens: Vec<SpannedToken<'_>>) -> Result<Ast<'_>, ToyLangErr> {
    Parser::new(tokens).parse()
}
