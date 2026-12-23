//! The 1.0-rc release contract's battery — the plan's P5 row
//! deliverable `` `1.0-rc` `` (`docs/AEOLUS_V1_ARCHITECTURE.md` §8: "…,
//! gpui-component bridge, docs book, public benchmarks, `1.0-rc`") and
//! §10's "Done" definition for 1.0 as the rc's acceptance spec.
//!
//! Written FIRST (the RED spec): the suite fails against the 0.19.0
//! tree — the acceptance test (`the_real_tree_is_on_the_rc_track`,
//! the plan line pinned as the exit code) drifts on every check until
//! the rc state lands. The battery drives the driver's real argv seam
//! (`run(args, out, err) -> i32`, the aeolus-cli precedent) — never a
//! parallel function call — and the fixture tests run against a temp
//! root so a test never mutates the real tree (the driver battery's
//! own rule).

use std::path::PathBuf;

use xtask::run;

fn argv(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| (*a).to_string()).collect()
}

/// A unique temp root per test (the release contract resolves the
/// fixture tree against it); removed on drop so a failed assert does
/// not leak the tree.
struct TempRoot(PathBuf);

impl TempRoot {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "xtask-release-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock is after the epoch")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp root creates");
        Self(dir)
    }

    fn path(&self) -> &str {
        self.0.to_str().expect("temp root is utf8")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const RC_VERSION: &str = "1.0.0-rc.1";

/// The consistent rc fixture: a three-member workspace on the rc
/// track — the publishable core (no `publish = false`), the git-only
/// pipeline member depending on it and a git-only leaf — with the
/// CHANGELOG release section filed and the README status naming the
/// version. Every check answers `ok` against this tree.
fn write_consistent_rc_tree(root: &str) {
    let manifest = format!(
        "[workspace]\n\
         resolver = \"2\"\n\
         members = [\n    \"crates/demo-core\",\n    \"crates/demo-pipe\",\n    \"crates/demo-git\",\n]\n\n\
         [workspace.package]\n\
         version = \"{RC_VERSION}\"\n\
         edition = \"2024\"\n\
         license = \"MIT OR Apache-2.0\"\n\
         repository = \"https://example.com/demo\"\n\n\
         [workspace.dependencies]\n\
         demo-core = {{ version = \"{RC_VERSION}\", path = \"crates/demo-core\" }}\n\
         demo-pipe = {{ version = \"{RC_VERSION}\", path = \"crates/demo-pipe\" }}\n\
         demo-git = {{ version = \"{RC_VERSION}\", path = \"crates/demo-git\" }}\n"
    );
    std::fs::write(format!("{root}/Cargo.toml"), manifest).expect("root manifest writes");
    let core = "[package]\n\
         name = \"demo-core\"\n\
         version.workspace = true\n\
         edition.workspace = true\n\
         rust-version = \"1.100.1\"\n\n\
         [lints]\n\
         workspace = true\n";
    std::fs::create_dir_all(format!("{root}/crates/demo-core")).expect("core dir creates");
    std::fs::write(format!("{root}/crates/demo-core/Cargo.toml"), core)
        .expect("core manifest writes");
    let pipe = format!(
        "[package]\n\
         name = \"demo-pipe\"\n\
         version.workspace = true\n\
         edition.workspace = true\n\
         rust-version = \"1.100.1\"\n\
         publish = false\n\n\
         [dependencies]\n\
         demo-core = {{ version = \"{RC_VERSION}\", path = \"../demo-core\" }}\n"
    );
    std::fs::create_dir_all(format!("{root}/crates/demo-pipe")).expect("pipe dir creates");
    std::fs::write(format!("{root}/crates/demo-pipe/Cargo.toml"), pipe)
        .expect("pipe manifest writes");
    let git = "[package]\n\
              name = \"demo-git\"\n\
              version.workspace = true\n\
              edition.workspace = true\n\
              rust-version = \"1.100.1\"\n\
              publish = false\n";
    std::fs::create_dir_all(format!("{root}/crates/demo-git")).expect("git dir creates");
    std::fs::write(format!("{root}/crates/demo-git/Cargo.toml"), git).expect("git manifest writes");
    let changelog = format!(
        "# Changelog\n\n\
         ## [Unreleased]\n\n\
         ## [{RC_VERSION}] - 2026-12-23\n\n\
         ### Fixed\n\n\
         - the demo pipe's fixture entry.\n"
    );
    std::fs::write(format!("{root}/CHANGELOG.md"), changelog).expect("changelog writes");
    let readme = format!(
        "# Demo\n\n\
         ## Status & roadmap\n\n\
         **{RC_VERSION}** (2026-12). The rc track's fixture preamble.\n"
    );
    std::fs::write(format!("{root}/README.md"), readme).expect("readme writes");
}

/// Overwrite one fixture file's first needle occurrence — the per-test
/// mutation. A missing needle panics naming the file (the
/// no-silent-failures rule); the FIRST occurrence is the contract so a
/// needle that also appears later in the file cannot silently rewrite
/// two faces of the fixture.
fn patch(root: &str, path: &str, find: &str, replace: &str) {
    let full = format!("{root}/{path}");
    let text = std::fs::read_to_string(&full).expect("fixture file reads");
    let Some(index) = text.find(find) else {
        panic!("patch needle {find:?} missing in {full}");
    };
    let mut patched = String::with_capacity(text.len() + replace.len());
    patched.push_str(&text[..index]);
    patched.push_str(replace);
    patched.push_str(&text[index + find.len()..]);
    std::fs::write(&full, patched).expect("fixture file writes");
}

fn verify_release(root: Option<&str>) -> (i32, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let args: Vec<String> = match root {
        Some(dir) => argv(&["verify-release", "--root", dir]),
        None => argv(&["verify-release"]),
    };
    let code = run(args, &mut out, &mut err);
    let mut report = String::from_utf8(out).expect("utf8 report");
    report.push_str(&String::from_utf8_lossy(&err));
    (code, report)
}

// ── the consistent tree answers clean ────────────────────────────────

#[test]
fn the_consistent_rc_tree_answers_clean() {
    let root = TempRoot::new("clean");
    write_consistent_rc_tree(root.path());
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 0, "report:\n{report}");
    for check in [
        "workspace-version",
        "member-inheritance",
        "workspace-dep-versions",
        "member-dep-versions",
        "publishing-discipline",
        "msrv-consistency",
        "changelog-release",
        "readme-status",
    ] {
        let row = report
            .lines()
            .find(|line| line.contains(check))
            .unwrap_or_else(|| panic!("check {check} missing from report:\n{report}"));
        assert!(row.contains("ok"), "check {check} not ok:\n{row}");
    }
    assert!(!report.contains("DRIFT"), "report:\n{report}");
}

