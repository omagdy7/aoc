#[derive(Debug, Default, Clone)]
struct Item {
    freq: usize,
    val: usize,
}

fn solve_part_one(data: &str) -> usize {
    let mut freq = vec![Item::default(); 1000];
    data.lines().for_each(|line| {
        let value = line.parse::<usize>().expect("should be parsable to usize");
        freq[value] = Item {
            freq: freq[value].freq + 1,
            val: value,
        };
    });
    freq.sort_by(|a, b| b.freq.cmp(&a.freq));
    freq.iter().take(3).map(|item| item.val).product()
}

fn solve_part_two(data: &str) -> usize {
    let mut freq = vec![Item::default(); 1000];
    data.lines().for_each(|line| {
        let value = line.parse::<usize>().expect("should be parsable to usize");
        freq[value] = Item {
            freq: freq[value].freq + 1,
            val: value,
        };
    });
    let mut freq: Vec<Item> = freq.into_iter().filter(|item| item.freq > 0).collect();
    freq.sort_by(|a, b| b.freq.cmp(&a.freq));
    freq.iter().rev().take(3).map(|item| item.val).product()
}

fn main() {
    let test = include_str!("../input/day_1.test");
    let prod = include_str!("../input/day_1.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    println!("part_2 test: {:?}", solve_part_two(test));
    println!("part_2 prod: {:?}", solve_part_two(prod));
}
