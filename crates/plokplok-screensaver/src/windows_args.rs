//! Cross-platform parser for standard Windows `.scr` screensaver command-line flags.
//!
//! Handles `/s`, `/S`, `-s`, `/c`, `/C`, `/c:<HWND>`, `/c <HWND>`, `/p <HWND>`, `/p:<HWND>`,
//! `/l <HWND>`, `/l:<HWND>` (case-insensitive) plus `.scr` program-name detection.

use std::path::Path;

use crate::cli::CliError;

/// Parsed standard Windows `.scr` invocation directive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsScrFlag {
    /// `/s`, `/S`, `-s`, `-S` — Run fullscreen screensaver.
    RunFullscreen,
    /// `/c`, `/C`, `/c:<HWND>`, `/c <HWND>` — Open configuration UI.
    Configure { parent_hwnd: Option<usize> },
    /// `/p <HWND>`, `/p:<HWND>`, `/l <HWND>`, `/l:<HWND>` — Render inside parent HWND preview box.
    EmbedPreview { parent_hwnd: usize },
}

/// Returns `true` when `program_name` (typically `argv[0]`) refers to a `.scr` executable.
pub fn is_scr_program_name(program_name: &str) -> bool {
    let trimmed = program_name.trim().trim_matches('"');
    if trimmed.is_empty() {
        return false;
    }
    Path::new(trimmed)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("scr"))
}

/// Attempts to parse a Windows `.scr` flag token at `items[*idx]`.
///
/// Returns `Ok(None)` when `items[*idx]` is not a Windows `.scr` flag (so standard `--*` CLI
/// parsing continues untouched). Advances `*idx` when a separate `<HWND>` token is consumed.
pub fn try_parse_windows_scr_flag(
    items: &[String],
    idx: &mut usize,
) -> Result<Option<WindowsScrFlag>, CliError> {
    let raw = items[*idx].as_str();
    let Some(rest) = raw.strip_prefix('/').or_else(|| {
        if raw.starts_with("--") {
            None
        } else {
            raw.strip_prefix('-')
        }
    }) else {
        return Ok(None);
    };

    if rest.is_empty() {
        return Ok(None);
    }

    let (letter_part, inline_hwnd) = match rest.split_once(':') {
        Some((flag, val)) => (flag, Some(val)),
        None => (rest, None),
    };

    if letter_part.len() != 1 {
        return Ok(None);
    }

    let flag_char = letter_part.as_bytes()[0].to_ascii_lowercase();
    match flag_char {
        b's' => {
            if let Some(val) = inline_hwnd {
                return Err(CliError::InvalidValue {
                    flag: "/s",
                    value: val.to_owned(),
                });
            }
            Ok(Some(WindowsScrFlag::RunFullscreen))
        }
        b'c' => {
            if let Some(val) = inline_hwnd {
                let hwnd = parse_hwnd_value("/c", val, true)?;
                return Ok(Some(WindowsScrFlag::Configure {
                    parent_hwnd: Some(hwnd),
                }));
            }
            // Optional separate numeric HWND token (`/c 12345`).
            if let Some(next) = items.get(*idx + 1)
                && !next.is_empty()
                && next.bytes().all(|b| b.is_ascii_digit())
            {
                let hwnd = parse_hwnd_value("/c", next, true)?;
                *idx += 1;
                return Ok(Some(WindowsScrFlag::Configure {
                    parent_hwnd: Some(hwnd),
                }));
            }
            Ok(Some(WindowsScrFlag::Configure { parent_hwnd: None }))
        }
        b'p' | b'l' => {
            let flag_label = if flag_char == b'p' { "/p" } else { "/l" };
            let raw_hwnd = if let Some(val) = inline_hwnd {
                if val.is_empty() {
                    return Err(CliError::MissingValue(flag_label));
                }
                val
            } else {
                *idx += 1;
                match items.get(*idx) {
                    Some(next) if !next.is_empty() => next.as_str(),
                    _ => return Err(CliError::MissingValue(flag_label)),
                }
            };
            let hwnd = parse_hwnd_value(flag_label, raw_hwnd, false)?;
            Ok(Some(WindowsScrFlag::EmbedPreview { parent_hwnd: hwnd }))
        }
        _ => Ok(None),
    }
}

