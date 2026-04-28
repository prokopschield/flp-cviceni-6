mod constants;
mod implementations;
mod methods;

#[derive(Clone, Copy, Debug, Default, PartialOrd, PartialEq)]
pub struct Score {
    points: f64,
}
