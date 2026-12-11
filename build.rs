use clap::CommandFactory;
use clap_complete::aot::Zsh;
use clap_complete::generate_to;
use std::env;
use std::path::PathBuf;

include!("src/cli/mod.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(outdir) = env::var_os("OUT_DIR") else {
        return Err("Environment Variable `OUT_DIR` not found".into());
    };
    let Some(manifest_dir) = env::var_os("CARGO_MANIFEST_DIR") else {
        return Err("Environment Variable `CARGO_MANIFEST_DIR` not found".into());
    };
    let mut cmd = crate::Cli::command();
    let generated_path = generate_to(Zsh, &mut cmd, "rn", &outdir)?;

    let mut reference_path = PathBuf::from(manifest_dir);
    reference_path.push("completions");
    reference_path.push("zsh.reference");
    std::fs::copy(&generated_path, &reference_path)?;
    Ok(())
}
