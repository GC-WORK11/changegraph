//! changegraph CLI: point it at any repository, get the graph.

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "changegraph", about = "correction-aware search over change streams")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// ingest a local git repository's history into the graph
    Ingest {
        /// path to the git repository
        repo: String,
        /// max commits to walk
        #[arg(long, default_value = "500")]
        max_commits: usize,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Ingest { repo, max_commits } => {
            let mut g = changegraph_core::ChangeGraph::default();
            match changegraph_ingest_git::ingest_repo(&repo, &mut g, max_commits) {
                Ok(n) => println!("ingested {n} facts ({} live)", g.live_facts().count()),
                Err(e) => eprintln!("ingest failed: {e}"),
            }
        }
    }
}
