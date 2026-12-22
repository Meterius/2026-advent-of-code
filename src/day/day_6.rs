use anyhow::Context;
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve_part1(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let mut nodes = HashMap::<isize, Vec<isize>>::new();

    let mut connect = |a: isize, b: isize| {
        nodes
            .entry(a)
            .and_modify(|n| n.push(b))
            .or_insert_with(|| vec![b]);
        nodes
            .entry(b)
            .and_modify(|n| n.push(a))
            .or_insert_with(|| vec![a]);
    };

    for line_res in reader.lines() {
        let line = line_res?;
        let (first, rest) = line.split("-").collect_tuple().context("invalid format")?;

        let a = first.parse::<isize>()?;

        for b_res in rest.split(",").map(|b| b.parse::<isize>()) {
            let b = b_res?;
            connect(a, b);
        }
    }

    let mut rem = HashSet::new();
    nodes.keys().for_each(|a| {
        rem.insert(*a);
    });

    let mut queue = VecDeque::new();

    for corner in nodes.iter().filter(|(_, n)| n.len() == 2).map(|(a, _)| *a) {
        rem.remove(&corner);
        queue.push_back(corner);
    }

    while rem.len() > 1
        && let Some(a) = queue.pop_front()
    {
        if let Some(n) = nodes.get(&a) {
            for &b in n {
                if rem.remove(&b) {
                    queue.push_back(b);
                }
            }
        }
    }

    assert_eq!(rem.len(), 1);
    let center = rem.into_iter().next().context("err")?;

    Ok(center.to_string())
}

// const TARGET_COORDS: [(isize, (isize, isize)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
const TARGET_COORDS: [(isize, (isize, isize)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
// const QUERY_NODE: isize = 7;
const QUERY_NODE: isize = 2026;

pub fn solve_part2(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let mut nodes = HashMap::<isize, Vec<isize>>::new();

    let mut connect = |a: isize, b: isize| {
        nodes
            .entry(a)
            .and_modify(|n| n.push(b))
            .or_insert_with(|| vec![b]);
        nodes
            .entry(b)
            .and_modify(|n| n.push(a))
            .or_insert_with(|| vec![a]);
    };

    for line_res in reader.lines() {
        let line = line_res?;
        let (first, rest) = line.split("-").collect_tuple().context("invalid format")?;

        let a = first.parse::<isize>()?;

        for b_res in rest.split(",").map(|b| b.parse::<isize>()) {
            let b = b_res?;
            connect(a, b);
        }
    }

    let width = nodes.len().isqrt();

    let mut rem = HashSet::new();
    nodes.keys().for_each(|a| {
        rem.insert(*a);
    });

    let corners = nodes
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(a, _)| *a)
        .collect_vec();

    let top_left_corner = corners.iter().cloned().next().context("missing corner")?;

    let mut coords = HashMap::<isize, (isize, isize)>::new();
    coords.insert(top_left_corner, (0, 0));

    let mut curr = *nodes
        .get(&top_left_corner)
        .and_then(|n| {
            n.iter()
                .find(|b| nodes.get(b).is_some_and(|nb| nb.len() <= 3))
        })
        .context("err")?;

    let mut dist = 1;
    coords.insert(curr, (0, 1));

    while let Some(n) = nodes.get(&curr)
        && n.len() == 3
    {
        for &b in n.iter() {
            if let Some(nb) = nodes.get(&b)
                && nb.len() <= 3
                && !coords.contains_key(&b)
            {
                coords.insert(b, (0, dist + 1));
                curr = b;
                dist += 1;
                break;
            }
        }
    }

    assert!(nodes.get(&curr).is_some_and(|n| n.len() == 2));

    let mut frontier = coords.keys().cloned().collect_vec();

    for y in 1..width as isize {
        let mut next_frontier = Vec::new();

        for a in frontier.into_iter() {
            if let Some(a_pos) = coords.get(&a)
                && let Some(n) = nodes.get(&a)
            {
                let x = a_pos.1;

                for &b in n {
                    if let std::collections::hash_map::Entry::Vacant(e) = coords.entry(b) {
                        e.insert((y, x));
                        next_frontier.push(b);
                    }
                }
            }
        }

        frontier = next_frontier;
    }

    let mut query_pos_transformed = None;

    'check_orientation: for rot in [
        [[1, 0], [0, 1]],
        [[0, 1], [-1, 0]],
        [[-1, 0], [0, -1]],
        [[0, -1], [1, 0]],
    ]
    .into_iter()
    {
        for flip in [false, true].into_iter() {
            let transform = |pos: &(isize, isize)| -> (isize, isize) {
                let pos_rot = (
                    pos.0 * rot[0][0] + pos.1 * rot[1][0],
                    pos.0 * rot[0][1] + pos.1 * rot[1][1],
                );

                if flip {
                    (pos_rot.1, pos_rot.0)
                } else {
                    pos_rot
                }
            };

            let mut offset = None;

            'check_target: for (a, pos_target) in TARGET_COORDS.iter() {
                if let Some(a_pos) = coords.get(a) {
                    let a_pos_tr = transform(a_pos);
                    let a_offset = (pos_target.0 - a_pos_tr.0, pos_target.1 - a_pos_tr.1);

                    if offset.is_none() {
                        offset = Some(a_offset);
                    } else if offset != Some(a_offset) {
                        offset = None;
                        break 'check_target;
                    }
                }
            }

            if let Some(offset) = offset {
                if let Some(query_pos) = coords.get(&QUERY_NODE) {
                    let query_pos_tr = transform(query_pos);
                    query_pos_transformed =
                        Some((query_pos_tr.0 + offset.0, query_pos_tr.1 + offset.1));
                }

                break 'check_orientation;
            }
        }
    }

    Ok(format!("{query_pos_transformed:?}"))
}
