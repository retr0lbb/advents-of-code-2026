use std::{error::Error, path::Path};

use crate::lib::read_input_text::read_input_text;

mod day1;

mod lib;

fn main()-> Result<(), Box<dyn Error>> {
    let input_day1 = read_input_text(Path::new("./src/day1/input.txt"))?;
    println!("Dia 1 Parte 1: {}", day1::part1::solve(&input_day1));
    println!("Dia 1 Parte 2: {}", day1::part2::solve(&input_day1));
    Ok(())
}
