use anyhow::Result;
use clap::{Parser, Subcommand};
use tropical_core::Project;
#[derive(Parser)]
#[command(
    name = "tropical",
    version,
    about = "Local coding sessions across agent CLIs"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    Init,
    Doctor,
    Providers,
    Config,
    Version,
}
#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let args = Cli::parse();
    let project = Project::open()?;
    match args.command {
        Some(Action::Version) => println!("Tropical {}", env!("CARGO_PKG_VERSION")),
        Some(Action::Init) => {
            project.save(true)?;
            println!(
                "Created {} · all providers disabled",
                project.path().display()
            );
        }
        Some(Action::Doctor | Action::Providers) => tropical_providers::doctor().await,
        Some(Action::Config) | None => {
            println!("{}\n{}", project.path().display(), project.render()?)
        }
    }
    Ok(())
}
