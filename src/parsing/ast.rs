use crate::parsing::nodes::FnNode;

pub(crate) struct Ast<'src> {
    pub(crate) functions: Vec<FnNode<'src>>,
}
