mod cli;
mod feed;
mod graphql;
mod models;

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();

    if args.no_rss && args.no_atom {
        eprintln!("Error: both --no-rss and --no-atom specified, nothing to generate.");
        std::process::exit(1);
    }

    println!("Fetching {} puzzles from CindyThink...", args.limit);
    let puzzles = graphql::fetch_puzzles(args.limit).await?;
    println!("Fetched {} puzzles.", puzzles.len());

    if !args.no_rss {
        let channel = feed::build_rss_channel(&puzzles, &args.anonymize_name);
        let path = output_path(&args.output_dir, &args.feed_name, "xml")?;
        let mut file = fs::File::create(&path)?;
        channel.write_to(&mut file)?;
        println!("RSS feed written to {}", path.display());
    }

    if !args.no_atom {
        let atom_feed = feed::build_atom_feed(&puzzles, &args.anonymize_name);
        let path = output_path(&args.output_dir, &args.feed_name, "atom")?;
        let mut file = fs::File::create(&path)?;
        atom_feed.write_to(&mut file)?;
        println!("Atom feed written to {}", path.display());
    }

    Ok(())
}

fn output_path(output_dir: &str, feed_name: &str, ext: &str) -> Result<PathBuf> {
    let dir = PathBuf::from(output_dir);
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    let filename = format!("{}.{}", feed_name, ext);
    Ok(dir.join(filename))
}
