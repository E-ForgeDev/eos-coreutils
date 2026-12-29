use std::env;
use std::io::{stdout, Write};
use arg_parser::ArgParser;

const MAN_PAGE: &'static str = /* @MANSTART{shutdown} */ r#"
NAME
    shutdown - stop the system

SYNOPSIS
    shutdown [ -h | --help ] [ -r | --reboot ]

DESCRIPTION
    Attempt to shutdown the system using ACPI. Failure will be logged to the terminal

OPTIONS
    -h
    --help
        display this help and exit

    -r
    --reboot
        reboot instead of powering off
"#; /* @MANEND */

fn main() -> anyhow::Result<()> {
    let stdout = stdout();
    let mut stdout = stdout.lock();
    let mut parser = ArgParser::new(1)
        .add_flag(&["h", "help"])
        .add_flag(&["r", "reboot"]);
    parser.parse(env::args());

    if parser.found("help") {
        stdout.write(MAN_PAGE.as_bytes())?;
        stdout.flush()?;
        return Ok(());
    }

    shutdown(parser.found("reboot"))?;
    Ok(())
}

#[cfg(target_os = "redox")]
fn shutdown(reboot: bool) -> anyhow::Result<()> {
    let message = if reboot {
        "reset"
    } else {
        "shutdown"
    };

    // The kernel stops the machine at once and nothing unmounts the filesystems, which may still
    // hold the newest changes in memory for a moment. A failure must not keep the machine running.
    if let Err(err) = std::fs::File::open("/").and_then(|root| root.sync_all()) {
        eprintln!("shutdown: failed to sync /: {err}");
    }
    // RedoxFS syncs by itself within 200 ms, this covers the other mounted filesystems
    std::thread::sleep(std::time::Duration::from_millis(300));

    std::fs::write("/scheme/sys/kstop", message.as_bytes())?;
    Ok(())
}

#[cfg(not(target_os = "redox"))]
fn shutdown(_reboot: bool) -> anyhow::Result<()> {
    unimplemented!("This program only works on Redox at present.");
}