// ── the plan line: the rc track ──────────────────────────────────────

#[test]
fn a_non_rc_version_is_the_contract_drift() {
    let root = TempRoot::new("non-rc");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "Cargo.toml",
        "version = \"1.0.0-rc.1\"",
        "version = \"0.19.0\"",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(
        code, 1,
        "the 0.x tree must drift the rc contract:\n{report}"
    );
    let row = report
        .lines()
        .find(|line| line.contains("workspace-version"))
        .expect("workspace-version row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
    assert!(
        row.contains("0.19.0"),
        "the drift names the version it found:\n{row}"
    );
}

#[test]
fn a_non_1_0_0_core_is_drift_even_with_an_rc_suffix() {
    let root = TempRoot::new("wrong-core");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "Cargo.toml",
        "version = \"1.0.0-rc.1\"",
        "version = \"0.19.0-rc.1\"",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    assert!(report.contains("workspace-version"), "report:\n{report}");
}

// ── the version's propagation ────────────────────────────────────────

#[test]
fn a_member_local_version_is_drift() {
    let root = TempRoot::new("local-version");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "crates/demo-pipe/Cargo.toml",
        "version.workspace = true",
        "version = \"1.0.0-rc.1\"",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("member-inheritance"))
        .expect("member-inheritance row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

#[test]
fn a_workspace_dep_version_mismatch_is_drift() {
    let root = TempRoot::new("ws-dep");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "Cargo.toml",
        "demo-git = { version = \"1.0.0-rc.1\", path = \"crates/demo-git\" }",
        "demo-git = { version = \"0.19.0\", path = \"crates/demo-git\" }",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("workspace-dep-versions"))
        .expect("workspace-dep-versions row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

#[test]
fn a_member_dep_version_mismatch_is_drift() {
    let root = TempRoot::new("member-dep");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "crates/demo-pipe/Cargo.toml",
        "demo-core = { version = \"1.0.0-rc.1\", path = \"../demo-core\" }",
        "demo-core = { version = \"0.19.0\", path = \"../demo-core\" }",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("member-dep-versions"))
        .expect("member-dep-versions row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

// ── the publishing discipline at rc ──────────────────────────────────

#[test]
fn an_empty_publishable_set_is_drift() {
    let root = TempRoot::new("no-publishable");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "crates/demo-core/Cargo.toml",
        "[lints]",
        "publish = false\n\n[lints]",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("publishing-discipline"))
        .expect("publishing-discipline row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

#[test]
fn a_publishable_member_over_a_git_only_dep_is_drift() {
    let root = TempRoot::new("publish-over-git");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "crates/demo-core/Cargo.toml",
        "[lints]",
        "[dependencies]\ndemo-git = { version = \"1.0.0-rc.1\", path = \"../demo-git\" }\n\n[lints]",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("publishing-discipline"))
        .expect("publishing-discipline row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

// ── the MSRV face ────────────────────────────────────────────────────

#[test]
fn a_msrv_mismatch_is_drift() {
    let root = TempRoot::new("msrv");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "crates/demo-git/Cargo.toml",
        "rust-version = \"1.100.1\"",
        "rust-version = \"1.88.0\"",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("msrv-consistency"))
        .expect("msrv-consistency row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

// ── the release records ──────────────────────────────────────────────

#[test]
fn an_unfiled_release_section_is_drift() {
    let root = TempRoot::new("changelog");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "CHANGELOG.md",
        &format!("## [{RC_VERSION}] - 2026-12-23"),
        "## [0.19.0] - 2026-11-11",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("changelog-release"))
        .expect("changelog-release row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

#[test]
fn a_stale_readme_status_is_drift() {
    let root = TempRoot::new("readme");
    write_consistent_rc_tree(root.path());
    patch(
        root.path(),
        "README.md",
        &format!("**{RC_VERSION}**"),
        "**v0.19.0**",
    );
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    let row = report
        .lines()
        .find(|line| line.contains("readme-status"))
        .expect("readme-status row");
    assert!(row.contains("DRIFT"), "row:\n{row}");
}

// ── the honest-failure contract ──────────────────────────────────────

#[test]
fn a_missing_root_manifest_is_a_named_drift_not_a_panic() {
    let root = TempRoot::new("empty");
    let (code, report) = verify_release(Some(root.path()));
    assert_eq!(code, 1, "report:\n{report}");
    assert!(report.contains("DRIFT"), "report:\n{report}");
}

// ── the surface ──────────────────────────────────────────────────────

#[test]
fn verify_release_is_in_the_usage() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(run(argv(&["--help"]), &mut out, &mut err), 0);
    assert!(
        String::from_utf8(out)
            .expect("utf8")
            .contains("verify-release"),
        "the usage names verify-release"
    );
}

// ── the acceptance test: the real tree is on the rc track ────────────

#[test]
fn the_real_tree_is_on_the_rc_track() {
    // The plan line this pins (`docs/AEOLUS_V1_ARCHITECTURE.md` §8,
    // P5 row): "…, gpui-component bridge, docs book, public
    // benchmarks, `1.0-rc`". The workspace IS the 1.0 release
    // candidate: the version, its propagation, the publishing
    // discipline, the MSRV face and the release records all answer
    // through one gate.
    let (code, report) = verify_release(None);
    assert_eq!(code, 0, "the real tree drifts the rc contract:\n{report}");
    assert!(!report.contains("DRIFT"), "report:\n{report}");
}
