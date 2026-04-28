use std::sync::Arc;
mod methods;

mod implementations;

#[derive(Clone, Debug, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Title(Arc<str>);
