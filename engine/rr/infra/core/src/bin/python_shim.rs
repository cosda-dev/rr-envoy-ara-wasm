use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let status = if cfg!(windows) {
        run_windows(&args)
    } else {
        run_unix(&args)
    };

    std::process::exit(status);
}

fn run_unix(args: &[String]) -> i32 {
    let target = env::var("PYTHON_SHIM_LINUX").unwrap_or_else(|_| "python3".to_string());
    let status = Command::new(target)
        .args(args)
        .status()
        .expect("python-shim: failed to execute python3");
    status.code().unwrap_or(1)
}

fn run_windows(args: &[String]) -> i32 {
    let mut cmd = if is_wsl_interop() {
        let mut c = Command::new("wsl");
        c.arg("python3");
        c
    } else {
        let target = env::var("PYTHON_SHIM_WINDOWS").unwrap_or_else(|_| "py".to_string());
        Command::new(target)
    };

    let status = cmd.args(args).status().expect("python-shim: failed to execute");
    status.code().unwrap_or(1)
}

fn is_wsl_interop() -> bool {
    env::var("WSL_INTEROP").is_ok() || env::var("WSL_DISTRO_NAME").is_ok()
}
