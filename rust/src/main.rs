use std::{str::FromStr, time::SystemTime};
pub mod AdventOfCode2025;

fn main() {
    println!("Enter the year");
    let mut year = String::new();
    std::io::stdin().read_line(&mut year).expect("Should have been able to read year");
    println!("Enter the day");
    let mut day = String::new();
    std::io::stdin().read_line(&mut day).expect("Should have been able to read from stdin");
    let year = year.trim();
    let day = day.trim();
    println!("Executing day {day} of year {year}");
    let timer = SystemTime::now();
    match year {
        "2025" =>
            match day{
                "1" => {AdventOfCode2025::day1::solution1(&timer); AdventOfCode2025::day1::solution2(&timer);}
                "2" => {AdventOfCode2025::day2::solution1(&timer); AdventOfCode2025::day2::solution2(&timer);}
                "3" => {AdventOfCode2025::day3::solution1(&timer); AdventOfCode2025::day3::solution2(&timer);}
                _ => {println!("Day not found");return}
            }
        _ => println!("Year has not been done yet or does not exist")
    }

    if let Ok(duration) = timer.elapsed(){
        let sec = duration.as_secs();
        println!("Time to compute day{day}: {sec} sec")
    } else {
        println!("Error calculating the time");
        return
    };
}
