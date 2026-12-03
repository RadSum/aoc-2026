use aoc2026::read_input;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Square {
    Tree,
    Ground,
}

fn input_to_square(c: char) -> Square {
    match c {
        '#' => Square::Tree,
        '.' => Square::Ground,
        _ => panic!("Invalid input"),
    }
}

fn get_tree_positions(grid: &Vec<Vec<Square>>) -> Vec<(isize, isize)> {
    let mut trees = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, s) in line.iter().enumerate() {
            if *s == Square::Tree {
                trees.push((x as isize, y as isize));
            }
        }
    }
    trees
}

fn check_is_tree_with_oob(pos: (isize, isize), grid: &Vec<Vec<Square>>) -> bool {
    pos.0 >= 0
        && pos.0 < grid[0].len() as isize
        && pos.1 >= 0
        && pos.1 < grid.len() as isize
        && grid[pos.1 as usize][pos.0 as usize] == Square::Tree
}

fn part1(input: &Vec<Vec<Square>>) -> u64 {
    let width = input[0].len();
    let height = input.len();

    let mut result = 0;

    for (y, line) in input.iter().enumerate() {
        let remaining_y = height - y;

        for (x, val) in line.iter().enumerate() {
            if *val == Square::Ground {
                continue;
            }

            let remaining_x = width - x;
            let max_square = remaining_x.min(remaining_y);

            for offset in 1..max_square {
                let top_right = input[y][x + offset];
                let down_left = input[y + offset][x];
                let down_right = input[y + offset][x + offset];
                if top_right == Square::Tree
                    && down_left == Square::Tree
                    && down_right == Square::Tree
                {
                    result += 1;
                }
            }
        }
    }

    result
}

fn part2(input: &Vec<Vec<Square>>) -> u64 {
    let trees = get_tree_positions(input);
    let mut result = 0;

    for (x1, y1) in &trees {
        for (x2, y2) in &trees {
            if x1 == x2 && y1 == y2 {
                continue;
            }

            let dx = (y1 - y2) * -1;
            let dy = x1 - x2;

            if check_is_tree_with_oob((x1 + dx, y1 + dy), input)
                && check_is_tree_with_oob((x2 + dx, y2 + dy), input)
            {
                result += 1;
            }
        }
    }

    result / 4
}

fn main() {
    let input: Vec<_> = read_input(3)
        .lines()
        .map(|line| line.chars().map(input_to_square).collect::<Vec<Square>>())
        .collect();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
