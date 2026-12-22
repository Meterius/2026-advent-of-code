use anyhow::{Context, bail};
use itertools::{Itertools, Position};
use ndarray::{Array1, Array2, array, s};
use regex::Regex;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
enum Constraint {
    Position(String, (isize, isize)),
    Relative(String, (String, (isize, isize))),
    Between(String, (String, String)),
}

impl Constraint {
    fn node(&self) -> &str {
        match self {
            Constraint::Between(node, _) => node.as_str(),
            Constraint::Position(node, _) => node.as_str(),
            Constraint::Relative(node, _) => node.as_str(),
        }
    }

    fn solve(&self, positions: &HashMap<&str, (isize, isize)>) -> Option<(isize, isize)> {
        match self {
            Constraint::Position(_, (x, y)) => Some((*x, *y)),
            Constraint::Relative(_, (other, (x, y))) => positions
                .get(other.as_str())
                .map(|other_pos| (other_pos.0 + x, other_pos.1 + y)),
            Constraint::Between(_, (a, b)) => {
                if let Some(a_pos) = positions.get(a.as_str())
                    && let Some(b_pos) = positions.get(b.as_str())
                {
                    let x = (a_pos.0 + b_pos.0) / 2;
                    let y = (a_pos.1 + b_pos.1) / 2;
                    Some((x, y))
                } else {
                    None
                }
            }
        }
    }
}

