use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const FIX: &str = "[EpicOnlineServices]\r\nAuthenticationGraph=Anonymous\r\n";
const MARKER: &str = "AuthenticationGraph=Anonymous";

fn config_dir() -> io::Result<PathBuf> {
    let local = env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA environment variable is not set")
    })?;
    Ok(PathBuf::from(local)
        .join("Chameleon")
        .join("Saved")
        .join("Config")
        .join("Windows"))
}

fn apply() -> io::Result<()> {
    let dir = config_dir()?;
    let ini = dir.join("Engine.ini");

    if ini.exists() {
        let existing = fs::read_to_string(&ini)?;
        if existing.contains(MARKER) {
            println!("Fix is already applied:");
            println!("  {}", ini.display());
            return Ok(());
        }
        let backup = dir.join("Engine.ini.bak");
        fs::copy(&ini, &backup)?;
        println!("Existing Engine.ini backed up to:");
        println!("  {}", backup.display());
    }

    fs::create_dir_all(&dir)?;
    fs::write(&ini, FIX)?;

    println!("Fix applied. Wrote:");
    println!("  {}", ini.display());
    println!();
    println!("The game will now sign in to EOS anonymously instead of using the");
    println!("broken Steam token exchange. Launch MECCHA CHAMELEON from Steam.");
    Ok(())
}

fn remove() -> io::Result<()> {
    let dir = config_dir()?;
    let ini = dir.join("Engine.ini");
    let backup = dir.join("Engine.ini.bak");

    if backup.exists() {
        fs::copy(&backup, &ini)?;
        fs::remove_file(&backup)?;
        println!("Restored original Engine.ini from backup:");
        println!("  {}", ini.display());
    } else if ini.exists() {
        let existing = fs::read_to_string(&ini)?;
        if existing.contains(MARKER) {
            fs::remove_file(&ini)?;
            println!("Fix removed (deleted):");
            println!("  {}", ini.display());
        } else {
            println!("Engine.ini exists but was not created by this tool - leaving it alone:");
            println!("  {}", ini.display());
        }
    } else {
        println!("Nothing to remove - the fix is not applied.");
    }
    Ok(())
}

fn pause() {
    print!("\nPress Enter to close...");
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);
}

fn main() -> ExitCode {
    println!("MECCHA CHAMELEON - EOS \"invalid or missing authentication token\" fix");
    println!();

    let remove_mode = env::args().any(|a| a == "--remove" || a == "-r");
    let result = if remove_mode { remove() } else { apply() };

    let code = match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("\nError: {e}");
            ExitCode::FAILURE
        }
    };

    pause();
    code
}
