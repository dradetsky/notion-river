use std::process::Command;

/// Set Waybar visibility through its signal-based visibility controls.
///
/// Waybar must map SIGUSR1 to SHOW and SIGUSR2 to HIDE in its configuration.
pub(crate) fn set_visible(visible: bool) {
    let signal = if visible { "USR1" } else { "USR2" };
    match Command::new("pkill")
        .args(["--signal", signal, "--exact", "waybar"])
        .status()
    {
        Ok(status) if status.success() => {}
        Ok(status) if status.code() == Some(1) => {
            log::debug!("No Waybar process found to set visibility");
        }
        Ok(status) => {
            log::warn!("Failed to signal Waybar visibility (pkill exited with {status})");
        }
        Err(error) => {
            log::error!("Failed to run pkill for Waybar visibility: {error}");
        }
    }
}
