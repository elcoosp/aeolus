//! Consumer demonstration: the 1.0-rc release contract's gate — the
//! P5 row's `1.0-rc` deliverable as a host-callable check. The whole
//! program is the library `run(args, out, err) -> code` shape (the
//! driver's own seam, argument list WITHOUT the argv-0 program name,
//! two sinks, exit code back), so a release script or a CI step calls
//! the gate exactly the way this example does.
//!
//! ```sh
//! cargo run -p xtask --example release
//! ```
//!
//! The command is READ-ONLY (the release contract walks manifests,
//! the CHANGELOG and the README — it writes nothing), so the example
//! mutates nothing: a clean rc tree answers green, a drift names its
//! reason and the non-zero exit code is the shape a release CI step
//! returns.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = xtask::run(["verify-release".to_owned()], &mut out, &mut err);
    println!("── xtask verify-release (exit {code}) ──");
    print!("{}", String::from_utf8_lossy(&out));
    if !err.is_empty() {
        print!("{}", String::from_utf8_lossy(&err));
    }

    // The gate's verdict as the process code: `0` the workspace is on
    // the rc track with every release face in lockstep, `1` drift —
    // the row the release checklist consumes.
    ExitCode::from(code as u8)
}
