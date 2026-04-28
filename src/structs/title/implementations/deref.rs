use std::{ops::Deref, sync::Arc};

use crate::Title;

impl Deref for Title {
    type Target = Arc<str>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
