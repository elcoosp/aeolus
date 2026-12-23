//! The 1.0-rc release contract (plan `docs/AEOLUS_V1_ARCHITECTURE.md`
//! §8's P5 row: "…, gpui-component bridge, docs book, public
//! benchmarks, `1.0-rc`" — the row's last unlanded deliverable, with
//! §10's "Done" definition for 1.0 as the rc's acceptance spec).
//!
//! One walk over the workspace's release-state files — the root
//! manifest, every member manifest, the CHANGELOG and the README —
//! eight checks, each a [`ReleaseCheck`] impl, every verdict a report
//! row. The exit code is the driver's contract (0 clean / 1 drift):
//! the same shape the `verify-tables` / `verify-gpui-caps` /
//! `verify-book` gates keep, so a release CI step reads like the
//! artifact gates beside it.
//!
//! The checks walk the manifest TEXT, not a TOML tree (the driver has
//! no TOML dependency — the workspace's tooling discipline), through
//! one section reader (`section_lines`, private) the checks share. The
//! contract is consistency, not a hardcoded version string: the
//! workspace version must sit ON the rc track ([`is_rc_track`]) and
//! every other face must name the SAME version it reads off the root
//! manifest — so the gate pins `1.0.0-rc.1` today and `1.0.0-rc.2`
//! without an edit.

use std::fs;
use std::path::{Path, PathBuf};

/// Exit codes ride the driver's contract (`0` clean, `1` drift).
use crate::{EXIT_DRIFT, EXIT_OK};

// ── the report ───────────────────────────────────────────────────────

/// One check's verdict: the boolean the exit code folds and the detail
/// line the report shows (a drift names the face it found, never just
/// "mismatch" — the no-silent-failures rule the gates keep).
pub struct CheckVerdict {
    /// `true` when the check's contract holds.
    pub ok: bool,
    /// The one-line detail: the observed state, drift or clean.
    pub detail: String,
}

impl CheckVerdict {
    /// A clean verdict with the given detail line.
    fn ok(detail: impl Into<String>) -> Self {
        Self {
            ok: true,
            detail: detail.into(),
        }
    }

    /// A drift verdict with the given detail line.
    fn drift(detail: impl Into<String>) -> Self {
        Self {
            ok: false,
            detail: detail.into(),
        }
    }
}

/// One release-contract check: a stable report name and the walk over
/// the release-state files the verdict answers from. The object-safe
/// shape lets the gate run a fixed ordered array of checks — the
/// report's row order is part of its determinism contract.
pub trait ReleaseCheck: Sync {
    /// The report row's name (snake_case, stable — a drift report is
    /// greppable by it).
    fn name(&self) -> &'static str;

    /// The walk: read what the check needs under `root`, answer the
    /// verdict. A missing file is a drift verdict with the reason
    /// named, never a panic (the honest-failure contract).
    fn verify(&self, root: &Path) -> CheckVerdict;
}

/// The checks, in report order.
const CHECKS: &[&dyn ReleaseCheck] = &[
    &WorkspaceVersion,
    &MemberInheritance,
    &WorkspaceDepVersions,
    &MemberDepVersions,
    &PublishingDiscipline,
    &MsrvConsistency,
    &ChangelogReleaseSection,
    &ReadmeStatus,
];

/// `cargo xtask verify-release` — the whole gate. Every check's row
/// lands on `out`; the exit is `0` only when all eight answer clean.
pub fn verify(root: &Path, out: &mut dyn std::io::Write) -> i32 {
    let mut exit = EXIT_OK;
    let mut report = String::new();
    let version = workspace_version(root).unwrap_or_else(|| "(unreadable)".to_owned());
    report.push_str(&format!(
        "release contract — {version} (the P5 row's `1.0-rc` deliverable)\n"
    ));
    for check in CHECKS {
        let verdict = check.verify(root);
        if !verdict.ok {
            exit = EXIT_DRIFT;
        }
        let mark = if verdict.ok { "ok" } else { "DRIFT" };
        report.push_str(&format!(
            "  {mark:<5}  {:<24}  {}\n",
            check.name(),
            verdict.detail
        ));
    }
    let _ = out.write_all(report.as_bytes());
    exit
}

