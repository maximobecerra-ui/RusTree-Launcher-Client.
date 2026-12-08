use rustree_shared::{validate_username, GameVersion};
use std::{io, path::PathBuf, process::{Child, Command}};

pub fn client_binary_path() -> io::Result<PathBuf> {
    let launcher = std::env::current_exe()?;
    let directory = launcher.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "No se encontró la carpeta del launcher.")
    })?;
    let binary_name = if cfg!(target_os = "windows") {
        "rustree-client.exe"
    } else {
        "rustree-client"
    };
    Ok(directory.join(binary_name))
}

pub fn launch_client(version: &GameVersion, username: &str, account: &str, loader: &str) -> io::Result<Child> {
    if account == "offline" {
        validate_username(username).map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
    }

    let client = client_binary_path()?;
    Command::new(client)
        .arg("--version")
        .arg(version.id())
        .arg("--username")
        .arg(username)
        .arg("--account")
        .arg(account)
        .arg("--loader")
        .arg(loader)
        .spawn()
}
