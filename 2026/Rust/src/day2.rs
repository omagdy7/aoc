use std::collections::HashMap;

fn build_distance_matrix(waypoint: &str) -> HashMap<(char, char), usize> {
    let waypoint: Vec<char> = waypoint.chars().collect();
    let len = waypoint.len();
    let mut distance_matrix = HashMap::new();
    for i in 0..len {
        for j in 0..len {
            if i == j {
                distance_matrix.insert((waypoint[i], waypoint[j]), len);
            } else if j > i {
                distance_matrix.insert((waypoint[i], waypoint[j]), j - i);
            } else {
                distance_matrix.insert((waypoint[i], waypoint[j]), len - j.abs_diff(i));
            }
        }
    }
    distance_matrix
}

fn solve_part_one(data: &str) -> usize {
    let distance_matrix = build_distance_matrix("roygbv");
    let mut ans = 0;
    let mut cur_char = 'r';
    for char in data.trim().chars() {
        let distance = distance_matrix.get(&(cur_char, char)).unwrap();
        ans += distance;
        cur_char = char;
    }
    ans
}

const ORDER: &str = "rvbgyo";

fn rank(c: char) -> usize {
    ORDER.find(c).unwrap_or(ORDER.len())
}

fn solve_part_two(data: &str) -> usize {
    let distance_matrix = build_distance_matrix("roygbv");
    let mut chars: Vec<char> = data.trim().chars().collect();
    chars.sort_by_key(|&c| rank(c));
    let mut ans = 0;
    let mut cur_char = 'r';
    for char in chars {
        let distance = distance_matrix.get(&(cur_char, char)).unwrap();
        ans += distance;
        cur_char = char;
    }
    ans
}

fn main() {
    let test = include_str!("../input/day_2.test");
    let prod = include_str!("../input/day_2.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    println!("part_2 test: {:?}", solve_part_two(test));
    println!("part_2 prod: {:?}", solve_part_two(prod));
}
