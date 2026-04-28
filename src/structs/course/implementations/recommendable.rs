use crate::{Course, Recommendable};

impl Recommendable for Course {
    fn score(&self) -> crate::Score {
        self.get_score()
    }
    fn title(&self) -> crate::Title {
        self.get_title()
    }
}
