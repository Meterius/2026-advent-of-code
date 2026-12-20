use priority_queue::PriorityQueue;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use anyhow::anyhow;

pub fn solve_part1(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);
    let ids: Vec<u64> = reader
        .lines()
        .map(|line| -> anyhow::Result<u64> {
            anyhow::Ok(u64::from_str(line?.as_str())?)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut queue = PriorityQueue::<u64, u64>::new();

    for id in ids.into_iter() {
        queue.push(id, queue.get_priority(&id).unwrap_or(&0) + 1);
    }

    let mut res = 1;

    for _ in 0..3 {
        res *= queue.pop().ok_or_else(|| anyhow!("Not enough ids"))?.0 as isize;
    }

    Ok(res)
}

pub fn solve_part2(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);
    let ids: Vec<u64> = reader
        .lines()
        .map(|line| -> anyhow::Result<u64> {
            anyhow::Ok(u64::from_str(line?.as_str())?)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut queue = PriorityQueue::<u64, i64>::new();

    for id in ids.into_iter() {
        queue.push(id, queue.get_priority(&id).unwrap_or(&0) - 1);
    }

    let mut res = 1;

    for _ in 0..3 {
        res *= queue.pop().ok_or_else(|| anyhow!("Not enough ids"))?.0 as isize;
    }

    Ok(res)
}
