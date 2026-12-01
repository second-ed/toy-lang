use crate::parsing::nodes::spanned::Spanned;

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
