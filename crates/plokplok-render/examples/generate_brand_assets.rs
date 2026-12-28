//! Deterministic generator for all official PlokPlok brand and multi-OS icon assets.
//!
//! Usage:
//! ```bash
//! cargo run -p plokplok-render --example generate_brand_assets
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use plokplok_render::brand::generate_all_assets;

fn main() -> ExitCode {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let Some(workspace_root) = manifest_dir.parent().and_then(|p| p.parent()) else {
        eprintln!(
            "failed to resolve workspace root from {}",
            manifest_dir.display()
        );
        return ExitCode::FAILURE;
    };
    let assets_dir = workspace_root.join("assets");

    match generate_all_assets(&assets_dir) {
        Ok(paths) => {
            println!(
                "Generated {} PlokPlok brand assets under {}",
                paths.len(),
                assets_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error generating brand assets: {err}");
            ExitCode::FAILURE
        }
    }
}