// ── the rc track ─────────────────────────────────────────────────────

/// The 1.0 release-candidate track: a `1.0.0-rc.N` version — the
/// `1.0.0` core with an `rc.`-prefixed numeric prerelease. `1.0.0`
/// itself (the final cut) and every `0.x` version sit off the track,
/// which is exactly the drift the P5 row's `1.0-rc` deliverable names:
/// a tree still resolving at `0.19.0` is not the release candidate.
pub fn is_rc_track(version: &str) -> bool {
    let Some((core, pre)) = version.split_once('-') else {
        return false;
    };
    if core != "1.0.0" {
        return false;
    }
    let Some(n) = pre.strip_prefix("rc.") else {
        return pre == "rc";
    };
    !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
}

// ── the shared manifest reader ───────────────────────────────────────

/// One TOML table's body: the lines after the `[section]` header until
/// the next header or EOF, comment lines dropped, lines trimmed. The
/// one reader every check walks — the hand-rolled shape the workspace
/// tooling keeps (the book structure walk's precedent: no TOML crate,
/// one documented reader).
fn section_lines<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            inside = trimmed == header;
            continue;
        }
        if inside && !trimmed.is_empty() && !trimmed.starts_with('#') {
            lines.push(trimmed);
        }
    }
    lines
}

/// The value a `key = "value"` line carries (the last quoted segment).
fn quoted_value(line: &str) -> Option<&str> {
    line.split('"').nth(1)
}

/// Read a file under the root as UTF-8 (`None` names the honest miss —
/// a missing release-state file is drift, not a panic).
fn read(root: &Path, rel: &str) -> Option<String> {
    fs::read_to_string(root.join(rel)).ok()
}

/// The workspace version: `[workspace.package]`'s `version = "…"` in
/// the root manifest.
fn workspace_version(root: &Path) -> Option<String> {
    let text = read(root, "Cargo.toml")?;
    section_lines(&text, "[workspace.package]")
        .into_iter()
        .find(|line| line.starts_with("version = "))
        .and_then(quoted_value)
        .map(ToOwned::to_owned)
}

/// The workspace member list: `[workspace]`'s `members = [ … ]`, one
/// quoted path per line (the root manifest's array carries inline
/// comment rows between the entries — the comment skip covers them).
fn members(root: &Path) -> Vec<String> {
    let Some(text) = read(root, "Cargo.toml") else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    let mut inside = false;
    for line in section_lines(&text, "[workspace]") {
        if line.starts_with("members") {
            inside = true;
            continue;
        }
        if inside {
            if line.contains(']') {
                break;
            }
            if let Some(value) = quoted_value(line) {
                paths.push(value.to_owned());
            }
        }
    }
    paths
}

/// One parsed path dependency: the dep name, the pinned version and
/// the manifest-relative path, from a `name = { version = "…", path =
/// "…" }` line (the inline-table form the manifests keep for every
/// version-pinned path dep).
struct PathDep {
    name: String,
    version: String,
    path: String,
}

/// Parse one manifest line into a [`PathDep`] when it names one.
fn parse_path_dep(line: &str) -> Option<PathDep> {
    if !line.contains("path = ") || !line.contains("version = ") {
        return None;
    }
    let name = line.split('=').next()?.trim().to_owned();
    let version = quoted_value_after(line, "version = ")?.to_owned();
    let path = quoted_value_after(line, "path = ")?.to_owned();
    Some(PathDep {
        name,
        version,
        path,
    })
}

