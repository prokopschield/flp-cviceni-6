use crate::{Movie, Title};

impl Movie {
    #[must_use]
    pub fn get_title(&self) -> Title {
        self.title.clone()
    }
}
