use sigmaos_dnf::DnfManager;
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/dnf.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/dnf.json"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: install, remove, search, update, upgrade, info, list, files, clean, autoremove, history");
        process::exit(1);
    }

    let mut mgr = DnfManager::new(state_path())?;

    match args[1].as_str() {
        "install" => {
            if args.len() < 3 {
                eprintln!("Usage: {} install <package>...", args[0]);
                process::exit(1);
            }
            let pkgs: Vec<String> = args[2..].to_vec();
            println!("Installing: {}", pkgs.join(" "));
            mgr.install(&pkgs)?;
            mgr.save()?;
            println!("Installed");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <package>...", args[0]);
                process::exit(1);
            }
            let pkgs: Vec<String> = args[2..].to_vec();
            mgr.remove(&pkgs)?;
            mgr.save()?;
            println!("Removed");
        }
        "search" => {
            if args.len() < 3 {
                eprintln!("Usage: {} search <query>", args[0]);
                process::exit(1);
            }
            print!("{}", mgr.search(&args[2])?);
        }
        "update" => {
            mgr.update()?;
            println!("Updated");
        }
        "upgrade" => {
            mgr.upgrade()?;
            println!("Upgraded");
        }
        "info" => {
            if args.len() < 3 {
                eprintln!("Usage: {} info <package>", args[0]);
                process::exit(1);
            }
            print!("{}", mgr.info(&args[2])?);
        }
        "list" => {
            let q = args.get(2).map(|s| s.as_str());
            print!("{}", mgr.list(q)?);
        }
        "files" => {
            if args.len() < 3 {
                eprintln!("Usage: {} files <package>", args[0]);
                process::exit(1);
            }
            print!("{}", mgr.files(&args[2])?);
        }
        "clean" => {
            mgr.clean()?;
            println!("Cleaned");
        }
        "autoremove" => {
            mgr.autoremove()?;
            println!("Autoremoved");
        }
        "history" => {
            print!("{}", mgr.history()?);
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
