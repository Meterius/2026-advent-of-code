use anyhow::{Context, anyhow, bail};
use log::debug;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Grid {
    width: usize,
    height: usize,
    trees: Vec<bool>,
}

impl Grid {
    fn pos_to_index(&self, pos: (isize, isize)) -> Option<usize> {
        if pos.0 < 0 || pos.0 >= self.height as isize || pos.1 < 0 || pos.1 >= self.width as isize {
            None
        } else {
            Some(pos.0 as usize * self.width + pos.1 as usize)
        }
    }

    fn index_to_pos(&self, index: usize) -> (isize, isize) {
        ((index / self.width) as isize, (index % self.width) as isize)
    }

    fn parse_grid(lines: impl Iterator<Item = String>) -> anyhow::Result<Grid> {
        let mut width = None;
        let mut height = 0;

        let mut trees = Vec::new();

        for line in lines {
            if width.is_some_and(|width| width != line.len()) {
                bail!("inconsistent width");
            } else if width.is_none() {
                width = Some(line.len());
            }

            for x in line.chars() {
                trees.push(match x {
                    '.' => false,
                    '#' => true,
                    _ => bail!("invalid character"),
                });
            }

            height += 1;
        }

        Ok(Grid {
            width: width.ok_or_else(|| anyhow!("no lines"))?,
            height,
            trees,
        })
    }
}

pub fn solve_part1(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.context("error parsing line"))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let grid = Grid::parse_grid(lines.into_iter())?;

    debug!("Grid ({} / {}):", grid.height, grid.width);
    for y in 0..grid.height {
        let line: String = grid.trees[y * grid.width..(y + 1) * grid.width]
            .iter()
            .map(|tree| if *tree { '#' } else { '.' })
            .collect();

        debug!("\t{line}");
    }

    let mut total = 0;

    for y in 0..grid.height as isize {
        for x in 0..grid.width as isize {
            for w in 1..grid.width as isize - x {
                total += if [(y, x), (y, x + w), (y + w, x), (y + w, x + w)]
                    .into_iter()
                    .map(|pos| grid.pos_to_index(pos))
                    .all(|pos| pos.is_some_and(|pos| grid.trees[pos]))
                {
                    1
                } else {
                    0
                };
            }
        }
    }

    Ok(total)
}

pub fn solve_part2(input_file: File) -> anyhow::Result<isize> {
    let reader = BufReader::new(input_file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.context("error parsing line"))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let grid = Grid::parse_grid(lines.into_iter())?;

    debug!("Grid ({} / {}):", grid.height, grid.width);
    for y in 0..grid.height {
        let line: String = grid.trees[y * grid.width..(y + 1) * grid.width]
            .iter()
            .map(|tree| if *tree { '#' } else { '.' })
            .collect();

        debug!("\t{line}");
    }

    let mut total = 0;

    for y in 0..grid.height as isize {
        for x in 0..grid.width as isize {
            for y2 in y..grid.height as isize {
                for x2 in x+1..grid.width as isize {
                    let dy = y2 - y;
                    let dx = x2 - x;

                    let bl_x = x - dy;
                    let bl_y = y + dx;

                    total += if [
                        (y, x), (y + dy, x + dx),
                        (bl_y, bl_x), (bl_y + dy, bl_x + dx)
                    ]
                        .into_iter()
                        .map(|pos| grid.pos_to_index(pos))
                        .all(|pos| pos.is_some_and(|pos| grid.trees[pos]))
                    {
                        1
                    } else {
                        0
                    };
                }
            }
        }
    }

    Ok(total)
}