/// The quoted value following a `needle` in one line (the inline-table
/// reader's key-scoped form — `version = ` and `path = ` both carry a
/// quoted value, `quoted_value` alone would take the first quote pair).
fn quoted_value_after<'a>(line: &'a str, needle: &str) -> Option<&'a str> {
    let index = line.find(needle)?;
    let rest = &line[index + needle.len()..];
    let end = rest.find('"')?;
    let start = end + 1;
    let close = rest[start..].find('"')? + start;
    Some(&rest[start..close])
}

/// Normalize a manifest-relative dependency path against the declaring
/// member's workspace-relative directory into a workspace-relative
/// form (the member-dep walk's join: `crates/demo` + `../core`
/// becomes `crates/core`, the form the member list carries).
fn workspace_relative(member: &str, dep_path: &str) -> PathBuf {
    let joined = Path::new(member).join(dep_path);
    let mut parts: Vec<&str> = Vec::new();
    for component in joined.components() {
        match component {
            std::path::Component::Normal(part) => parts.push(part.to_str().unwrap_or("")),
            std::path::Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    parts.into_iter().collect()
}

// ── check 1: the version sits on the rc track ────────────────────────

struct WorkspaceVersion;

impl ReleaseCheck for WorkspaceVersion {
    fn name(&self) -> &'static str {
        "workspace-version"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let Some(version) = workspace_version(root) else {
            return CheckVerdict::drift("the root manifest carries no [workspace.package] version");
        };
        if is_rc_track(&version) {
            CheckVerdict::ok(format!("{version} (the 1.0 release-candidate track)"))
        } else {
            CheckVerdict::drift(format!(
                "{version} is off the rc track — the P5 row's `1.0-rc` deliverable wants \
                 a 1.0.0-rc.N release candidate"
            ))
        }
    }
}

// ── check 2: every member inherits the workspace version ─────────────

struct MemberInheritance;

impl ReleaseCheck for MemberInheritance {
    fn name(&self) -> &'static str {
        "member-inheritance"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let list = members(root);
        if list.is_empty() {
            return CheckVerdict::drift("no workspace members parsed from the root manifest");
        }
        let mut stale = Vec::new();
        let mut missing = Vec::new();
        let mut inherited = 0usize;
        for member in &list {
            let rel = format!("{member}/Cargo.toml");
            let Some(text) = read(root, &rel) else {
                stale.push(member.clone());
                continue;
            };
            let package = section_lines(&text, "[package]");
            let local = package.iter().any(|line| line.starts_with("version = "));
            let inherits = package.contains(&"version.workspace = true");
            if local {
                stale.push(member.clone());
            } else if inherits {
                inherited += 1;
            } else {
                missing.push(member.clone());
            }
        }
        if stale.is_empty() && missing.is_empty() {
            CheckVerdict::ok(format!("{inherited} members inherit the workspace version"))
        } else {
            CheckVerdict::drift(format!(
                "stale local versions: {stale:?}; no version face at all: {missing:?} — \
                 every member carries version.workspace = true"
            ))
        }
    }
}

// ── check 3: the workspace-dependency pins ───────────────────────────

struct WorkspaceDepVersions;

impl ReleaseCheck for WorkspaceDepVersions {
    fn name(&self) -> &'static str {
        "workspace-dep-versions"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let Some(version) = workspace_version(root) else {
            return CheckVerdict::drift("no workspace version to pin against");
        };
        let Some(text) = read(root, "Cargo.toml") else {
            return CheckVerdict::drift("the root manifest is unreadable");
        };
        let mut stale = Vec::new();
        let mut pinned = 0usize;
        for line in section_lines(&text, "[workspace.dependencies]") {
            let Some(dep) = parse_path_dep(line) else {
                continue;
            };
            // Registry entries and non-crate paths ride their own
            // versions; the contract scopes to the workspace's own
            // crates (the path prefix every member lives under).
            if !dep.path.starts_with("crates/") {
                continue;
            }
            pinned += 1;
            if dep.version != version {
                stale.push(format!("{} = {}", dep.name, dep.version));
            }
        }
        if stale.is_empty() {
            CheckVerdict::ok(format!("{pinned} workspace-dep pins carry {version}"))
        } else {
            CheckVerdict::drift(format!(
                "stale pins against {version}: {} — the [workspace.dependencies] path deps \
                 stay in lockstep",
                stale.join(", ")
            ))
        }
    }
}

