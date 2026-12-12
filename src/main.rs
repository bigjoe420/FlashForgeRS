mod cli;
mod detect;
mod doctor;
mod simulate;

use clap::Parser;

fn main() {
    let args = cli::Cli::parse();
    let result = match args.command {
        cli::Command::Info => {
            if args.simulate {
                simulate::info()
            } else {
                detect::info()
            }
        }
        cli::Command::Doctor => {
            if args.simulate {
                simulate::doctor()
            } else {
                doctor::run()
            }
        }
        cli::Command::Flash { .. } => Err(anyhow::anyhow!(
            "flashing is not wired up in the v0.1.0 scaffold; the espflash backend lands in Phase 2 (see ROADMAP)"
        )),
        cli::Command::Monitor => Err(anyhow::anyhow!(
            "serial monitoring lands alongside the espflash backend in Phase 2 (see ROADMAP)"
        )),
    };

    if let Err(err) = result {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}
