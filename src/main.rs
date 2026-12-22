mod day;

use clap::{Args, Parser, Subcommand};
use env_logger::Env;
use log::info;
use std::fs::File;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Day(DayArgs),
}

#[derive(Args)]
struct DayArgs {
    day: usize,
    #[arg(long)]
    example: bool,
}

pub fn input_file_name(day: usize, name: impl Into<String>) -> PathBuf {
    PathBuf::from_iter([
        "data".into(),
        "input".into(),
        format!("day_{day}"),
        name.into(),
    ])
}

pub fn open_input_file(day: usize, use_example: bool) -> anyhow::Result<File> {
    let file_name = input_file_name(
        day,
        if use_example {
            "example.txt"
        } else {
            "input.txt"
        },
    );
    Ok(File::open(file_name)?)
}

trait DaySolver {
    fn solve_part1(&self, fs: File) -> anyhow::Result<String>;
    fn solve_part2(&self, fs: File) -> anyhow::Result<String>;
}

macro_rules! day_solver {
    ($name: ident, $module_name: ident) => {
        struct $name {}
        impl DaySolver for $name {
            fn solve_part1(&self, fs: File) -> anyhow::Result<String> {
                day::$module_name::solve_part1(fs)
            }
            fn solve_part2(&self, fs: File) -> anyhow::Result<String> {
                day::$module_name::solve_part2(fs)
            }
        }
    };
}

day_solver!(Day1Solver, day_1);
day_solver!(Day2Solver, day_2);
day_solver!(Day3Solver, day_3);
day_solver!(Day4Solver, day_4);
day_solver!(Day5Solver, day_5);
day_solver!(Day6Solver, day_6);
day_solver!(Day7Solver, day_7);

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Day(DayArgs { day, example }) => {
            info!("Running day {day}");

            let day_solver: Box<dyn DaySolver> = match day {
                1 => Box::new(Day1Solver {}),
                2 => Box::new(Day2Solver {}),
                3 => Box::new(Day3Solver {}),
                4 => Box::new(Day4Solver {}),
                5 => Box::new(Day5Solver {}),
                6 => Box::new(Day6Solver {}),
                7 => Box::new(Day7Solver {}),
                _ => panic!("Day {day} not configured"),
            };

            let part1 = day_solver
                .solve_part1(open_input_file(*day, *example).unwrap())
                .unwrap();
            info!("Part 1: {part1}");

            let part2 = day_solver
                .solve_part2(open_input_file(*day, *example).unwrap())
                .unwrap();
            info!("Part 2: {part2}");
        }
    }
}
