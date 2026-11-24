//! Restore sessions, windows and panes from the content of a backup.

use std::{
    collections::HashSet,
    iter::zip,
    path::{Path, PathBuf},
    thread,
};

use tempfile::TempDir;

use crate::{
    Result,
    error::Error,
    management::archive::v1,
    tmux::{
        Tmux,
        state::{
            pane::{Pane, PaneId},
            window::Window,
        },
    },
};

/// Name of the placeholder session.
///
/// This session is created temporarily when starting tmux from outside a tmux environment.
/// It's deleted after the restore completes.
const PLACEHOLDER_SESSION_NAME: &str = "[placeholder]";

/// Check if we're currently running inside a tmux session.
fn is_inside_tmux() -> bool {
    std::env::var("TMUX").is_ok()
}

/// Restore all sessions, windows & panes from the backup file.
pub fn restore<P: AsRef<Path>>(tmux: &Tmux, backup_filepath: P) -> Result<v1::Overview> {
    // Prepare the temp directory with the content of the backup.
    let temp_dir = TempDir::new()?;
    v1::unpack(backup_filepath.as_ref(), temp_dir.path())?;
    let panes_content_dir = temp_dir.path().join("panes-content");

    // Start tmux if needed.
    let not_in_tmux = !is_inside_tmux();
    if not_in_tmux {
        tmux.start_server(PLACEHOLDER_SESSION_NAME)?;
    }

    // Get the default command used to start panes.
    let default_command = tmux.default_command()?;

    // Restore sessions, windows and panes.
    let metadata = v1::Metadata::read_file(backup_filepath)?;

    let existing_sessions_names: HashSet<_> = tmux
        .available_sessions()?
        .into_iter()
        .map(|s| s.name)
        .collect();

    // Sessions are restored in parallel, each as one sequence of tmux calls on
    // its own thread.
    thread::scope(|scope| {
        let mut handles = vec![];

        for session in &metadata.sessions {
            if existing_sessions_names.contains(&session.name) {
                eprintln!("skip creating existing session {}", session.name);
                continue;
            }

            let session_name = &session.name;
            let related_windows = metadata.windows_related_to(session);
            let related_panes = related_windows
                .iter()
                .map(|window| metadata.panes_related_to(window))
                .collect::<Result<Vec<_>>>()?;
            let panes_content_dirpath = panes_content_dir.clone();
            let default_command = default_command.as_str();

            handles.push(scope.spawn(move || {
                restore_session(
                    tmux,
                    session_name,
                    related_windows,
                    related_panes,
                    panes_content_dirpath,
                    default_command,
                )
            }));
        }

        handles
            .into_iter()
            .try_for_each(|handle| handle.join().expect("session restore panicked"))
    })?;

    // Delete the temp restore directory.
    temp_dir.close()?;

    // Set the client last and current session.
    tmux.switch_client(&metadata.client.last_session_name)?;
    tmux.switch_client(&metadata.client.session_name)?;

    // Kill the session used to start the server.
    if not_in_tmux {
        tmux.kill_session(PLACEHOLDER_SESSION_NAME)?;
        // A backup taken outside a tmux client names no session.
        if metadata.client.session_name.is_empty() {
            println!("Attach with `tmux attach`");
        } else {
            println!(
                "Attach to your last session with `tmux attach -t {}`",
                metadata.client.session_name
            );
        }

        // Return an overview of the archived tmux environment, which is identical, in principle,
        // with the new one. We cannot do more because the client metadata cannot be fetched.
        Ok(metadata.overview())
    } else {
        if tmux.kill_session("0").is_err() {
            let message = "
            Unusual start conditions:
            - you started from outside tmux but no existing session named `0` was found
            - check the state of your session
           ";
            return Err(Error::ConfigError(message.to_string()));
        }

        // Return an overview of the restored tmux environment.
        let metadata = v1::Metadata::new(tmux)?;
        Ok(metadata.overview())
    }
}

/// Association between a pane from the backup with a new target pane id.
#[derive(Debug, Clone)]
struct Pair {
    /// Pane definition from the backup.
    source: Pane,
    /// Target pane id.
    target: PaneId,
}

