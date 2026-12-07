use crate::nexa::NexaCode;
use clap::Parser;
#[derive(Parser, Debug)]
#[clap(author, version, about)]
pub struct Config {
    /// Verbose log level Info -> Debug
    #[clap(short = 'v', long, value_parser)]
    pub verbose: bool,
    #[clap(long)]
    pub dump: bool,
    #[clap(long)]
    pub wardial: bool,
    #[clap(long)]
    pub nexaon: Option<NexaCode>,
    #[clap(long)]
    pub nexaoff: Option<NexaCode>,
}
