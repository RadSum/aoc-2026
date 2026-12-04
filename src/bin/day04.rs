use aoc2026::read_input;

#[derive(Clone, Copy)]
enum Inst {
    Any,
    Char(char),
}

impl Inst {
    fn from_char(c: char) -> Inst {
        match c {
            '?' => Inst::Any,
            'r' | 'o' | 'y' | 'b' | 'g' | 'v' => Inst::Char(c),
            _ => panic!("Invalid input"),
        }
    }
}

fn solve_barcode_line(line: &[Inst]) -> u64 {
    let max_size = line.len();
    let mut tmp: Vec<Inst> = Vec::with_capacity(max_size - 1);

    for curr in 1..max_size {
        let mut chunks = line.chunks(curr);
        let first = chunks.next().unwrap();
        tmp.clear();
        tmp.extend_from_slice(first);

        let mut valid = true;
        'outer: for chunk in chunks {
            for i in 0..curr.min(chunk.len()) {
                match (tmp[i], chunk[i]) {
                    (Inst::Any, a) => tmp[i] = a,
                    (Inst::Char(c), Inst::Char(d)) if c != d => {
                        valid = false;
                        break 'outer;
                    }
                    _ => {}
                }
            }
        }
        if valid {
            return curr as u64;
        }
    }

    max_size as u64
}

fn part1(input: &Vec<Vec<Inst>>) -> u64 {
    input.iter().map(|l| solve_barcode_line(l)).sum()
}

fn part2(input: &Vec<Vec<Inst>>) -> u64 {
    let concated = input.concat();
    solve_barcode_line(&concated)
}

fn main() {
    let input: Vec<_> = read_input(4)
        .lines()
        .map(|l| l.chars().map(Inst::from_char).collect::<Vec<_>>())
        .collect();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
