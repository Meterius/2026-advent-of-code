use clap::{Args, Parser, Subcommand};
use env_logger::Env;
use log::{error, info};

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

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Day(DayArgs { day }) => {
            info!("Running day {day}");

            match day {
                _ => { error!("Day {day} not configured"); }
            }
        }
    }
}