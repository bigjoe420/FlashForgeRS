mod bundle;
mod chip;
mod cli;
mod detect;
mod doctor;
mod flash;
mod monitor;
mod simulate;

use clap::Parser;

fn main() {
    let args = cli::Cli::parse();
    let result = match args.command {
        cli::Command::Info => {
            if args.simulate {
                simulate::info()
            } else {
                detect::info().and_then(|_| {
                    let port = detect::first_esp_port()?;
                    chip::identify(&port)
                })
            }
        }
        cli::Command::Doctor => {
            if args.simulate {
                simulate::doctor()
            } else {
                doctor::run()
            }
        }
        cli::Command::Flash { path, addr } => {
            if path.extension().is_some_and(|ext| ext == "zip") {
                bundle::run(&path)
            } else {
                flash::run(&path, addr)
            }
        }
        cli::Command::Monitor => monitor::run(),
    };

    if let Err(err) = result {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}
