use mac_app_updater::{Result, Updater, macos_app_bundle_from_exe};
use std::{env, path::Path};

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["store"] {
        return mac_app_updater::open_store_updates();
    }
    let [repo, pattern, flake, rest @ ..] = args.as_slice() else {
        return Err("Expected owner/repo, DMG pattern and flake directory".into());
    };
    let install = match rest {
        [] => None,
        [approved, pid] => Some((approved.as_str(), pid.parse()?)),
        _ => return Err("Expected approved version and parent PID".into()),
    };
    let app = macos_app_bundle_from_exe(&env::current_exe()?.canonicalize()?)
        .ok_or("Run inside Contents/MacOS")?;
    let updater = Updater {
        repo,
        dmg_pattern: pattern,
        app: &app,
        flake: Path::new(flake),
    };
    println!("{}", updater.check(install)?);
    Ok(())
}
