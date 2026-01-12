use clap::Parser;
use rs_mkdir::args::Args;
use rs_mkdir::run;

fn main() {
    let args: Args = Args::parse();
    if let Err(err) = run(args) {
        eprintln!("Error: {}", err);
        std::process::exit(1);
    }
}
