use crate::parsing::nodes::{block::BlockNode, name::NameNode, spanned::Spanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Func<'src> {
    pub(crate) name: NameNode<'src>,
    pub(crate) params: Vec<ParamNode<'src>>,
    pub(crate) return_type: Option<NameNode<'src>>,
    pub(crate) body: BlockNode<'src>,
}

impl<'src> Func<'src> {
    pub(crate) fn new(
        name: NameNode<'src>,
        params: Vec<ParamNode<'src>>,
        return_type: Option<NameNode<'src>>,
        body: BlockNode<'src>,
    ) -> Self {
        Self {
            name,
            params,
            return_type,
            body,
        }
    }
}

pub(crate) type FuncNode<'src> = Spanned<Func<'src>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Param<'src> {
    pub(crate) name: NameNode<'src>,
    pub(crate) type_name: NameNode<'src>,
}

impl<'src> Param<'src> {
    pub(crate) fn new(name: NameNode<'src>, type_name: NameNode<'src>) -> Self {
        Self { name, type_name }
    }
}

pub(crate) type ParamNode<'src> = Spanned<Param<'src>>;
