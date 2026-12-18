//! Print the game's local telemetry, one line per second.
//!
//! See the `telemetry` module docs for switching the stream on. The argument is
//! the channel folder, for its passphrase (5.0).
//!
//! ```bash
//! cargo run --example telemetry_dump --no-default-features --features telemetry -- C:\Games\StarCitizen\PTU
//! ```

use std::ops::ControlFlow;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use sc_dossier::telemetry::{self, Status};

fn main() -> std::io::Result<()> {
    let dir = std::env::args_os().nth(1).map(PathBuf::from);
    let passphrase = move || dir.as_deref().and_then(telemetry::passphrase);
    let mut last = Instant::now() - Duration::from_secs(1);
    let handle = telemetry::spawn(telemetry::DEFAULT_ADDR, passphrase, move |status| {
        match status {
            Status::Frame(f) => {
                if last.elapsed() >= Duration::from_secs(1) {
                    last = Instant::now();
                    let ship = f.vehicle.as_ref().map(|v| v.class_name.as_str());
                    let i = f
                        .vehicle
                        .as_ref()
                        .and_then(|v| v.flight.as_ref())
                        .map(|fl| fl.instruments);
                    let qt = f
                        .vehicle
                        .as_ref()
                        .and_then(|v| v.quantum.as_ref())
                        .map(|q| q.state);
                    let place = f
                        .actor
                        .as_ref()
                        .and_then(|a| a.location.as_ref())
                        .and_then(|l| l.hierarchy.first())
                        .map(|p| p.name.as_str());
                    println!(
                        "ship={ship:?} speed={:?} alt={:?} hdg={:?} qt={qt:?} at={place:?} hp={:?} events={:?}",
                        i.map(|i| i.speed),
                        i.and_then(|i| i.altitude),
                        i.and_then(|i| i.heading),
                        f.actor.as_ref().map(|a| a.health.current),
                        f.events,
                    );
                }
            }
            other => println!("{other:?}"),
        }
        ControlFlow::Continue(())
    })?;
    let _ = handle.join();
    Ok(())
}
