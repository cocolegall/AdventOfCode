use std::{fs::self, io::{BufRead, BufReader}, ops::Add, time::SystemTime, vec};

pub fn solution1(timer: &SystemTime){
    let file_content = read_file();
    let mut res = 0;
    for line in file_content{
        let mut index_0 = line.iter().position(|p| p == line.iter().max().unwrap()).unwrap();
        if index_0 == line.len()-1{
            index_0 = line[..index_0].iter().position(|p| p == line[..index_0].iter().max().unwrap()).unwrap();
        }
        let index_1 = line[index_0+1..].iter().position(|p| p == line[index_0+1..].iter().max().unwrap()).unwrap() + index_0 + 1;
        let mut joltage_string = String::new();
        joltage_string.push_str(&line[index_0].to_string());
        joltage_string.push_str(&line[index_1].to_string());
        let joltage: i32 = joltage_string.parse().unwrap();
        res += joltage;
    }
    let compute_time = timer.elapsed().unwrap().as_millis();
    println!("Res is {res}. Time to compute is {compute_time} ms")
}

pub fn solution2(timer: &SystemTime){
    let file_content = read_file();
    let mut res = 0;
    for bank in file_content{
        let mut joltage_string = String::new();
        find_max_joltage_in_bank(&bank, 12, &mut joltage_string);
        let joltage : i64 = joltage_string.parse().unwrap();
        res += joltage;
    }
    let compute_time = timer.elapsed().unwrap().as_millis();
    println!("Res is {res}. Time to compute is {compute_time} ms")
}

pub fn find_max_joltage_in_bank(arr: &[u32], joltage_digit: usize, joltage: &mut String){
    if joltage_digit <= 1{
        joltage.push_str(&arr.iter().max().unwrap().to_string());
        return;
    }
    let index_for_bank_to_be_ok = arr.len() - joltage_digit;
    let max_joltage_digit_index = arr[..=index_for_bank_to_be_ok].iter().enumerate().max_by(|(index_a, a), (index_b, b)| {
            a.cmp(b).then_with(|| index_b.cmp(index_a))
        })
        .map(|(idx, _)| idx).unwrap();
    joltage.push_str(&arr[..=index_for_bank_to_be_ok][max_joltage_digit_index].to_string());
    find_max_joltage_in_bank(&arr[max_joltage_digit_index+1..], joltage_digit-1, joltage);
}

fn read_file() -> Vec<Vec<u32>> {
    let mut content: Vec<Vec<u32>> = Vec::new();
    let file : Vec<String> = fs::read_to_string("../input/2025/day3.txt").unwrap_or_else(|err|{
        println!("Should have been able to open the file: {}", err);
        std::process::exit(1);
    }).lines().map(String::from).collect();

    for line in file{
        let mut line_content : Vec<u32> = Vec::new();
        for c in line.chars(){
            line_content.push(c.to_digit(32).unwrap());
        }
        content.push(line_content);
    }
    content
}

fn sort(arr: &mut [u32]){
    if arr.len() < 2 {
        return;
    }
    let mid = arr.len()/2;
    sort(&mut arr[..mid]);
    sort(&mut arr[mid..]);
    let (left,right) = arr.split_at(mid);
    let mut merged :Vec<u32> = Vec::with_capacity(arr.len());
    let (mut i, mut j) = (0,0);
    while i < left.len() && j < right.len() {
        if left[i] < right[j]{
            merged.push(right[j]);
            j+=1;
        } else{
            merged.push(left[i]);
            i+=1;
        }
    }

    while i < left.len(){
        merged.push(left[i]);
        i+=1;
    }
    while j < right.len() {
        merged.push(right[j]);
        j+=1;
    }
    arr.copy_from_slice(&merged);
}
