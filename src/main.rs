use std::process::exit;

use clap::Parser;
use randnote::cli::Cli;
use randnote::core;
use randnote::core::error::Result;
use randnote::core::outcome::Outcome;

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
    core::handle_command(Cli::parse())
}

/// Print messages to stdout and errors to stderr.
#[allow(clippy::print_stdout, clippy::print_stderr)] // global output of cli tool
fn print_result(result: &Result<Outcome>) {
    match result {
        Ok(outcome) => {
            for message in outcome.messages() {
                println!("{message}");
            }
            for error in outcome.errors() {
                eprintln!("{error}");
            }
        }
        Err(error) => eprintln!("{error}"),
    }
}

#[cfg(test)]
mod test {
    use clap::CommandFactory;
    use clap_complete::aot::Zsh;
    use clap_complete::generate;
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
