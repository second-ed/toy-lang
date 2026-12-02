#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Keyword {
    Func,
    Struct,
    If,
    Else,
    Return,
    True,
    False,
    In,
}

impl Keyword {
    pub(crate) fn from_str(text: &str) -> Option<Self> {
        match text {
            "fn" => Some(Self::Func),
            "struct" => Some(Self::Struct),
            "if" => Some(Self::If),
            "else" => Some(Self::Else),
            "return" => Some(Self::Return),
            "true" => Some(Self::True),
            "false" => Some(Self::False),
            "in" => Some(Self::In),
            _ => None,
        }
    }
}
