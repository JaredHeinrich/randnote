use std::process::exit;

use clap::Parser;
use randnote::{
    cli::Cli,
    config,
    core::{self, error::Result, outcome::Outcome},
};

fn main() {
    let result = run();
    print_result(&result);
    let failed = match &result {
        Ok(outcome) => outcome.has_errors(),
        Err(_) => true,
    };
    if failed {
        exit(1);
    }
}

fn run() -> Result<Outcome> {
    let config = config::Config::build()?;
    let command = Cli::parse();
    core::handle_command(&config, command)
}

#[allow(clippy::print_stdout)] // global output of cli tool
fn print_result(result: &Result<Outcome>) {
    match result {
        Ok(outcome) if outcome.is_empty() => (),
        Ok(outcome) => println!("{outcome}"),
        Err(e) => println!("{e}"),
    }
}

#[cfg(test)]
mod test {
    use clap::CommandFactory;
    use clap_complete::{aot::Zsh, generate};
    use randnote::cli::Cli;

    #[test]
    fn check_zsh_completion_reference_consistency() {
        let mut generated = Vec::new();
        generate(Zsh, &mut Cli::command(), "rn", &mut generated);
        let checked_in = include_bytes!("../completions/zsh.reference");
        assert!(
            generated == checked_in,
            "completions/zsh.reference outdated"
        );
    }
}
