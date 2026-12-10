//! Import a completed session, including sessions recorded by older versions.
use std::path::PathBuf;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [logs, destination] = args.as_slice() else {
        return Err("Usage: archive_session <completed-log-directory> <sessions-directory>".into());
    };
    nexus_larp_launcher_lib::archive_saved_logs(logs, destination)?;
    Ok(())
}
