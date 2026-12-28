//! Deterministic generator for all official PlokPlok visual previews and mockups under `docs/media/`.
//!
//! Usage:
//! ```bash
//! cargo run -p plokplok-render --example generate_media_previews
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use plokplok_render::showcase::generate_all_media_previews;

fn main() -> ExitCode {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let Some(workspace_root) = manifest_dir.parent().and_then(|p| p.parent()) else {
        eprintln!(
            "failed to resolve workspace root from {}",
            manifest_dir.display()
        );
        return ExitCode::FAILURE;
    };
    let media_dir = workspace_root.join("docs").join("media");

    match generate_all_media_previews(&media_dir) {
        Ok(paths) => {
            println!(
                "Generated {} PlokPlok media showcases under {}",
                paths.len(),
                media_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error generating media showcases: {err}");
            ExitCode::FAILURE
        }
    }
}
