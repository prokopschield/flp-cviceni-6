use crate::{Movie, Score};

impl Movie {
    #[must_use]
    pub const fn get_score(&self) -> Score {
        self.score
    }
}
