use crate::{Movie, Recommendable};

impl Recommendable for Movie {
    fn score(&self) -> crate::Score {
        self.score
    }

    fn title(&self) -> crate::Title {
        self.title.clone()
    }
}
