use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug, Default)]
struct LightGraph {
    nodes: HashMap<LightId, Vec<LightId>>,
}

type LightId = usize;

impl LightGraph {
    fn new() -> Self {
        Self::default()
    }

    fn add_node(&mut self, id: LightId) {
        self.nodes.entry(id).or_insert_with(|| vec![]);
    }

    fn connect(&mut self, from: LightId, to: LightId) {
        self.add_node(from);
        self.add_node(to);

        if let Some(light) = self.nodes.get_mut(&from) {
            light.push(to);
        }
        if let Some(light) = self.nodes.get_mut(&to) {
            light.push(from);
        }
    }
}

fn get_corners(graph: &LightGraph) -> [LightId; 4] {
    let mut corners = [0, 0, 0, 0];
    let mut next = 0;
    for (key, val) in &graph.nodes {
        if val.len() == 2 {
            corners[next] = *key;
            next += 1;
        }
    }
    corners
}

fn bfs(start: LightId, corner: LightId, graph: &LightGraph) -> Option<usize> {
    if start == corner {
        return Some(0);
    }

    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();

    seen.insert(start);
    queue.push_back((start, 0usize));

    while let Some((node, depth)) = queue.pop_front() {
        if let Some(neighbours) = graph.nodes.get(&node) {
            for &neighbour in neighbours {
                if neighbour == corner {
                    return Some(depth + 1);
                }
                if seen.insert(neighbour) {
                    queue.push_back((neighbour, depth + 1));
                }
            }
        }
    }

    None
}

fn solve_part_one(data: &str) -> usize {
    let mut nodes = LightGraph::new();
    for line in data.lines() {
        let (from, targets) = line.split_once('-').unwrap();
        let source = from.parse::<usize>().expect("should parse to usize");
        nodes.add_node(source);
        for target in targets
            .split(',')
            .map(|t| t.parse().expect("should be parsable to usize"))
        {
            nodes.add_node(target);
            nodes.connect(source, target);
        }
    }
    let corners = get_corners(&nodes);
    for node in nodes.nodes.keys() {
        let first = bfs(*node, corners[0], &nodes);
        if corners
            .iter()
            .all(|corner| first == bfs(*node, *corner, &nodes))
        {
            return *node;
        }
    }
    42
}
fn solve_part_two(data: &str) -> usize {
    todo!();
}

fn main() {
    let test = include_str!("../input/day_6.test");
    let prod = include_str!("../input/day_6.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    // println!("part_2 test: {:?}", solve_part_two(test));
    // println!("part_2 prod: {:?}", solve_part_two(prod));
}
