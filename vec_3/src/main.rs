use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
let grid: Vec<Vec<char>> = input
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .map(|line| line.chars().collect())
    .collect();
    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;

    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != '#' {
                continue;
            }

            for d in 1..width - x {
                if d > y {
                    break;
                }

                if grid[y][x + d] == '#'
                    && grid[y - d][x + d] == '#'
                    && grid[y - d][x] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    println!("Squares: {count}");
}
