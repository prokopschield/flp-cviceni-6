use anyhow::Result;

use crate::{Movie, Score, Title};

impl Movie {
    pub fn new(score: f64, title: &str) -> Result<Self> {
        let score = Score::new(score)?;
        let title = Title::new(title);

        let movie = Self { title, score };

        Ok(movie)
    }
}
