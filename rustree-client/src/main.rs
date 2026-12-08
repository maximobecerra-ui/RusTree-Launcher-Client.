//! Rust orchestration for the official Minecraft Java client.
//! The game itself and its rendering remain Mojang's Java Edition.
use crust_core::{
    authenticator::{Authenticator, Yggdrasil},
    foundation::events::Event,
    launcher::{Launch, LaunchOptions, LoaderKind},
};
use rustree_shared::{validate_username, GameVersion};
use std::{error::Error, process::Command, sync::Arc};

fn value(args: &[String], key: &str) -> Option<String> {
    args.windows(2).find(|pair| pair[0] == key).map(|pair| pair[1].clone())
}

fn loader(args: &[String]) -> Result<Option<LoaderKind>, Box<dyn Error>> {
    let Some(name) = value(args, "--loader") else { return Ok(None) };
    Ok(Some(match name.to_ascii_lowercase().as_str() {
        "vanilla" => return Ok(None),
        "fabric" => LoaderKind::Fabric,
        "forge" => LoaderKind::Forge,
        "neoforge" => LoaderKind::NeoForge,
        "quilt" => LoaderKind::Quilt,
        _ => return Err(format!("Loader no reconocido: {name}").into()),
    }))
}

async fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let version = GameVersion::new(value(&args, "--version").ok_or("Falta --version")?)?;
    let username = value(&args, "--username").unwrap_or_default();
    let offline = value(&args, "--account").as_deref() == Some("offline");
    let loader = loader(&args)?;
    if offline { validate_username(&username).map_err(str::to_owned)?; }

    let app_data = std::env::var_os("APPDATA").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from))
        .unwrap_or(std::env::current_dir()?).join("RusTree");
    let game_root = app_data.join("minecraft");
    let verified_profile = app_data.join("verified-minecraft-profile.txt");
    let account = if offline {
        // Offline identity is intentionally only a local profile; it cannot authenticate
        // to online-mode servers and cannot grant access to unowned game content.
        let installed_jar = game_root.join("versions").join(version.id()).join(format!("{}.jar", version.id()));
        if !verified_profile.is_file() || !installed_jar.is_file() {
            return Err("El modo offline requiere un perfil Java previamente autenticado y una instalación existente. No descarga ni habilita contenido sin licencia.".into());
        }
        Yggdrasil::offline(&username)
    } else {
        let client_id = std::env::var("RUSTREE_MS_CLIENT_ID")
            .map_err(|_| "Falta RUSTREE_MS_CLIENT_ID (registro OAuth oficial requerido).")?;
        let auth = Authenticator::with_client_id(client_id)?;
        let flow = auth.device_code().await?;
        println!("{}", flow.message());
        let uri = flow.verification_uri_complete();
        let _ = Command::new("cmd").args(["/C", "start", "", uri.as_str()]).spawn();
        let account = flow.wait().await?;
        if !account.meta.demo && !account.uuid.is_empty() {
            std::fs::create_dir_all(&app_data)?;
            std::fs::write(&verified_profile, format!("{}:{}", account.uuid, account.name))?;
        }
        account
    };

    let mut options = LaunchOptions::new(game_root, version.id());
    options.loader.kind = loader;
    options.loader.enable = options.loader.kind.is_some();
    options.loader.build = "latest".to_owned();
    options.download_concurrency = 8;
    let launch = Launch::new(options, account)?.with_events(Arc::new(|event| match event {
        Event::Progress { downloaded, total, element } => println!("{element}: {downloaded}/{total}"),
        Event::Patch(line) => println!("{line}"),
        Event::Error(message) => eprintln!("{message}"),
        _ => {}
    }));
    println!("Preparando Minecraft Java {version}…");
    let mut child = launch.run().await?;
    let status = child.wait().await?;
    if !status.success() { return Err(format!("Minecraft terminó con el código {status}").into()); }
    Ok(())
}

fn main() {
    if let Err(error) = tokio::runtime::Runtime::new().expect("Tokio runtime").block_on(run()) {
        eprintln!("RusTree: {error}");
        std::process::exit(1);
    }
}
