use crate::{Course, Title};

impl Course {
    #[must_use]
    pub fn get_title(&self) -> Title {
        self.title.clone()
    }
}
