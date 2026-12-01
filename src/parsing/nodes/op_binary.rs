#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BinaryOperator {
    // operator
    Plus,
    Minus,
    Multiply,
    Divide,
    // comparison
    Equal,
    EqualEqual,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterEqual,
    LessEqual,
}
