#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Keyword {
    Fn,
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
            "fn" => Some(Self::Fn),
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