fn parse_hwnd_value(flag: &'static str, raw: &str, allow_zero: bool) -> Result<usize, CliError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CliError::InvalidValue {
            flag,
            value: raw.to_owned(),
        });
    }
    let parsed = trimmed
        .parse::<usize>()
        .map_err(|_| CliError::InvalidValue {
            flag,
            value: raw.to_owned(),
        })?;
    if !allow_zero && parsed == 0 {
        return Err(CliError::InvalidValue {
            flag,
            value: raw.to_owned(),
        });
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_one(args: &[&str]) -> Result<Option<WindowsScrFlag>, CliError> {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let mut idx = 0;
        try_parse_windows_scr_flag(&owned, &mut idx)
    }

    #[test]
    fn detects_scr_program_names_case_insensitively() {
        assert!(is_scr_program_name("PlokPlok.scr"));
        assert!(is_scr_program_name("C:\\Windows\\System32\\PLOKPLOK.SCR"));
        assert!(is_scr_program_name(
            "\"C:\\Program Files\\PlokPlok\\PlokPlok.Scr\""
        ));
        assert!(!is_scr_program_name("plokplok-screensaver.exe"));
        assert!(!is_scr_program_name("plokplok-screensaver"));
        assert!(!is_scr_program_name(""));
    }

    #[test]
    fn parses_fullscreen_configure_and_preview_formats() {
        for flag in ["/s", "/S", "-s", "-S"] {
            assert_eq!(
                parse_one(&[flag]).unwrap(),
                Some(WindowsScrFlag::RunFullscreen)
            );
        }

        for flag in ["/c", "/C", "-c", "-C"] {
            assert_eq!(
                parse_one(&[flag]).unwrap(),
                Some(WindowsScrFlag::Configure { parent_hwnd: None })
            );
        }

        assert_eq!(
            parse_one(&["/c:1234"]).unwrap(),
            Some(WindowsScrFlag::Configure {
                parent_hwnd: Some(1234)
            })
        );
        assert_eq!(
            parse_one(&["/C:987654"]).unwrap(),
            Some(WindowsScrFlag::Configure {
                parent_hwnd: Some(987654)
            })
        );
        assert_eq!(
            parse_one(&["/c", "4242"]).unwrap(),
            Some(WindowsScrFlag::Configure {
                parent_hwnd: Some(4242)
            })
        );

        assert_eq!(
            parse_one(&["/p", "5678"]).unwrap(),
            Some(WindowsScrFlag::EmbedPreview { parent_hwnd: 5678 })
        );
        assert_eq!(
            parse_one(&["/P:5678"]).unwrap(),
            Some(WindowsScrFlag::EmbedPreview { parent_hwnd: 5678 })
        );
        assert_eq!(
            parse_one(&["-p", "131072"]).unwrap(),
            Some(WindowsScrFlag::EmbedPreview {
                parent_hwnd: 131_072
            })
        );
        assert_eq!(
            parse_one(&["/l", "9012"]).unwrap(),
            Some(WindowsScrFlag::EmbedPreview { parent_hwnd: 9012 })
        );
        assert_eq!(
            parse_one(&["/L:9012"]).unwrap(),
            Some(WindowsScrFlag::EmbedPreview { parent_hwnd: 9012 })
        );
    }

    #[test]
    fn rejects_invalid_or_missing_hwnds_and_ignores_unix_flags() {
        assert!(matches!(
            parse_one(&["/p"]),
            Err(CliError::MissingValue("/p"))
        ));
        assert!(matches!(
            parse_one(&["/p:"]),
            Err(CliError::MissingValue("/p"))
        ));
        assert!(matches!(
            parse_one(&["/l"]),
            Err(CliError::MissingValue("/l"))
        ));
        assert!(matches!(
            parse_one(&["/p", "0"]),
            Err(CliError::InvalidValue { flag: "/p", .. })
        ));
        assert!(matches!(
            parse_one(&["/p", "not-a-handle"]),
            Err(CliError::InvalidValue { flag: "/p", .. })
        ));
        assert!(matches!(
            parse_one(&["/c:"]),
            Err(CliError::InvalidValue { flag: "/c", .. })
        ));
        assert!(matches!(
            parse_one(&["/c:abc"]),
            Err(CliError::InvalidValue { flag: "/c", .. })
        ));

        // Standard Unix/CLI flags must fall through cleanly (`Ok(None)`).
        assert_eq!(parse_one(&["--preview"]).unwrap(), None);
        assert_eq!(parse_one(&["-h"]).unwrap(), None);
        assert_eq!(parse_one(&["-V"]).unwrap(), None);
    }
}
