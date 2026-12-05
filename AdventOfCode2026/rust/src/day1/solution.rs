use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn get_ids() -> HashMap<String, i32>{
    let file = File::open("src/day1/data.txt").unwrap();
    let reader = BufReader::new(file);
    let mut ids : HashMap<String, i32> = HashMap::new();
    for line in reader.lines(){
        let id = line.unwrap();
        let value = ids.entry(id).or_insert(0);
        *value += 1;
    } 
    return ids;  
}

pub fn solution_part_1() -> i128{
    let ids = get_ids();
    let (mut max1,mut  id1) = (0,0);
    let (mut max2, mut id2) = (0,0);
    let (mut max3, mut id3) = (0,0);
    for (key, value) in &ids{
        if *value > max1{
            (max3, id3) = (max2, id2);
            (max2, id2) = (max1, id1);
            id1 = key.parse().unwrap();
            max1 = *value;
            continue;
        }
        if *value > max2{
            (max3, id3) = (max2, id2);
            id2 = key.parse().unwrap();
            max2 = *value;
            continue;
        }
        if *value > max3{
            id3 = key.parse().unwrap();
            max3 = *value;
            continue;
        }
    }
    return id1*id2*id3;
}

pub fn solution_part_2() -> i128{
    let ids = get_ids();
    let (mut min1,mut  id1) = (i32::MAX, 0);
    let (mut min2, mut id2) = (i32::MAX,0);
    let (mut min3, mut id3) = (i32::MAX,0);
    for (key, value) in &ids{
        if *value < min1{
            (min3, id3) = (min2, id2);
            (min2, id2) = (min1, id1);
            id1 = key.parse().unwrap();
            min1 = *value;
            continue;
        }
        if *value < min2{
            (min3, id3) = (min2, id2);
            id2 = key.parse().unwrap();
            min2 = *value;
            continue;
        }
        if *value < min3{
            id3 = key.parse().unwrap();
            min3 = *value;
            continue;
        }
    }
    return id1*id2*id3;
}