impl<'a> Constraint {
    fn nodes(&'a self) -> impl Iterator<Item = &'a str> {
        let mut nodes = vec![self.node()];
        match self {
            Constraint::Position(_, _) => {}
            Constraint::Relative(_, (other, _)) => {
                nodes.push(other.as_str());
            }
            Constraint::Between(_, (a, b)) => {
                nodes.push(a.as_str());
                nodes.push(b.as_str());
            }
        }
        nodes.into_iter()
    }

    fn dependencies(&'a self) -> impl Iterator<Item = &'a str> {
        let mut dependencies = Vec::new();
        match self {
            Constraint::Position(_, _) => {}
            Constraint::Relative(_, (other, _)) => {
                dependencies.push(other.as_str());
            }
            Constraint::Between(_, (a, b)) => {
                dependencies.push(a.as_str());
                dependencies.push(b.as_str());
            }
        }
        dependencies.into_iter()
    }
}

fn parse_constraint(line: &str) -> anyhow::Result<Constraint> {
    let caps = Regex::new("^([A-Z]+) is (.+)$")?
        .captures(line.trim())
        .context("invalid format")?;

    let node = caps.get(1).context("invalid format")?.as_str().to_string();
    let const_str = caps.get(2).context("invalid format")?.as_str();

    if let Some(const_caps) = Regex::new("^at ([+-]?[0-9]+),([+-]?[0-9]+)$")?.captures(const_str) {
        let x = const_caps
            .get(1)
            .context("invalid format")?
            .as_str()
            .parse::<isize>()?;
        let y = const_caps
            .get(2)
            .context("invalid format")?
            .as_str()
            .parse::<isize>()?;

        Ok(Constraint::Position(node, (x, y)))
    } else if let Some(const_caps) =
        Regex::new("^([+-]?[0-9]+),([+-]?[0-9]+) from ([A-Z]+)$")?.captures(const_str)
    {
        let x = const_caps
            .get(1)
            .context("invalid format")?
            .as_str()
            .parse::<isize>()?;
        let y = const_caps
            .get(2)
            .context("invalid format")?
            .as_str()
            .parse::<isize>()?;
        let other = const_caps
            .get(3)
            .context("invalid format")?
            .as_str()
            .to_string();

        Ok(Constraint::Relative(node, (other, (x, y))))
    } else if let Some(const_caps) =
        Regex::new("^between ([A-Z]+) and ([A-Z]+)$")?.captures(const_str)
    {
        let a = const_caps
            .get(1)
            .context("invalid format")?
            .as_str()
            .to_string();
        let b = const_caps
            .get(2)
            .context("invalid format")?
            .as_str()
            .to_string();

        Ok(Constraint::Between(node, (a, b)))
    } else {
        bail!("invalid format");
    }
}

pub fn solve_part1(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let constraints = reader
        .lines()
        .map(|line| parse_constraint(line?.as_str()))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut positions = HashMap::<&str, (isize, isize)>::new();

    let mut cnst_deps = HashMap::<&str, Vec<&Constraint>>::new();

    let mut queue = Vec::new();

    for constraint in constraints.iter() {
        if let Some(pos) = constraint.solve(&positions) {
            if let Entry::Vacant(entry) = positions.entry(constraint.node()) {
                entry.insert(pos);
                queue.push(constraint.node());
            }
        } else {
            for other in constraint.dependencies() {
                cnst_deps
                    .entry(other)
                    .and_modify(|deps| deps.push(constraint))
                    .or_insert_with(|| vec![constraint]);
            }
        }
    }

    while let Some(node) = queue.pop() {
        if let Some(node_constraints) = cnst_deps.get(node) {
            for constraint in node_constraints {
                if let Some(pos) = constraint.solve(&positions)
                    && let Entry::Vacant(entry) = positions.entry(constraint.node())
                {
                    entry.insert(pos);
                    queue.push(constraint.node());
                }
            }
        }
    }

    Ok(format!("{:?}", positions.get("SHOVEL")))
}

fn unimodular_row_reduce_column(
    a: &mut Array2<isize>,
    t: &mut Array2<isize>,
    start_row: usize,
    col: usize,
) {
    if (start_row..a.dim().0).all(|i| a[(i, col)] == 0) {
        return;
    }

    loop {
        let mut lead = None;

        for i in start_row..a.dim().0 {
            if a[(i, col)] != 0 && lead.is_none_or(|lead| a[(lead, col)].abs() > a[(i, col)].abs())
            {
                lead = Some(i);
            }
        }

        let Some(lead) = lead else {
            break;
        };

        if (start_row..a.dim().0).all(|i| i == lead || a[(i, col)] == 0) {
            break;
        }

        for i in start_row..a.dim().0 {
            if i != lead {
                let factor = -(a[(i, col)] / a[(lead, col)]);

                let (mut t_i, t_lead) = t.multi_slice_mut((s![i, ..], s![lead, ..]));
                t_i += &(factor * &t_lead);

                let (mut a_i, a_lead) = a.multi_slice_mut((s![i, ..], s![lead, ..]));
                a_i += &(factor * &a_lead);
            }
        }
    }

    let Some(lead) = (start_row..a.dim().0).filter(|i| a[(*i, col)] != 0).next() else {
        return;
    };

    if lead == start_row {
        if a[(lead, col)] < 0 {
            t.row_mut(lead).mapv_inplace(|x| -x);
            a.row_mut(lead).mapv_inplace(|x| -x);
        }
    } else {
        (0..a.ncols()).for_each(|j| a.swap((lead, j), (start_row, j)));
        (0..t.ncols()).for_each(|j| t.swap((lead, j), (start_row, j)));
    }

    if a[(start_row, col)] < 0 {
        t.row_mut(start_row).mapv_inplace(|x| -x);
        a.row_mut(start_row).mapv_inplace(|x| -x);
    }
}

fn row_echelon(mut a: Array2<isize>) -> (Array2<isize>, Array2<isize>) {
    let mut t = Array2::<isize>::from_diag_elem(a.nrows(), 1);

    let mut start_row = 0;

    for col in 0..a.ncols() {
        if start_row == a.nrows() {
            break;
        }

        unimodular_row_reduce_column(&mut a, &mut t, start_row, col);

        if a[(start_row, col)] != 0 {
            start_row += 1;
        }
    }

    (a, t)
}

fn find_integral_solution(a: &Array2<isize>, b: &Array1<isize>) -> Option<Array1<isize>> {
    let (r, t) = row_echelon(a.t().to_owned());

    let r_t = r.t();

    let mut k = Array1::<isize>::zeros(a.ncols());
    let mut pivot = 0;

    for i in 0..a.nrows() {
        let residual = b[i] - r_t.row(i).dot(&k);

        if pivot < k.len() && r_t[(i, pivot)] != 0 {
            let d = r_t[(i, pivot)];

            if residual % d != 0 {
                return None;
            }

            k[pivot] = residual / d;
            pivot += 1;
        } else if residual != 0 {
            return None;
        }
    }

    let x = t.t().dot(&k);

    if a.dot(&x) == b { Some(x) } else { None }
}

pub fn solve_part2(input_file: File) -> anyhow::Result<String> {
    let target_node = "X";

    let reader = BufReader::new(input_file);

    let constraints = reader
        .lines()
        .map(|line| parse_constraint(line?.as_str()))
        .collect::<anyhow::Result<Vec<_>>>()?;

    // for performance, remove constraints not connected to target node

    let mut node_neighbors = HashMap::<&str, HashSet<&str>>::new();

    for constraint in constraints.iter() {
        let mut prev = None;

        for node in constraint.nodes() {
            if let Some(prev) = prev {
                node_neighbors
                    .entry(prev)
                    .and_modify(|n| {
                        n.insert(node);
                    })
                    .or_insert_with(|| HashSet::from([node]));

                node_neighbors
                    .entry(node)
                    .and_modify(|n| {
                        n.insert(prev);
                    })
                    .or_insert_with(|| HashSet::from([prev]));
            }

            prev = Some(node);
        }
    }

    let mut discovered = HashSet::new();
    discovered.insert(target_node);

    let mut queue = vec![target_node];

    while let Some(node) = queue.pop() {
        let Some(neighbors) = node_neighbors.get(node) else {
            continue;
        };
        for other in neighbors.iter() {
            if discovered.insert(other) {
                queue.push(other);
            }
        }
    }

    let constraints = constraints
        .iter()
        .filter(|constraint| constraint.nodes().any(|other| discovered.contains(other)))
        .collect_vec();

    // convert and solve equivalent integral linear system

    let mut next_node_idx = 0;
    let mut node_idx = HashMap::new();
    for constraint in constraints.iter() {
        for node in constraint.nodes() {
            if let Entry::Vacant(entry) = node_idx.entry(node) {
                entry.insert(next_node_idx);
                next_node_idx += 1;
            }
        }
    }

    let mut a = Array2::zeros((constraints.len() * 2, node_idx.len() * 2));
    let mut b = Array1::zeros(constraints.len() * 2);

    let get_node_j_x = |node: &str| node_idx.get(node).cloned().unwrap_or(0) * 2;
    let get_node_j_y = |node: &str| get_node_j_x(node) + 1;

    for (i, constraint) in constraints.iter().enumerate() {
        let i_x = 2 * i;
        let i_y = i_x + 1;

        let mut set_node_fact = |node: &str, fact: isize| {
            let j_x = get_node_j_x(node);
            let j_y = get_node_j_y(node);

            a[(i_x, j_x)] = fact;
            a[(i_y, j_y)] = fact;
        };

        let mut set_offset = |(x, y): (isize, isize)| {
            b[i_x] = x;
            b[i_y] = y;
        };

        match constraint {
            Constraint::Position(node, pos) => {
                set_node_fact(node, 1);
                set_offset(*pos);
            }
            Constraint::Relative(node, (other, offset)) => {
                set_node_fact(node, 1);
                set_node_fact(other, -1);
                set_offset(*offset);
            }
            Constraint::Between(node, (a, b)) => {
                set_node_fact(node, 2);
                set_node_fact(a, -1);
                set_node_fact(b, -1);
            }
        }
    }

    // scale integral solution space by 2 to allow for middle point positions
    b.mapv_inplace(|x| 2 * x);
    let sol = find_integral_solution(&a, &b).map(|sol| {
        (
            sol[get_node_j_x(target_node)] / 2,
            sol[get_node_j_y(target_node)] / 2,
        )
    });

    Ok(format!("{sol:?}"))
}
