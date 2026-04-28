use crate::Recommendable;

pub fn best_in<'lt, I, T>(collection: I) -> Option<&'lt T>
where
    I: IntoIterator<Item = &'lt T>,
    T: 'lt + Recommendable,
{
    let iter = collection.into_iter();

    iter.fold(None, |a, v| {
        if let Some(a) = a
            && a.score() > v.score()
        {
            Some(a)
        } else {
            Some(v)
        }
    })
}
