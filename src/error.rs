use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ToyLangErr {
    #[error("tokeniser error")]
    Tokeniser,
    #[error("parser error")]
    Parser,
    #[error("runtime error")]
    Runtime,
}
