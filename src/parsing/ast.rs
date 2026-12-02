use crate::parsing::nodes::FuncNode;

pub(crate) struct Ast<'src> {
    pub(crate) functions: Vec<FuncNode<'src>>,
}
