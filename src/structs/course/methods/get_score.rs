use crate::{Course, Score};

impl Course {
    #[must_use]
    pub const fn get_score(&self) -> Score {
        self.score
    }
}
