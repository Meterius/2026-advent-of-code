use anyhow::{Context, bail};
use log::debug;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn find_shortest_rep(code: Vec<char>) -> usize {
    let mut instruction_count = code.len();

    for w in 1..code.len() {
        let mut conflict = false;

        'conflict_search: for i in 0..w {
            let mut inst = None;

            for k in 0..code.len().div_ceil(w) {
                let j = i + k * w;

                if j >= code.len() {
                    break;
                }

                let val = match code[j] {
                    '?' => None,
                    v => Some(v),
                };

                if let Some(val) = val {
                    if let Some(inst) = inst {
                        if inst != val {
                            conflict = true;
                            break 'conflict_search;
                        }
                    } else {
                        inst = Some(val);
                    }
                }
            }
        }

        if !conflict {
            instruction_count = w;
            break;
        }
    }

    instruction_count
}

pub fn solve_part1(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.context("error parsing line"))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut total = 0;

    for line in lines.into_iter() {
        let code = line.chars().collect::<Vec<_>>();

        let instruction_count = find_shortest_rep(code);

        debug!("Line {line}");
        debug!("\tRequired: {instruction_count}");
        total += instruction_count as isize;
    }

    Ok(total.to_string())
}

pub fn solve_part2(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.context("error parsing line"))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut code = Vec::new();

    for line in lines {
        for x in line.chars() {
            match x {
                'r' | 'g' | 'b' | 'v' | 'o' | 'y' | '?' => {}
                _ => bail!("Invalid character \"{x}\""),
            }
            code.push(x);
        }
    }

    Ok(find_shortest_rep(code).to_string())
}
