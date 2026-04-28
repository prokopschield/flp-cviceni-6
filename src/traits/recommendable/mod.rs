use crate::{Score, Title};

pub trait Recommendable {
    fn title(&self) -> Title;
    fn score(&self) -> Score;
}
