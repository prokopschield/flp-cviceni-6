use anyhow::Result;
use flp_cviceni_6::{Course, Movie, Recommendable, best_in, better_of};

#[allow(clippy::expect_used)]
fn main() -> Result<()> {
    let starwars = Movie::new(10.0, "Star Wars")?;
    let beemovie = Movie::new(1.0, "the Bee Movie")?;

    let better = better_of(&starwars, &beemovie);

    println!("{} is the better movie.", better.title());

    let flp = Course::new(9.0, "Funkcionální a logické programování")?;
    let tin = Course::new(8.9, "Teoretická informatika")?;
    let ial = Course::new(3.0, "Algoritmy")?;

    let courses = [&flp, &tin, &ial];

    let best = best_in(courses).expect("BUG: Best in non-empty collection should exist.");

    println!(
        "{} is the best course out of the {} provided.",
        best.title(),
        courses.len()
    );

    Ok(())
}
