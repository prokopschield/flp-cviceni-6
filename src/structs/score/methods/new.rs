use anyhow::{Result, anyhow};

use crate::structs::score::{
    Score,
    constants::{MAX_POINTS, MIN_POINTS},
};

impl Score {
    pub fn new(points: f64) -> Result<Self> {
        if (MIN_POINTS..=MAX_POINTS).contains(&points) {
            Ok(Self { points })
        } else {
            Err(anyhow!("Invalid score: {points}"))
        }
    }
}
