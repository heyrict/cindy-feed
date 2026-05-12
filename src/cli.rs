use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "cindy-feed", about = "Generate RSS/Atom feeds from CindyThink puzzles")]
pub struct Args {
    #[arg(short = 'o', long = "output-dir", default_value = ".")]
    pub output_dir: String,

    #[arg(short = 'n', long = "feed-name", default_value = "cindy-feed")]
    pub feed_name: String,

    #[arg(short = 'l', long = "limit", default_value_t = 30)]
    pub limit: usize,

    #[arg(long = "anonymize-name", default_value = "謎の料理人")]
    pub anonymize_name: String,

    #[arg(long = "no-rss", default_value_t = false)]
    pub no_rss: bool,

    #[arg(long = "no-atom", default_value_t = false)]
    pub no_atom: bool,
}
