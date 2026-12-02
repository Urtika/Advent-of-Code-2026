use std::io;

use crate::days::day1::day1_soln;
use crate::days::day2::day2_soln;
pub mod days;


fn main() {
    println!("Which Advent of Code day's solution to run?");

    let mut day: String = String::new();

    io::stdin()
        .read_line(&mut day)
        .expect("Failed to read line");

    let day: u32 = day.trim().parse().expect("Need to input a number");

    run(day);
    
}

fn run(day: u32) {
    match day {
        1 => day1_soln(),
        2 => day2_soln(),
        _ => println!("That day is not available")
    }
}
