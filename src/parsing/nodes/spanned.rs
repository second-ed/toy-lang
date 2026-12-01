use crate::tokenisation::position::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spanned<T> {
    node: T,
    span: Span,
}