// ── check 4: the members' own version-pinned path deps ───────────────

struct MemberDepVersions;

impl ReleaseCheck for MemberDepVersions {
    fn name(&self) -> &'static str {
        "member-dep-versions"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let Some(version) = workspace_version(root) else {
            return CheckVerdict::drift("no workspace version to pin against");
        };
        let list = members(root);
        if list.is_empty() {
            return CheckVerdict::drift("no workspace members parsed from the root manifest");
        }
        let mut stale = Vec::new();
        let mut pinned = 0usize;
        for member in &list {
            let rel = format!("{member}/Cargo.toml");
            let Some(text) = read(root, &rel) else {
                stale.push(format!("{member} (manifest unreadable)"));
                continue;
            };
            let manifest_dir = member.as_str();
            for line in text.lines() {
                let Some(dep) = parse_path_dep(line.trim()) else {
                    continue;
                };
                let target = workspace_relative(manifest_dir, &dep.path);
                let target = target.to_str().unwrap_or("").to_owned();
                // A dep is workspace-internal when it lands on a
                // member's own path — external crates ride their own
                // versions untouched.
                if !list.contains(&target) {
                    continue;
                }
                pinned += 1;
                if dep.version != version {
                    stale.push(format!("{}: {} = {}", member, dep.name, dep.version));
                }
            }
        }
        if stale.is_empty() {
            CheckVerdict::ok(format!("{pinned} member path-dep pins carry {version}"))
        } else {
            CheckVerdict::drift(format!(
                "stale pins against {version}: {} — a member's version-ful path dep stays \
                 in lockstep (the cargo package manifest-verify rule)",
                stale.join(", ")
            ))
        }
    }
}

// ── check 5: the publishing discipline at rc ─────────────────────────

struct PublishingDiscipline;

impl ReleaseCheck for PublishingDiscipline {
    fn name(&self) -> &'static str {
        "publishing-discipline"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let list = members(root);
        if list.is_empty() {
            return CheckVerdict::drift("no workspace members parsed from the root manifest");
        }
        // The git-only set: every member carrying `publish = false` in
        // [package] (the PUBLISHING report's discipline: the pipeline
        // stays git-only while aeolus-core alone publishes).
        let mut git_only = Vec::new();
        let mut publishable = Vec::new();
        for member in &list {
            let rel = format!("{member}/Cargo.toml");
            let Some(text) = read(root, &rel) else {
                continue;
            };
            let gated = section_lines(&text, "[package]").contains(&"publish = false");
            if gated {
                git_only.push(member.clone());
            } else {
                publishable.push(member.clone());
            }
        }
        if publishable.is_empty() {
            return CheckVerdict::drift(
                "the publishable set is empty — a release candidate ships at least one crate",
            );
        }
        // The crates.io-resolution rule the PUBLISHING report records:
        // a publishable crate cannot path-depend on a git-only member
        // (the resolution failure that kept aeolus-macro git-only).
        let mut blockers = Vec::new();
        for member in &publishable {
            let rel = format!("{member}/Cargo.toml");
            let Some(text) = read(root, &rel) else {
                continue;
            };
            for line in text.lines() {
                let Some(dep) = parse_path_dep(line.trim()) else {
                    continue;
                };
                let target = workspace_relative(member, &dep.path);
                let target = target.to_str().unwrap_or("").to_owned();
                if git_only.contains(&target) {
                    blockers.push(format!("{member} -> {}", dep.name));
                }
            }
        }
        if blockers.is_empty() {
            CheckVerdict::ok(format!(
                "{} publishable ({}); {} git-only (publish = false)",
                publishable.len(),
                publishable.join(", "),
                git_only.len()
            ))
        } else {
            CheckVerdict::drift(format!(
                "publishable members path-depend on git-only members: {} — crates.io \
                 resolution fails until the dependency publishes as a set",
                blockers.join(", ")
            ))
        }
    }
}

