use std::sync::Arc;

use crate::Title;

impl Title {
    #[must_use]
    pub fn new(title: &str) -> Self {
        Self(Arc::from(title))
    }
}
