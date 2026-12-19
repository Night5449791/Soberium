use cordial_update::provider::{Cancel, Progress};
use std::io::Write;

pub fn run() -> u8 {
    let cancel = Cancel::new();
    let store = cordial_update::install::Store::live(cordial_shell::profile::all_pinned_versions());
    let mut last = String::new();
    let outcome = cordial_update::provider::update_store(&store, &cancel, &mut |progress| {
        let line = match progress {
            Progress::Asking { provider } => format!("Asking {provider}"),
            Progress::Fetching { file, done, total } => match total {
                Some(total) if total > 0 => {
                    let percent = (done.saturating_mul(100) / total).min(100);
                    format!("Downloading {file} ({percent}%)")
                }
                _ => format!("Downloading {file}"),
            },
            Progress::Verifying { file } => format!("Verifying {file}"),
        };
        if line != last {
            last = line.clone();
            println!("{line}");
            let _ = std::io::stdout().flush();
        }
    });
    match outcome {
        Ok(version) => {
            println!("Installed Roblox {version}");
            0
        }
        Err(why) => {
            eprintln!("cordial: {why}");
            1
        }
    }
}