// ── check 6: the MSRV face ───────────────────────────────────────────

struct MsrvConsistency;

impl ReleaseCheck for MsrvConsistency {
    fn name(&self) -> &'static str {
        "msrv-consistency"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let list = members(root);
        if list.is_empty() {
            return CheckVerdict::drift("no workspace members parsed from the root manifest");
        }
        let mut missing = Vec::new();
        let mut values: Vec<(String, String)> = Vec::new();
        for member in &list {
            let rel = format!("{member}/Cargo.toml");
            let Some(text) = read(root, &rel) else {
                missing.push(member.clone());
                continue;
            };
            match section_lines(&text, "[package]")
                .into_iter()
                .find(|line| line.starts_with("rust-version = "))
                .and_then(quoted_value)
            {
                Some(value) => values.push((member.clone(), value.to_owned())),
                None => missing.push(member.clone()),
            }
        }
        if !missing.is_empty() {
            return CheckVerdict::drift(format!("members without a rust-version pin: {missing:?}"));
        }
        let first = values[0].1.clone();
        let drifted: Vec<String> = values
            .iter()
            .filter(|(_, value)| *value != first)
            .map(|(member, value)| format!("{member} = {value}"))
            .collect();
        if drifted.is_empty() {
            CheckVerdict::ok(format!(
                "{} members pin rust-version {}",
                values.len(),
                first
            ))
        } else {
            CheckVerdict::drift(format!(
                "MSRV drift against {first}: {}",
                drifted.join(", ")
            ))
        }
    }
}

// ── check 7: the CHANGELOG release section ───────────────────────────

struct ChangelogReleaseSection;

impl ReleaseCheck for ChangelogReleaseSection {
    fn name(&self) -> &'static str {
        "changelog-release"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let Some(version) = workspace_version(root) else {
            return CheckVerdict::drift("no workspace version to file against");
        };
        let Some(text) = read(root, "CHANGELOG.md") else {
            return CheckVerdict::drift("CHANGELOG.md is missing");
        };
        let needle = format!("## [{version}]");
        if text.lines().any(|line| line.starts_with(&needle)) {
            CheckVerdict::ok(format!("the {version} release section is filed"))
        } else {
            CheckVerdict::drift(format!(
                "no `## [{version}]` release section — the Unreleased work stays unfiled"
            ))
        }
    }
}

// ── check 8: the README status preamble ──────────────────────────────

struct ReadmeStatus;

impl ReleaseCheck for ReadmeStatus {
    fn name(&self) -> &'static str {
        "readme-status"
    }

    fn verify(&self, root: &Path) -> CheckVerdict {
        let Some(version) = workspace_version(root) else {
            return CheckVerdict::drift("no workspace version to name");
        };
        let Some(text) = read(root, "README.md") else {
            return CheckVerdict::drift("README.md is missing");
        };
        let Some(start) = text.find("## Status & roadmap") else {
            return CheckVerdict::drift("README.md carries no `## Status & roadmap` section");
        };
        let rest = &text[start..];
        // The preamble is the prose between the section heading and the
        // first table row — the status sentence the release rewrites.
        let preamble = rest.split('\n').take_while(|line| !line.starts_with('|'));
        if preamble.clone().any(|line| line.contains(&version)) {
            CheckVerdict::ok(format!("the status preamble names {version}"))
        } else {
            CheckVerdict::drift(format!(
                "the Status & roadmap preamble still names an older state — it must name \
                 {version}"
            ))
        }
    }
}
