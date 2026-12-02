use std::mem::discriminant;

use crate::{
    error::ToyLangErr,
    parsing::{
        ast::Ast,
        nodes::{Fn, FnNode, Spanned},
    },
    tokenisation::{
        keyword::Keyword,
        position::Span,
        token::{SpannedToken, Token},
    },
};

#[derive(Debug, PartialEq)]
pub(crate) struct Parser<'src> {
    tokens: Vec<SpannedToken<'src>>,
    idx: usize,
}

impl<'src> Parser<'src> {
    pub(crate) fn new(tokens: Vec<SpannedToken<'src>>) -> Self {
        Self { tokens, idx: 0 }
    }

    pub(crate) fn peek(&self) -> Option<&SpannedToken<'src>> {
        self.tokens.get(self.idx)
    }

    pub(crate) fn next(&mut self) -> Option<SpannedToken<'src>> {
        let token = self.tokens.get(self.idx)?.clone();
        self.idx += 1;
        Some(token)
    }

    pub(crate) fn at_end(&self) -> bool {
        self.idx == self.tokens.len()
    }

    pub(crate) fn expect(&mut self, expected: &Token<'src>) -> bool {
        let Some(actual) = self.tokens.get(self.idx) else {
            return false;
        };

        let matches = match (&actual.token, expected) {
            (Token::Keyword(actual), Token::Keyword(expected)) => actual == expected,
            _ => discriminant(&actual.token) == discriminant(expected),
        };

        if matches {
            self.idx += 1;
        }
        matches
    }

    pub(crate) fn parse(&mut self) -> Result<Ast<'src>, ToyLangErr> {
        let mut functions = Vec::new();

        while !self.at_end() {
            functions.push(self.parse_fn()?);
        }
        Ok(Ast { functions })
    }

    fn parse_fn(&mut self) -> Result<FnNode<'src>, ToyLangErr> {
        // let start = self.expect
        // Ok(Spanned::new(Fn::new(), Span::new(start, end)))
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        parsing::parser::Parser,
        tokenisation::{
            position::Position,
            token::{SpannedToken, Token},
        },
    };
    use test_case::test_case;

    #[test]
    fn initialise_parser() {
        assert_eq!(Parser::new(vec![]), Parser::new(vec![]));
    }

    #[test_case(
        vec![
            SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)),
            SpannedToken::new(Token::RightParen, Position::new(1, 2), Position::new(1, 3)),
        ],
        Some(&SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)))
    )]
    fn peek_parser(tokens: Vec<SpannedToken>, expected_result: Option<&SpannedToken>) {
        let parser = Parser::new(tokens);
        assert_eq!(parser.peek(), expected_result);
        assert_eq!(parser.idx, 0);
    }

    #[test_case(
        vec![
            SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)),
            SpannedToken::new(Token::RightParen, Position::new(1, 2), Position::new(1, 3)),
        ],
        Some(&SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)))
    )]
    fn next_parser(tokens: Vec<SpannedToken>, expected_result: Option<&SpannedToken>) {
        let mut parser = Parser::new(tokens);
        assert_eq!(parser.next().as_ref(), expected_result);
        assert_eq!(parser.idx, 1);
    }

    #[test_case(
        vec![
            SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)),
        ],
       &Token::LeftParen,
        true,
        1
    )]
    #[test_case(
        vec![
            SpannedToken::new(Token::LeftParen, Position::new(1, 1), Position::new(1, 2)),
        ],
        &Token::RightParen,
        false,
        0
    )]
    fn expect_parser(
        tokens: Vec<SpannedToken>,
        expect_token: &Token,
        expected_result: bool,
        expected_index: usize,
    ) {
        let mut parser = Parser::new(tokens);
        assert_eq!(parser.expect(expect_token), expected_result);
        assert_eq!(parser.idx, expected_index);
    }
}
