use std::collections::{BTreeMap, HashMap};

fn solve_part_one(data: &str) -> usize {
    let mut freq_map: BTreeMap<&str, usize> = BTreeMap::new();
    for line in data.lines() {
        let (from, tos) = line.split_once('-').unwrap();
        let targets: Vec<&str> = tos.split(',').collect();
        for target in targets {
            let new_val: usize = freq_map.get(&from).unwrap_or(&0) + 1;
            freq_map.insert(from, new_val);
            freq_map.insert(target, freq_map.get(&target).unwrap_or(&0) + 1);
        }
    }
    dbg!(&freq_map);
    let best_key = freq_map.iter().max_by_key(|&(_, &v)| v).map(|(k, _)| k);
    best_key.unwrap().parse::<usize>().unwrap()
}

fn solve_part_two(data: &str) -> usize {
    todo!()
}

fn main() {
    let test = include_str!("../input/day_6.test");
    let prod = include_str!("../input/day_6.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    // println!("part_2 test: {:?}", solve_part_two(test));
    // println!("part_2 prod: {:?}", solve_part_two(prod));
}
