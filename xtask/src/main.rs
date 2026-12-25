//! Workspace automation CLI entrypoint for `idle-theme`.

#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    xtask::cli::run()
}
