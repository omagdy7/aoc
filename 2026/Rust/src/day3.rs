type Grid = Vec<Vec<char>>;

fn to_grid(data: &str) -> Grid {
    let mut grid: Vec<Vec<char>> = vec![];
    for line in data.lines() {
        let line = line.chars().collect();
        grid.push(line);
    }
    grid
}

fn solve_part_one(data: &str) -> usize {
    let grid = to_grid(data);
    let mut ans = 0;

    for (i, row) in grid.iter().enumerate() {
        for (j, ch) in row.iter().enumerate() {
            if *ch == '#' {
                for side_length in 1..std::cmp::min(grid.len(), row.len()) {
                    if i + side_length < grid.len() && j + side_length < grid[0].len() {
                        if grid[i + side_length][j] == '#'
                            && grid[i][j + side_length] == '#'
                            && grid[i + side_length][j + side_length] == '#'
                        {
                            ans += 1;
                        }
                    }
                }
            }
        }
    }
    ans
}

fn solve_part_two(data: &str) -> usize {
    let grid = to_grid(data);
    let mut ans = solve_part_one(data);
    for (i, row) in grid.iter().enumerate() {
        for (j, ch) in row.iter().enumerate() {
            if *ch == '#' {
                let rights_rem = row.len() - j - 1; // 3 
                let downs_rem = grid.len() - i - 1; // 4
                for rr in 1..=rights_rem {
                    for dr in 1..=downs_rem {
                        let ni = i + dr; // move down (dr) amount
                        let nj = j + rr; // move right (rr) amount

                        let mi = i + rr; // move down (rr) amount
                        let mj: i64 = j as i64 - dr as i64; // move left (dr) amount

                        if ni < grid.len() && nj < row.len() && mi < grid.len() && mi > 0 && mj >= 0
                        {
                            if grid[ni][nj] == '#' && grid[mi][mj as usize] == '#' {
                                if ni + rr < grid.len()
                                    && nj - dr > 0
                                    && grid[ni + rr][nj - dr] == '#'
                                {
                                    ans += 1
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    ans
}

fn main() {
    let test = include_str!("../input/day_3.test");
    let prod = include_str!("../input/day_3.prod");
    println!("part_1 test: {:?}", solve_part_one(test));
    println!("part_1 prod: {:?}", solve_part_one(prod));
    println!("part_2 test: {:?}", solve_part_two(test));
    println!("part_2 prod: {:?}", solve_part_two(prod));
}
