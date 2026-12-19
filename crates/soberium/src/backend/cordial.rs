use super::background::{run_task, Progress};
use super::destination::Destination;
use super::server_history;
use crate::backend::refresh;
use crate::state::{AppState, Client};
use anyhow::{anyhow, Context};
use gtk::glib;
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use std::cell::RefCell;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone)]
struct Running {
    process_group: i32,
    exited: Arc<AtomicBool>,
}

thread_local! {
    static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
}

fn shell_program() -> std::ffi::OsString {
    if let Some(program) = std::env::var_os("SOBERIUM_CORDIAL_SHELL") {
        return program;
    }
    if let Ok(executable) = std::env::current_exe() {
        if let Some(sibling) = executable.parent().map(|directory| directory.join("cordial-shell")) {
            if sibling.is_file() {
                return sibling.into_os_string();
            }
        }
    }
    "cordial-shell".into()
}

pub fn installed_build() -> Option<String> {
    cordial_update::store::list_in(&cordial_update::store::root())
        .into_iter()
        .filter(|entry| entry.launchable())
        .max_by(|a, b| cordial_update::store::compare(&a.version, &b.version))
        .map(|entry| entry.version)
}

pub fn install(progress: &Progress) -> anyhow::Result<()> {
    progress.step("Installing Roblox for Cordial");
    let shell = shell_program();
    let mut child = Command::new(&shell)
        .arg("--install-build")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Couldn't run {}", shell.to_string_lossy()))?;

    let stdout = child.stdout.take().context("Cordial's installer gave no output")?;
    let stderr = child.stderr.take().context("Cordial's installer gave no errors")?;
    let errors = std::thread::spawn(move || {
        use std::io::Read;
        let mut text = String::new();
        let _ = std::io::BufReader::new(stderr).read_to_string(&mut text);
        text
    });

    use std::io::BufRead;
    for line in std::io::BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if !line.is_empty() {
            progress.step(line.to_owned());
        }
    }

    let status = child.wait().context("Couldn't wait for Cordial's installer")?;
    let errors = errors.join().unwrap_or_default();
    if !status.success() {
        let detail = errors.trim();
        if detail.is_empty() {
            return Err(anyhow!("Cordial's installer exited with {status}"));
        }
        return Err(anyhow!(detail.to_owned()));
    }
    Ok(())
}

pub fn play(state: &AppState, destination: Destination) {
    run_task(
        state,
        move |progress| {
            if installed_build().is_none() {
                return Err(anyhow!(
                    "Roblox isn't installed for Cordial yet. Press Install to download it."
                ));
            }
            Ok(destination.resolve(progress))
        },
        move |state, launch| {
            refresh(state);
            if let Some(picked_server) = launch.picked_server {
                server_history::expect_join_to(picked_server);
            }
            if let Err(error) = start(state, launch.uri.as_deref()) {
                state.report_error(&format!("{error:#}"));
            }
        },
    );
}

pub fn start(state: &AppState, link: Option<&str>) -> anyhow::Result<()> {
    if RUNNING.with(|running| running.borrow().is_some()) {
        return Err(anyhow!("Cordial is already running."));
    }

    let shell = shell_program();
    let mut command = Command::new(&shell);
    command
        .arg("--play")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if let Some(link) = link {
        command.arg(link);
    }

    state.clear_log();
    state.append_log("Starting Roblox with Cordial...\n");
    let mut child = command
        .spawn()
        .with_context(|| format!("Couldn't run {}", shell.to_string_lossy()))?;
    let process_group = child.id() as i32;
    let exited = Arc::new(AtomicBool::new(false));
    RUNNING.with(|running| {
        running.replace(Some(Running {
            process_group,
            exited: exited.clone(),
        }))
    });

    state.set_running_client(Client::Player);
    state.set_running(true);
    state.set_stopping(false);
    state.set_roblox_graphics_started(true);

    let (line_sender, line_receiver) = async_channel::unbounded::<String>();
    if let Some(stdout) = child.stdout.take() {
        spawn_line_reader(stdout, line_sender.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_line_reader(stderr, line_sender.clone());
    }
    drop(line_sender);

    let logging_state = state.clone();
    glib::spawn_future_local(async move {
        while let Ok(line) = line_receiver.recv().await {
            logging_state.append_log(&format!("{line}\n"));
        }
    });

    let (exit_sender, exit_receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let status = child.wait();
        exited.store(true, Ordering::SeqCst);
        let _ = exit_sender.send_blocking(status);
    });

    let state = state.clone();
    glib::spawn_future_local(async move {
        let status = exit_receiver.recv().await;
        RUNNING.with(|running| {
            running.replace(None);
        });
        state.set_roblox_graphics_started(false);
        state.set_stopping(false);
        state.set_running(false);
        if let Ok(Ok(status)) = status {
            if !status.success() {
                state.append_log(&format!("Cordial exited with {status}\n"));
            }
        }
        refresh(&state);
    });

    Ok(())
}

fn spawn_line_reader(reader: impl std::io::Read + Send + 'static, sender: async_channel::Sender<String>) {
    std::thread::spawn(move || {
        use std::io::BufRead;
        for line in std::io::BufReader::new(reader).lines() {
            let Ok(line) = line else { break };
            if sender.send_blocking(line).is_err() {
                break;
            }
        }
    });
}

pub fn stop() {
    let Some(running) = RUNNING.with(|running| running.borrow().clone()) else {
        return;
    };
    let pid = Pid::from_raw(running.process_group);
    let _ = killpg(pid, Signal::SIGTERM);
    glib::timeout_add_seconds_local_once(10, move || {
        if !running.exited.load(Ordering::SeqCst) {
            let _ = killpg(pid, Signal::SIGKILL);
        }
    });
}
