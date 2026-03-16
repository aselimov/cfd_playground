use clap::Parser;
use steps::run_example_step1;

#[derive(Parser, Debug)]
#[command(version, about = "Simple runner for navier-stokes steps")]
struct Args {
    // Which step to run
    #[arg(value_parser = clap::value_parser!(u8).range(1..=12))]
    pub step_count: u8,
}

fn main() {
    let args = Args::parse();
    match args.step_count {
        1 => run_example_step1(),
        _ => todo!(),
    }
}
