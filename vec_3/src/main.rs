use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let grid: Vec<Vec<char>> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let mut part1 = 0;
    let mut part2 = 0;

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] != '#' {
                continue;
            }

            for y2 in y..grid.len() {
                for x2 in x + 1..grid[y2].len() {
                    if grid[y2][x2] != '#' {
                        continue;
                    }

                    let dx = x2 as isize - x as isize;
                    let dy = y2 as isize - y as isize;

                    if is_tree(&grid, x as isize - dy, y as isize + dx)
                        && is_tree(&grid, x2 as isize - dy, y2 as isize + dx)
                    {
                        part2 += 1;

                        if dy == 0 {
                            part1 += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn is_tree(grid: &[Vec<char>], x: isize, y: isize) -> bool {
    if x < 0 || y < 0 {
        return false;
    }

    grid.get(y as usize)
        .and_then(|row| row.get(x as usize))
        == Some(&'#')
}
