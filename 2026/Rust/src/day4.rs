fn shortest_valid_sequence_length(barcode: &[u8]) -> usize {
    let n = barcode.len();

    for p in 1..n {
        let mut slots: Vec<u8> = vec![b'?'; p];
        let mut ok = true;
        for i in 0..n {
            let k = i % p;
            if barcode[i] != b'?' {
                if slots[k] == b'?' {
                    slots[k] = barcode[i];
                // conflict
                } else if slots[k] != barcode[i] {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            return p;
        }
    }
    1
}

fn solve_part_one(data: &str) -> usize {
    data.lines()
        .map(|barcode| shortest_valid_sequence_length(barcode.as_bytes()))
        .sum()
}

fn solve_part_two(data: &str) -> usize {
    let barcode: Vec<u8> = data.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    shortest_valid_sequence_length(&barcode)
}

fn main() {
    let test = include_str!("../input/day_4.test");
    let test_2 = include_str!("../input/day_4_2.test");
    let prod = include_str!("../input/day_4.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    println!("part_2 test: {:?}", solve_part_two(test_2));
    println!("part_2 prod: {:?}", solve_part_two(prod));
}
