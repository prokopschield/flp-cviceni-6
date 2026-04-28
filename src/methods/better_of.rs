use crate::Recommendable;

pub fn better_of<'lt, T: Recommendable>(a: &'lt T, b: &'lt T) -> &'lt T {
    if a.score() >= b.score() { a } else { b }
}
