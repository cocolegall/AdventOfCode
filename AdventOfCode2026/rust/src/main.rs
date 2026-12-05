use std::{println, time::Instant};

pub mod day1;
fn main() {
    loop{
        let mut res = 0;
        println!("============================= Executing day1 =============================");
        let now = Instant::now();
        res = day1::solution::solution_part_1();
        let elapsed_time = now.elapsed().as_secs();
        println!("Part1 took {elapsed_time} and result is {res}");
        res = day1::solution::solution_part_2();
        println!("Part2 took {elapsed_time} and result is {res}");
        break;
    }
}
