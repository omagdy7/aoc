use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum ValidOp {
    Mul(usize),
    Div(usize),
    Replace((usize, usize)),
    Put(usize),
    ConvertToOct,
    Backspace,
}

fn execute_ops(start: String, ops: &Vec<ValidOp>) -> String {
    let mut cur = start;
    for op in ops {
        match op {
            ValidOp::Mul(x) => {
                cur = {
                    let tmp = (cur.parse::<usize>().unwrap() * x).to_string();
                    if tmp.len() > 4 { cur } else { tmp }
                }
            }
            ValidOp::Div(x) => cur = (cur.parse::<usize>().unwrap() / x).to_string(),
            ValidOp::Replace((a, b)) => cur = cur.replace(&a.to_string(), &b.to_string()),
            ValidOp::Put(x) => {
                if cur == "0" {
                    cur = cur.replace("0", &x.to_string());
                } else {
                    if cur.len() < 4 {
                        cur.push((b'0' + *x as u8) as char);
                    }
                }
            }
            ValidOp::ConvertToOct => {
                let n = cur.parse::<usize>().unwrap();
                cur = {
                    let tmp = format!("{n:o}");
                    if tmp.len() > 4 { cur } else { tmp }
                };
            }
            ValidOp::Backspace => {
                let _ = cur.pop();
                if cur.is_empty() {
                    cur = "0".to_string();
                }
            }
        };
    }
    cur
}

impl From<&str> for ValidOp {
    fn from(value: &str) -> Self {
        let bytes = value.as_bytes();
        match bytes[1] {
            b'o' => ValidOp::ConvertToOct,
            b'b' => ValidOp::Backspace,
            b'*' => ValidOp::Mul((bytes[2] - b'0') as usize),
            b'/' => ValidOp::Div((bytes[2] - b'0') as usize),
            b'0'..=b'9' => match bytes[2] {
                b']' => ValidOp::Put((bytes[1] - b'0') as usize),
                b'-' => ValidOp::Replace(((bytes[1] - b'0') as usize, (bytes[4] - b'0') as usize)),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    }
}

fn bfs(valid_ops: &[ValidOp], seen: &mut HashSet<String>, max_depth: Option<usize>) {
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    queue.push_back(("0".to_string(), 0));
    seen.insert("0".to_string());
    while let Some((first, depth)) = queue.pop_front() {
        if max_depth.is_some_and(|limit| depth >= limit) {
            continue;
        }
        for op in valid_ops {
            let num = execute_ops(first.clone(), &vec![*op]);
            if !seen.contains(&num) {
                seen.insert(num.clone());
                queue.push_back((num, depth + 1));
            }
        }
    }
}

fn solve_part_one(data: &str) -> usize {
    let mut valid_ops = vec![];
    for op in data.split(' ') {
        valid_ops.push(ValidOp::from(op));
    }
    let mut seen = HashSet::new();
    bfs(&valid_ops, &mut seen, Some(3));
    seen.iter().map(|num| num.parse::<usize>().unwrap()).sum()
}

fn solve_part_two(data: &str) -> usize {
    let mut valid_ops = vec![];
    for op in data.split(' ') {
        valid_ops.push(ValidOp::from(op));
    }
    let mut seen = HashSet::new();
    bfs(&valid_ops, &mut seen, None);
    seen.iter().map(|num| num.parse::<usize>().unwrap()).sum()
}

fn main() {
    let test = include_str!("../input/day_5.test");
    let prod = include_str!("../input/day_5.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    println!("part_2 test: {:?}", solve_part_two(test));
    println!("part_2 prod: {:?}", solve_part_two(prod));
}
