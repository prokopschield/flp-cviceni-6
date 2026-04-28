use std::ops::Deref;

use crate::Score;

impl Deref for Score {
    type Target = f64;

    fn deref(&self) -> &Self::Target {
        &self.points
    }
}
