//! One read-only sample of a foreground application's menu, never a global monitor.
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(test, target_os = "macos"))]
mod model;

use std::process::ExitCode;

#[cfg(not(target_os = "macos"))]
fn main() -> ExitCode {
    eprintln!("This diagnostic requires a macOS desktop session.");
    ExitCode::from(2)
}

#[cfg(target_os = "macos")]
fn main() -> ExitCode {
    let choice = std::env::args().nth(1).unwrap_or_default();
    if choice == "--check" {
        return if macos::trusted() {
            ExitCode::SUCCESS
        } else {
            eprintln!("status=access-denied");
            ExitCode::from(3)
        };
    }
    if !matches!(choice.as_str(), "telegram" | "figma" | "vscode" | "codex") {
        eprintln!("Expected telegram, figma, vscode, codex or --check");
        return ExitCode::from(2);
    }
    // Before sampling, the wrapper waits for the user to select a test window.
    // Use a fresh process for each sample so the AppKit foreground state is fresh.
    objc2::rc::autoreleasepool(|_| match macos::sample(&choice) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("app={choice} status={reason}");
            ExitCode::FAILURE
        }
    })
}
