mod day;

use std::fs::File;
use clap::{Args, Parser, Subcommand};
use env_logger::Env;
use log::{error, info};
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
}

pub fn input_file_name(day: usize, name: impl Into<String>) -> PathBuf {
    PathBuf::from_iter([
        "data".into(),
        "input".into(),
        format!("day_{day}"),
        name.into(),
    ])
}

pub fn open_input_file(day: usize) -> anyhow::Result<File> {
    let file_name = input_file_name(day, "input.txt");
    Ok(File::open(file_name)?)
}

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Day(DayArgs { day }) => {
            info!("Running day {day}");

            match day {
                1 => {
                    let part1 = day::day_1::solve_part1(open_input_file(*day).unwrap()).unwrap();
                    info!("Part 1: {part1}");

                    let part2 = day::day_1::solve_part2(open_input_file(*day).unwrap()).unwrap();
                    info!("Part 2: {part2}");
                }
                2 => {
                    let part1 = day::day_2::solve_part1(open_input_file(*day).unwrap()).unwrap();
                    info!("Part 1: {part1}");

                    let part2 = day::day_2::solve_part2(open_input_file(*day).unwrap()).unwrap();
                    info!("Part 2: {part2}");
                }
                _ => {
                    error!("Day {day} not configured");
                }
            }
        }
    }
}
