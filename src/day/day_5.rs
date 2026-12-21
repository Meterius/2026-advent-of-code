use anyhow::{Context, bail};
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub enum MicrowaveButton {
    AppendDigit(usize),
    Multiply(usize),
    Divide(usize),
    ReplaceDigit(usize, usize),
    ToOctal,
    RemoveDigit,
}

impl TryFrom<&str> for MicrowaveButton {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.chars().nth(0) != Some('[') || value.chars().nth_back(0) != Some(']') {
            bail!("Expected str to be of format \"[...]\"")
        }

        let inner = &value[1..value.len() - 1];

        if let Some(caps) = Regex::new("^([0-9]+)$")?.captures(inner) {
            let digits = caps.get(1).context("")?;
            return Ok(MicrowaveButton::AppendDigit(digits.as_str().parse()?));
        } else if let Some(caps) = Regex::new("^\\*([0-9]+)$")?.captures(inner) {
            let digits = caps.get(1).context("")?;
            return Ok(MicrowaveButton::Multiply(digits.as_str().parse()?));
        } else if let Some(caps) = Regex::new("^/([0-9]+)$")?.captures(inner) {
            let digits = caps.get(1).context("")?;
            return Ok(MicrowaveButton::Divide(digits.as_str().parse()?));
        } else if let Some(caps) = Regex::new("^([0-9])->([0-9])$")?.captures(inner) {
            let from = caps.get(1).context("")?;
            let to = caps.get(2).context("")?;
            return Ok(MicrowaveButton::ReplaceDigit(
                from.as_str().parse()?,
                to.as_str().parse()?,
            ));
        } else if inner == "bksp" {
            return Ok(MicrowaveButton::RemoveDigit);
        } else if inner == "oct" {
            return Ok(MicrowaveButton::ToOctal);
        }

        bail!("Invalid format")
    }
}

impl MicrowaveButton {
    fn action(&self, current: usize) -> usize {
        match self {
            MicrowaveButton::AppendDigit(digit) => {
                if current == 0 {
                    *digit
                } else {
                    current * 10 + digit
                }
            }
            MicrowaveButton::Multiply(x) => current * x,
            MicrowaveButton::Divide(x) => {
                if *x == 0 {
                    0
                } else {
                    current / x
                }
            }
            MicrowaveButton::RemoveDigit => current / 10,
            MicrowaveButton::ReplaceDigit(from, to) => {
                let mut fact = 1;
                let mut rem = current;
                let mut res = 0;

                while rem != 0 || fact == 1 {
                    let digit = rem % 10;
                    res += (if digit == *from { *to } else { digit }) * fact;
                    rem /= 10;
                    fact *= 10;
                }

                res
            }
            MicrowaveButton::ToOctal => {
                let mut fact = 1;
                let mut rem = current;
                let mut res = 0;

                while rem != 0 {
                    res += fact * (rem % 8);
                    rem /= 8;
                    fact *= 10;
                }

                res
            }
        }
    }
}

pub fn solve_part1(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let line: String = reader
        .lines()
        .next()
        .context("Missing line")?
        .context("Invalid line")?;

    let mut buttons = Vec::new();

    for part in line.split(" ") {
        buttons.push(MicrowaveButton::try_from(part)?);
    }

    const MAX_DIST: usize = 3;

    let mut total = 0;

    let mut found = HashSet::new();
    found.insert(0);
    let mut queue = VecDeque::new();
    queue.push_front((0, 0));

    while let Some((curr, dist)) = queue.pop_front() {
        for button in buttons.iter() {
            let next = button.action(curr);

            if found.insert(next) {
                if dist + 1 < MAX_DIST {
                    queue.push_back((next, dist + 1))
                }

                total += next as isize;
            }
        }
    }

    Ok(total.to_string())
}

pub fn solve_part2(input_file: File) -> anyhow::Result<String> {
    let reader = BufReader::new(input_file);

    let line: String = reader
        .lines()
        .next()
        .context("Missing line")?
        .context("Invalid line")?;

    let mut buttons = Vec::new();

    for part in line.split(" ") {
        buttons.push(MicrowaveButton::try_from(part)?);
    }

    const MAX_NUM: usize = 9999;

    let mut total = 0;

    let mut found = HashSet::new();
    found.insert(0);
    let mut queue = VecDeque::new();
    queue.push_front((0, 0));

    while let Some((curr, dist)) = queue.pop_front() {
        for button in buttons.iter() {
            let next = button.action(curr);

            if next <= MAX_NUM && found.insert(next) {
                queue.push_back((next, dist + 1));
                total += next as isize;
            }
        }
    }

    Ok(total.to_string())
}
