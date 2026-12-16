use std::{error::Error, path::Path};

use crate::lib::read_input_text::read_input_text;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

mod lib;

fn main()-> Result<(), Box<dyn Error>> {
    let input_day1 = read_input_text(Path::new("./src/day1/input.txt"))?;
    println!("Dia 1 Parte 1: {}", day1::part1::solve(&input_day1));
    println!("Dia 1 Parte 2: {}", day1::part2::solve(&input_day1));

    let input_day2 = read_input_text(Path::new("./src/day2/input.txt"))?;
    println!("Dia 2 Parte 1: {}", day2::part1::solve(&input_day2));
    println!("Dia 2 Parte 2: {}", day2::part2::solve(&input_day2));

    let input_day3 = read_input_text(Path::new("./src/day3/input.txt"))?;
    println!("Dia 3 Parte 1: {}", day3::part1::solve(&input_day3));
    println!("Dia 3 Parte 2: {}", day3::part2::solve(&input_day3));
    
    let input_day4 = read_input_text(Path::new("./src/day4/input.txt"))?;
    println!("Dia 4 Parte 1: {}", day4::part1::solve(&input_day4));
    println!("Dia 4 Parte 2: {}", day4::part2::solve(&input_day4));

    let input_day5 = read_input_text(Path::new("./src/day5/input.txt"))?;
    println!("Dia 5 Parte 1: {}", day5::part1::solve(&input_day5));
    println!("Dia 5 Parte 2: {}", day5::part2::solve(&input_day5));

    let input_day6 = read_input_text(Path::new("./src/day6/input.txt"))?;
    println!("Dia 6 Parte 1: {}", day6::part1::solve(&input_day6));
    println!("Dia 6 Parte 2: {}", day6::part2::solve(&input_day6));
    
    let input_day7 = read_input_text(Path::new("./src/day7/input.txt"))?;
    println!("Dia 7 Parte 1: {}", day7::part1::solve(&input_day7));
    println!("Dia 7 Parte 2: {}", day7::part2::solve(&input_day7));

    let input_day8 = read_input_text(Path::new("./src/day8/input.txt"))?;
    println!("Dia 8 Parte 1: {}", day8::part1::solve(&input_day8));
    println!("Dia 8 Parte 2: {}", day8::part2::solve(&input_day8));
    
    let input_day9 = read_input_text(Path::new("./src/day9/input.txt"))?;
    println!("Dia 9 Parte 1: {}", day9::part1::solve(&input_day9));
    println!("Dia 9 Parte 2: {}", day9::part2::solve(&input_day9));

    let input_day10 = read_input_text(Path::new("./src/day10/input.txt"))?;
    println!("Dia 10 Parte 1: {}", day10::part1::solve(&input_day10));
    println!("Dia 10 Parte 2: {}", day10::part2::solve(&input_day10));

    let input_day11 = read_input_text(Path::new("./src/day11/input.txt"))?;
    println!("Dia 11 Parte 1: {}", day11::part1::solve(2026, &input_day11));
    println!("Dia 11 Parte 2: {}", day11::part2::resolve(&input_day11));

    let input_day12 = read_input_text(Path::new("./src/day12/input.txt"))?;
    println!("Dia 12 Parte 1: {:?}", day12::part1::solve_smart(&input_day12, 8));


    Ok(())
}