/// Create a session along with its windows and panes.
///
/// The session is created with the first window in order to give it the right name. The remainder
/// of windows are created in sequence, to preserve the order from the backup.
///
/// # Note
///
/// This strategy is faster than creating a placeholder window and removing it at the end (checked
/// multiple times).
fn restore_session(
    tmux: &Tmux,
    session_name: &str,
    session_windows: Vec<Window>,
    panes_per_window: Vec<Vec<&Pane>>,
    panes_content_dir: PathBuf,
    default_command: &str,
) -> Result<()> {
    let mut pairs: Vec<Pair> = vec![];

    let mut target_session_id = None;
    for (src_window, src_panes) in zip(&session_windows, &panes_per_window) {
        let (first_pane, other_panes) = src_panes.split_first().ok_or_else(|| {
            Error::MissingMetadata(format!(
                "no panes for window `{}` in session `{session_name}`",
                src_window.name
            ))
        })?;
        let content_filepath = panes_content_dir.join(format!("pane-{}.txt", first_pane.id));
        let pane_command = format!(
            "cat {} ; exec {}",
            content_filepath.to_string_lossy(),
            default_command
        );

        let (new_window_id, new_pane_id) = if let Some(session_id) = &target_session_id {
            tmux.new_window(
                session_id,
                &src_window.name,
                &first_pane.dirpath,
                Some(&pane_command),
            )?
        } else {
            let (session_id, window_id, pane_id) = tmux.new_session(
                session_name,
                &src_window.name,
                &first_pane.dirpath,
                Some(&pane_command),
            )?;
            target_session_id = Some(session_id);
            (window_id, pane_id)
        };

        // 1b. Store the association between the original pane and this new pane.
        pairs.push(Pair {
            source: (*first_pane).clone(),
            target: new_pane_id,
        });

        // 1c. Create the other panes of the first window, storing their association with the original
        //     panes for this first window. Each new pane is configured as the original pane.
        for &pane in other_panes {
            let content_filepath = panes_content_dir.join(format!("pane-{}.txt", pane.id));
            let pane_command = format!(
                "cat {} ; exec {}",
                content_filepath.to_string_lossy(),
                default_command
            );

            let new_pane_id = tmux.new_pane(&new_window_id, &pane.dirpath, Some(&pane_command))?;
            pairs.push(Pair {
                source: pane.clone(),
                target: new_pane_id,
            });
        }

        // 1d. Set the layout
        tmux.set_layout(&src_window.layout, &new_window_id)?;

        if src_window.is_active {
            tmux.select_window(&new_window_id)?;
        }
    }

    for pair in &pairs {
        if pair.source.is_active {
            tmux.select_pane(&pair.target)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod constants {
        use super::*;

        #[test]
        fn placeholder_session_name_is_bracketed() {
            // The placeholder name uses brackets to make it visually distinct
            // and unlikely to collide with user session names
            assert!(PLACEHOLDER_SESSION_NAME.starts_with('['));
            assert!(PLACEHOLDER_SESSION_NAME.ends_with(']'));
        }

        #[test]
        fn placeholder_session_name_is_not_empty() {
            // Should have content between the brackets
            assert!(PLACEHOLDER_SESSION_NAME.len() > 2);
        }
    }

    mod tmux_detection {
        use super::*;

        #[test]
        fn is_inside_tmux_reflects_environment() {
            // This test documents the behavior - it checks the TMUX env var
            // The actual result depends on the test environment
            let expected = std::env::var("TMUX").is_ok();
            assert_eq!(is_inside_tmux(), expected);
        }
    }

    mod pair_struct {
        use super::*;
        use std::path::PathBuf;
        use std::str::FromStr;

        fn make_test_pane(id: &str, command: &str, is_active: bool) -> Pane {
            Pane {
                id: PaneId::from_str(id).unwrap(),
                index: 0,
                is_active,
                title: "test".to_string(),
                dirpath: PathBuf::from("/tmp"),
                command: command.to_string(),
            }
        }

        #[test]
        fn pair_can_be_cloned() {
            let pane = make_test_pane("%1", "zsh", true);

            let pair = Pair {
                source: pane.clone(),
                target: PaneId::from_str("%2").unwrap(),
            };

            let cloned = pair.clone();
            assert_eq!(cloned.source.id, pair.source.id);
            assert_eq!(cloned.target, pair.target);
        }

        #[test]
        fn pair_is_debug_printable() {
            let pane = make_test_pane("%1", "bash", false);

            let pair = Pair {
                source: pane,
                target: PaneId::from_str("%5").unwrap(),
            };

            // Just verify it doesn't panic - Debug is derived
            let debug_str = format!("{pair:?}");
            assert!(debug_str.contains("Pair"));
        }

        #[test]
        fn pair_preserves_source_pane_properties() {
            let pane = make_test_pane("%42", "nvim", true);

            let pair = Pair {
                source: pane,
                target: PaneId::from_str("%99").unwrap(),
            };

            assert_eq!(pair.source.command, "nvim");
            assert!(pair.source.is_active);
            assert_eq!(pair.target.as_str(), "%99");
        }
    }
}
