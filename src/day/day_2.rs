use anyhow::anyhow;
use priority_queue::PriorityQueue;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;
use std::str::FromStr;

pub const ORDER_LEN: usize = 6;
pub const ORDER: [char; ORDER_LEN] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve_part1(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);

    let program = reader.lines().next().expect("missing line")?;

    let mut index = 0;
    let mut dist = 0;

    for next_pos in program.chars() {
        let next_index = ORDER
            .iter()
            .position(|&c| c == next_pos)
            .expect("invalid input");

        dist += if next_index > index {
            (next_index - index) as isize
        } else {
            ((ORDER_LEN - index) + next_index) as isize
        };

        index = next_index;
    }

    Ok(dist)
}

pub fn solve_part2(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);

    let program = reader.lines().next().expect("missing line")?;

    let mut total_color_count = 0;
    let mut color_count = HashMap::<char, usize>::new();

    for color in program.chars() {
        color_count
            .entry(color)
            .and_modify(|v| *v += 1)
            .or_insert(1);
        total_color_count += 1;
    }

    let mut dist = 0;
    let mut index = 0;

    for _ in 0..total_color_count {
        if let Some(&next_pos) = ORDER[0..=index]
            .iter()
            .rev()
            .filter(|cand| color_count.get(cand).is_some_and(|x| *x > 0))
            .next()
        {
            let next_index = ORDER
                .iter()
                .position(|&c| c == next_pos)
                .expect("invalid input");
            dist += ((ORDER_LEN - index) + next_index) as isize;
            index = next_index;
            color_count.entry(next_pos).and_modify(|c| *c -= 1);
        } else if let Some(&next_pos) = ORDER[index + 1..ORDER_LEN]
            .iter()
            .rev()
            .filter(|cand| color_count.get(cand).is_some_and(|x| *x > 0))
            .next()
        {
            let next_index = ORDER
                .iter()
                .position(|&c| c == next_pos)
                .expect("invalid input");
            dist += (next_index - index) as isize;
            index = next_index;
            color_count.entry(next_pos).and_modify(|c| *c -= 1);
        }
    }

    Ok(dist)
}
