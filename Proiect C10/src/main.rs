mod duration;
mod power;

use clap::Parser;
use duration::{format_duration, parse_duration};
use power::{execute_operation, Operation};
use std::io::{self, Write};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Parser, Debug)]
#[command(
    name = "take_a_break",
    version,
    about = "Așteaptă o durată specificată și execută o operație de sistem (shutdown, reboot, sleep, hibernate)."
)]
struct Cli {
    /// Durata de așteptare (ex: 30s, 1m, 1h, 1h30m, 500ms)
    #[arg(short = 's', long = "sleep", value_name = "DURATION", value_parser = parse_duration)]
    duration: Duration,

    /// Operația de executat după expirarea duratei
    #[arg(short = 'o', long = "operation", value_enum, ignore_case = true)]
    operation: Operation,

    /// Simulează execuția fără a rula comanda reală pe sistem (util pentru testare)
    #[arg(short = 'd', long = "dry-run")]
    dry_run: bool,
}

fn wait_with_countdown(duration: Duration, operation: Operation) {
    if duration.is_zero() {
        return;
    }

    let deadline = Instant::now() + duration;
    println!(
        "Operația '{}' va fi executată în {}. Apasă Ctrl+C pentru a anula.",
        operation,
        format_duration(duration)
    );

    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }

        let remaining = deadline - now;
        print!("\rTimp rămas: {}   ", format_duration(remaining));
        let _ = io::stdout().flush();

        let step = remaining.min(Duration::from_secs(1));
        thread::sleep(step);
    }

    println!("\rTimp rămas: 00:00:00   ");
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    wait_with_countdown(cli.duration, cli.operation);

    println!("Se execută operația '{}'...", cli.operation);
    if let Err(err) = execute_operation(cli.operation, cli.dry_run) {
        eprintln!("Eroare: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
