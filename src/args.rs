use clap::Parser;

#[derive(Parser, Debug)]
#[command(about = "create directories")]
pub struct Args {
    /// Directory name or list directories name
    #[arg(required = true)]
    pub directory: Vec<String>,

    /// Enable verbose output
    #[arg(short, long, default_value_t = false)]
    pub verbose: bool,

    /// Permission mode
    #[arg(short, long)]
    pub mode: Option<String>,
}
