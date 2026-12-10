//! The Aeolus V1 compile seam (architecture plan §3.1/§3.2, phase P2):
//! class strings in, cascade-sorted [`Program`]s out — one pure
//! function, no global state.
//!
//! ```text
//! compile(input, &Config)                        -> Result<Compiled, CompileError>
//! compile_theme(input, &TokenTable, &Config)     -> Result<Compiled, CompileError>
//! cn(&[&Compiled, &Compiled, ...])               -> Result<Compiled, CompileError>
//! emit_css(input, &Config)                       -> Result<CssSheet,  CompileError>
//! emit_css_theme(input, &TokenTable, &Config)    -> Result<CssSheet,  CompileError>
//! emit_rust(input, &Config)                      -> Result<RustSheet, CompileError>
//! emit_rust_theme(input, &TokenTable, &Config)   -> Result<RustSheet, CompileError>
//!   ├─ 1. lex      aeolus_syntax::parse_class_string — borrowed
//!   │              candidates with byte spans; per-token failures
//!   │              degrade as TYPED LexFailures, never fail the string
//!   ├─ 2. fold     the variant stack → the single dominant Cond
//!   │              (the flat-IR model, cond.rs); the CSS arm renders
//!   │              the segments' conjunctive selectors instead
//!   ├─ 3. read     aeolus_data::registry::lookup_detailed — the typed
//!   │              registry read side (unknown root vs rejected shape)
//!   ├─ 4. lower    row + suffix → longhand Decl fan-outs (the value
//!   │              pass); with a TokenTable, colour tokens and the
//!   │              /opacity modifier lower through the theme pass —
//!   │              without one they are typed boundaries, not truncations.
//!   │              The CSS arm renders the SAME resolution into text
//!   │              (the row tables' own CSS strings, the theme tiers)
//!   └─ 5. assemble stable specificity sort → Layer masks derived →
//!                  interned as the IR's documented dynamic form
//!                  (the CSS arm: rules + at-rule grouping instead)
//! ```
//!
//! Everything a class does NOT lower to comes back in
//! [`Compiled::diagnostics`] / [`CssSheet::diagnostics`] / [`RustSheet::diagnostics`]
//! with a byte
//! span, a stable code and a help text — the no-silent-failures rule
//! (CONTRIBUTING §2) applied to the pipeline: importance, arbitrary
//! values, untyped variants, and (only where no theme pass is supplied)
//! colour tokens and modifiers are typed boundaries, never dropped
//! classes. The two walks share the lexer channel, the variant refusal
//! set, the registry read side and the value pass's boundary set —
//! `tests/css.rs` pins their diagnostics EQUAL over a battery.
//!
//! What this slice deliberately is NOT (each is a remaining P2/P3
//! slice, and the seams say so in their rustdocs): the xtask generator
//! story. The has-/data-/aria- variant folding landed 2026-11 (the
//! attribute-probe families fold onto the typed `Cond` surface — see
//! the `variant` module's docs and `tests/attr_variants.rs`). What LANDED here beside the theme
//! half, the
//! IR-level [`cn()`] merge (plan §3.2's "hosts the `cn()` engine at IR
//! level" — same-condition layers merge by `Cond` equality,
//! declarations concatenate and the per-longhand LAST occurrence wins,
//! so the overlap the merge removes is exactly
//! [`aeolus_ir::Program::base_conflicts`]'s bits on the raw cascade)
//! and the TARGET half's CSS arm — [`emit_css`]/[`emit_css_theme`]
//! render the plan §3.1 emit (d) form in-pipeline (the [`Target`] docs
//! carry the why: the IR's row-relative `Kw` slot cannot recover the
//! row's CSS text, so the emit renders where the rows still talk) — is
//! the CUSTOM-AUTHORING seam (plan §5.4's `@utility`/`@custom-variant`
//! surface): [`Customs`] register custom utilities (fixed literals,
//! the functional `integer`/`number`/`percentage`/`spacing` forms and
//! the theme-token `--value(color)` form) and custom variant aliases,
//! and [`compile_with`]/[`compile_theme_with`]/[`emit_css_with`]/
//! [`emit_css_theme_with`] lower and render them through the SAME
//! typed read side, value pass, diagnostics and emit paths as the
//! built-in surface (the `custom` module's docs carry the design) —
//! and the custom seam's CSS-FILE form ([`customs_from_css`], plan
//! §5.4's "same file as web" line): the `@custom-variant` statements
//! and the `@utility` bodies a theme CSS carries register onto the
//! SAME `Customs` surface, the `@apply` composite bodies compiling at
//! registration (the applied [`CustomValue::Applied`] form, keyword
//! texts riding the registration) and the functional star bodies
//! riding the SAME `CustomForm` grammar — and the DYN-CACHE seam:
//! [`DynCache`] is the content-keyed, bounded,
//! thread-safe cache over this pipeline (the leak-pool dedupe the
//! storage note below promises), with the storage swappable through
//! [`DynStore`] and the built-in [`TwoGenStore`] — and the
//! INTERPRETER arm (plan §3.1 emit (c), the "interp" half the
//! [`Target`] enum named but never armed): [`interp`]/[`interp_theme`]
//! resolve a compiled [`Program`] to its EFFECTIVE declarations under
//! one probe [`Env`] — the per-longhand cascade the IR's specificity
//! sort encodes, theme dynamism through the [`TokenSource`] seam (the
//! built-in [`TokenTable`] answers with the T2 tier's one-load-one-
//! multiply; a host source wires in through the same two questions),
//! and the honest exclusions reported as typed notes
//! ([`InterpNote`]) — the runtime half the §3.2 table's
//! "interpreter otherwise" migration line needs; and the STATIC-DATA
//! arm (plan §3.1 emit (b)): [`emit_static`] freezes a compiled
//! [`Program`] into the IR's OWN static form — one compilable,
//! byte-stable `static` item over `Layer::new` constructors, the
//! artifact the plan §3.3 "the static form is a `static` item"
//! story ships — and the ARBITRARY-VALUE UNIT GRAMMAR (the value
//! pass's last named P2 slice): the bracket/paren groups the registry
//! rows always accepted now LOWER — px/rem/%/deg units into the IR's
//! own slots, colours through the audited [`aeolus_core::Color`]
//! parser, `/opacity` through the audited premultiplied bake,
//! `var()`/`(--var)` references through the theme pass's token path,
//! the `length:`/`percentage:`/`number:`/`color:` hints constraining
//! the parse — and every value the IR cannot carry (multi-token
//! composites, the arbitrary-property form, keyword values on the
//! row-relative `Val::Kw` slots) refuses TYPED, with the sibling-row
//! class gate keeping the diagnostics quiet where another row of the
//! root takes the class (`text-[13px]` is the font-size row's alone;
//! `text-[#0f0f0f]` the colour row's). The `arbitrary` module's docs
//! carry the grammar and the boundary set; `tests/arbitrary.rs` pins
//! the contracts — and the RUST-TOKENS arm (plan §3.1 emit (a), the
//! LAST arm of the [`Target`] surface):
//! [`emit_rust`]/[`emit_rust_theme`] render one
//! [`Layer::new`](aeolus_ir::Layer::new) expression per lowered class,
//! the keyword slots resolved to their ROW text and the token slots to
//! their TABLE names — the two annotations a bare `Program` cannot
//! recover (the in-pipeline emit renders where the rows still talk,
//! the CSS arm's stated rationale), the sheet assembling into the
//! compilable static item the static-data arm names. The `rust`
//! module's docs carry the design; `tests/rust_tokens.rs` pins the
//! contracts.
//!
//! The PROJECT-BUILD seam (plan §2's approach C — "whole-project scan +
//! one generated artifact, dedupe globally" — and the P6 row's `cargo
//! aeolus build`) landed 2026-11: the `scan` module walks source files
//! (the [`ClassSource`] extraction seam, the built-in
//! [`RustStrings`] quoted-literal walk — ONE
//! implementation now shared with the CLI's `check` linter, the
//! keyword-alignment precedent) and [`build`]/[`build_with`] assemble
//! the whole-project artifact: every candidate compiles ONCE (the
//! global dedupe), the rules render in the registry's canonical
//! progression (the sort seam's own keys decide the order — the
//! cascade reads rule order), a supplied `TokenTable` renders the
//! self-contained `:root`/`.dark` vars block the rules'
//! `var(--color-…)` references resolve against, and every diagnostic
//! reports at EVERY location that names the offending string (the
//! dedupe must not hide where a miss lives). The artifact is
//! differential with the per-string CSS sheets — byte-equal rules,
//! only the global walk added. The CLI's `aeolus build` command is
//! the disk-walking form (the recursive walk, the `--theme`/`--out`/
//! `--fail-on`/`--json` flags); `examples/project_build.rs` walks the
//! seam in memory.
//!
//! Storage note: [`Program`] holds `&'static` slices, so each compile
//! call interns its program into the leak pool the IR documents as the
//! dynamic form's storage ("one interned `Box<[Decl]>` shared by
//! reference"). P2's `DynCache` keeps the pool's growth rate bounded:
//! [`DynCache::compile`] is the content-keyed, bounded, thread-safe
//! cache over the same pipeline — a hit hands back the SAME interned
//! slices the miss pooled (pointer-identical, the tests pin the
//! addresses), so a repeated class string pools exactly once while the
//! cache holds it (see the `dyn_cache` module's docs; the built-in
//! [`TwoGenStore`] is the v0.x `PlanCache`'s two-generation boundedness
//! story, and the storage is a SEAM — [`DynStore`]). The cache's
//! observability face is a SEAM too: a host-supplied [`DynObserver`]
//! (built-in [`CacheStats`], default [`NoObserver`]) sees every
//! hit/miss/store decision beside the counters and the opt-in
//! `tracing` events.
//!
//! The registry semantics are pinned at compile time: the crate refuses
//! to build against a `REGISTRY_VERSION` other than the one its
//! lowering was audited against.
//!
//! The IR-LEVEL OVERLAY seam (plan §3.6's surface (2) note — "User
//! overrides go through `cn!` which resolves at compile time when
//! static, or by `Program::overlay` (mask + copy) when not" — the
//! non-compile-time composition path) landed 2026-11:
//! [`overlay`] composes two programs rightmost-wins per longhand
//! (same-condition layers fold by `Cond` equality, the result
//! conflict-free and specificity-sorted), the ONE implementation
//! [`cn`] delegate-folds through (the keyword-alignment precedent:
//! the merge keeps its diagnostic channel and its N-ary fold, the
//! algebra is the seam's own), and [`Compiled::overlay`] is the
//! ergonomic half. The sketch's "mask + copy" landed as the
//! Prop-discriminant sort + last-wins (the discriminant IS the
//! cascade order); the masks still answer the conflict-freedom
//! contract (`base_conflicts()` empty, test-pinned). The dynamic
//! use case the seam exists for — a `tw!`-frozen static program under
//! a runtime-compiled override — is the `program_overlay` example's
//! story.

mod arbitrary;
mod css;
mod custom;
mod customs_css;
mod dyn_cache;
mod interp;
mod lower;
mod metamorphic;
mod plan;
mod rust;
mod scan;
mod sort;
mod statics;
mod style_walk;
mod suggest;
pub mod variant;
// The string-level conflict merge (the audited `tw_merge` table) — the
// composition granularity the runtime handle freezes its programs at;
// the static macro's merged arms read it through this re-export (the
// no-manifest-add discipline the rt re-exports keep).
pub use aeolus_core::cn as cn_string;
mod walk_observer;

use std::fmt;
use std::sync::Arc;

use aeolus_data::LookupError;
use aeolus_data::registry::lookup_detailed;
use aeolus_ir::{Cond, Decl, Layer, Program, Prop};
use aeolus_syntax::Candidate;
use aeolus_syntax::LexErrorKind;
use aeolus_syntax::parse_class_string;
use aeolus_theme::TokenTable;

pub use css::{
    CssAt, CssRule, CssSheet, emit_css, emit_css_theme, emit_css_theme_with, emit_css_with,
};
pub use custom::{
    AppliedBody, ClassifyVariant, CustomForm, CustomUtility, CustomValue, CustomVariant, Customs,
};
pub use customs_css::{CustomCssError, customs_from_css};
pub use dyn_cache::{
    CacheSnapshot, CacheStats, CachedCompiled, DEFAULT_DYN_CACHE_CAP, DynCache, DynIdentity,
    DynObserver, DynStore, EvictReason, NoObserver, TwoGenStore, session_key,
};
pub use interp::{
    AttrBit, AttrKind, AttrProbe, AttrState, ContainerBound, ContainerProbe, ContainerState,
    DescendantFact, DescendantKind, DescendantProbe, DescendantState, Env, InterpError, InterpNote,
    Interped, PseudoTarget, StructFacts, StructProbe, SupportsProbe, SupportsState, TokenSource,
    interp, interp_containers, interp_containers_descendants,
    interp_containers_descendants_supports, interp_containers_struct,
    interp_containers_struct_descendants, interp_containers_struct_descendants_supports,
    interp_containers_struct_supports, interp_containers_supports, interp_descendants,
    interp_descendants_supports, interp_probes, interp_probes_containers,
    interp_probes_containers_descendants, interp_probes_containers_descendants_supports,
    interp_probes_containers_struct, interp_probes_containers_struct_descendants,
    interp_probes_containers_struct_descendants_supports, interp_probes_containers_struct_supports,
    interp_probes_containers_supports, interp_probes_descendants,
    interp_probes_descendants_supports, interp_probes_struct, interp_probes_struct_descendants,
    interp_probes_struct_descendants_supports, interp_probes_struct_supports,
    interp_probes_supports, interp_pseudo, interp_pseudo_theme, interp_struct,
    interp_struct_descendants, interp_struct_descendants_supports, interp_struct_supports,
    interp_supports, interp_theme, interp_theme_containers, interp_theme_containers_descendants,
    interp_theme_containers_descendants_supports, interp_theme_containers_struct,
    interp_theme_containers_struct_descendants,
    interp_theme_containers_struct_descendants_supports, interp_theme_containers_struct_supports,
    interp_theme_containers_supports, interp_theme_descendants, interp_theme_descendants_supports,
    interp_theme_probes, interp_theme_probes_containers,
    interp_theme_probes_containers_descendants,
    interp_theme_probes_containers_descendants_supports, interp_theme_probes_containers_struct,
    interp_theme_probes_containers_struct_descendants,
    interp_theme_probes_containers_struct_descendants_supports,
    interp_theme_probes_containers_struct_supports, interp_theme_probes_containers_supports,
    interp_theme_probes_descendants, interp_theme_probes_descendants_supports,
    interp_theme_probes_struct, interp_theme_probes_struct_descendants,
    interp_theme_probes_struct_descendants_supports, interp_theme_probes_struct_supports,
    interp_theme_probes_supports, interp_theme_struct, interp_theme_struct_descendants,
    interp_theme_struct_descendants_supports, interp_theme_struct_supports, interp_theme_supports,
    structural_fires,
};
pub use walk_observer::{CandidateOutcome, NoWalkObserver, WalkObserver, WalkSnapshot, WalkStats};

pub use metamorphic::{
    MetamorphicMismatch, MetamorphicNote, MetamorphicReport, SituationReport, metamorphic_check,
    metamorphic_check_theme, metamorphic_check_theme_with, metamorphic_check_with,
};
pub use plan::{
    PlanNote, PlanNoteKind, PlanSheet, emit_plan, emit_plan_theme, emit_plan_theme_with,
    emit_plan_with, linear_gradient_angle,
};
pub use rust::{
    RustFragment, RustSheet, emit_rust, emit_rust_theme, emit_rust_theme_with, emit_rust_with,
};
pub use scan::{
    BuildArtifact, BuildDiagnostic, ClassSource, Located, RustStrings, ScanHit, Scanned,
    SourceFile, ThemeVar, build, build_with, scan, scan_rust_strings,
};
pub use sort::{SortKey, Sorted, SortedClass, sort, sort_with};
pub use statics::emit_static;
pub use style_walk::{
    StyleWalk, program_style, program_style_containers, program_style_descendants,
    program_style_probes_containers_struct_descendants_supports, program_style_pseudo,
    program_style_pseudo_theme, program_style_struct, program_style_supports, program_style_with,
};
// The "did you mean" seam (the P5 row's tooling-parity half): the
// audited tables as suggestion sources — the trait the host folds its
// own names through, the diagnostic-keyed composition the linter and
// the editor render.
pub use suggest::{
    CustomSpellings, RegistrySpellings, SUGGESTION_DISTANCE_CAP, SUGGESTION_LIMIT, Suggestion,
    SuggestionSource, SuggestionSurface, SurfaceSpelling, TokenSpellings, VariantSpellings,
    suggest_for, suggest_over,
};
// The editor half's audited sources: the closed variant spelling set
// the completion suggests and the colour-group gate that decides which
// roots complete theme-token spellings — one source of truth with the
// compile walk, so a suggested class is always a lowered class.
pub use arbitrary::COLOUR_GROUPS;
pub use variant::{KNOWN_VARIANTS, supports_condition};

// The lowering audits the rows' meaning; a registry semantics bump must
// re-audit it. Byte-wise const compare — `&str` equality is not a const
// trait, so the pin walks the bytes in the assert's own const block
// (const-safe on the MSRV; a named helper here used to read as
// never-called — the anonymous const is the pin's only consumer — so
// the walk lives inside it).
const _: () = assert!(
    {
        let v = aeolus_data::REGISTRY_VERSION.as_bytes();
        v.len() == 1 && v[0] == b'1'
    },
    "aeolus-compile pins the registry semantics at REGISTRY_VERSION \"1\"; \
     re-audit the value pass before bumping the registry"
);

/// The emit half of the plan §3.2 compile signature
/// (`compile(&str, &ThemeSource, &Target) -> Result<Program, Diagnostics>`):
/// what ARTIFACT the pipeline's emit stage produces from the program.
/// All FIVE of the plan §3.1 diagram's emit forms are armed —
/// [`Target::Css`] (slice 4, rendered by [`emit_css`]/[`emit_css_theme`]),
/// [`Target::Rust`] (the Rust-tokens arm, [`emit_rust`]/[`emit_rust_theme`]),
/// [`Target::Interp`] (the interpreter, [`interp`]/[`interp_theme`]),
/// [`Target::Static`] (the static-data form, [`emit_static`]) and
/// [`Target::Plan`] (the v0.x plan bridge, [`emit_plan`]/[`emit_plan_theme`]
/// — the §7 migration seam the backends' `StylePlan` consumers ride). The
/// backend METHOD calls the Rust-tokens arm's end form implies are the
/// P3 codegen crate's surface — the arm renders the IR's own token
/// shape, annotated where only the pipeline can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// The CSS text form (plan §3.1 emit (d)): a rendered stylesheet per
    /// class string — [`emit_css`]/[`emit_css_theme`] are this arm's
    /// entry points.
    Css,
    /// The Rust-tokens form (plan §3.1 emit (a)): one embeddable
    /// [`Layer::new`](aeolus_ir::Layer::new) expression per lowered
    /// class, the keyword/token slots annotated with the names only the
    /// pipeline can see — [`emit_rust`]/[`emit_rust_theme`] are this
    /// arm's entry points.
    Rust,
    /// The resolved-declaration form (plan §3.1 emit (c)): the program's
    /// EFFECTIVE declarations under one probe situation and one token
    /// source — [`interp`]/[`interp_theme`] are this arm's entry points.
    Interp,
    /// The static-data form (plan §3.1 emit (b)): the program as the
    /// IR's own `static` item, byte-stable, compilable anywhere
    /// `aeolus-ir` is a dependency — [`emit_static`] is this arm's
    /// entry point.
    Static,
    /// The v0.x plan bridge (architecture plan §7's migration seam):
    /// the compiled artifact lowered into the `StylePlan` the five
    /// backend crates already consume — [`emit_plan`]/[`emit_plan_theme`]
    /// are this arm's entry points, the boundary set riding the typed
    /// [`PlanNote`]s.
    Plan,
}

/// How spacing multiples bake (plan §3.3's `spacing = "tailwind" | "px"`
/// config knob).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    /// `1 unit = 0.25rem`, the v4 default: values emit as
    /// [`aeolus_ir::Val::Rem`] and honour the window's rem size.
    Tailwind,
    /// gpui-rsx compat: the rem value bakes against [`Config::rem_px`]
    /// and emits as [`aeolus_ir::Val::Px`].
    Px,
}

/// The compile-time configuration (plan §3.3/§9: the spacing knob and
/// the per-backend rem size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// The spacing-multiple strategy ([`Spacing::Tailwind`] by default).
    pub spacing: Spacing,
    /// The rem size the [`Spacing::Px`] strategy bakes with (16 by
    /// default, plan §9's per-backend constant).
    pub rem_px: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            spacing: Spacing::Tailwind,
            rem_px: 16.0,
        }
    }
}

/// The compile result: the interned program plus the honest per-class
/// reports. Only an empty class string hard-fails; everything else
/// degrades per class, never per string.
#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    /// The cascade-sorted program (layer 0 the base rule, conditional
    /// layers ascending by specificity), interned as the IR's
    /// documented dynamic form.
    pub program: Program,
    /// One entry per class that did NOT lower, in source order.
    pub diagnostics: Vec<Diagnostic>,
}

impl Compiled {
    /// Resolve this compile's program to its effective declarations
    /// under one probe situation — the interpreter arm's ergonomic half
    /// ([`interp`] on [`Compiled::program`]; the theme-LESS boundary:
    /// token values refuse typed, [`interp_theme`] carries the source).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no source rides along.
    pub fn interp(&self, env: &Env) -> Result<Interped, InterpError> {
        interp(&self.program, env)
    }

    /// Resolve this compile's program to its effective declarations
    /// under one probe situation and one [`TokenSource`] — the themed
    /// half (the built-in [`TokenTable`] answers with concrete colours;
    /// a host source wires in through the seam).
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme`]).
    pub fn interp_theme(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
    ) -> Result<Interped, InterpError> {
        interp_theme(&self.program, tokens, env)
    }

    /// Resolve this compile's program to its effective declarations
    /// under one probe situation and one [`AttrProbe`] — the
    /// attribute-probe half ([`interp_probes`] on
    /// [`Compiled::program`]): the element-own `data-*`/`aria-*`
    /// layers ask the source (the built-in [`AttrState`] carries the
    /// element's typed attribute bits, plan §3.5); a source-answered
    /// miss is CSS-quiet, and the descendant probes are NOT this
    /// method's questions — they ask the descendant half
    /// ([`Compiled::interp_descendants`]) under their own
    /// [`InterpNote::DescendantUnqueried`] note.
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes(&self.program, env, probes)
    }

    /// The themed form of [`Compiled::interp_probes`]: one
    /// [`TokenSource`] for the theme forms, one [`AttrProbe`] for the
    /// attribute probes — both seams ride one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes`]).
    pub fn interp_theme_probes(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes(&self.program, tokens, env, probes)
    }

    /// Resolve this compile's program to its effective declarations
    /// under one probe situation and one [`ContainerProbe`] — the
    /// named-container half ([`interp_containers`] on
    /// [`Compiled::program`]): the NAMED container queries ask the
    /// source (the built-in [`ContainerState`] carries the named
    /// containers' widths; a host wires its own). A source-answered
    /// miss is CSS-quiet; the unnamed forms keep answering from
    /// [`Env::container_rem`].
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers(&self.program, env, containers)
    }

    /// The themed form of [`Compiled::interp_containers`]: one
    /// [`TokenSource`] for the theme forms, one [`ContainerProbe`] for
    /// the named container queries — both seams ride one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_containers`]).
    pub fn interp_theme_containers(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers(&self.program, tokens, env, containers)
    }

    /// The probe-composed form: one [`AttrProbe`] for the attribute
    /// probes, one [`ContainerProbe`] for the named container queries —
    /// the full themeless walk ([`interp_probes_containers`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers(&self.program, env, probes, containers)
    }

    /// The FULL form: one [`TokenSource`], one [`AttrProbe`], one
    /// [`ContainerProbe`] — every seam the walk consults rides one call
    /// ([`interp_theme_probes_containers`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_containers`]).
    pub fn interp_theme_probes_containers(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers(&self.program, tokens, env, probes, containers)
    }

    /// The structural half ([`interp_struct`] on [`Compiled::program`]):
    /// the DOM-position layers ask the source (the built-in
    /// [`StructFacts`] carries the element's facts; a host wires its
    /// own). The facts decide the positional tests; an unknown field
    /// quietly misses; the sourceless forms report
    /// [`InterpNote::StructuralUnqueried`].
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_struct(
        &self,
        env: &Env,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_struct(&self.program, env, structs)
    }

    /// The themed form of [`Compiled::interp_struct`]: one
    /// [`TokenSource`] for the theme forms, one [`StructProbe`] for the
    /// structural layers.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_struct`]).
    pub fn interp_theme_struct(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_struct(&self.program, tokens, env, structs)
    }

    /// The probe-composed structural form: one [`AttrProbe`] for the
    /// attribute probes, one [`StructProbe`] for the structural layers
    /// ([`interp_probes_struct`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_struct(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_struct(&self.program, env, probes, structs)
    }

    /// The themed form of [`Compiled::interp_probes_struct`]: one
    /// [`TokenSource`], one [`AttrProbe`], one [`StructProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_struct`]).
    pub fn interp_theme_probes_struct(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_struct(&self.program, tokens, env, probes, structs)
    }

    /// The container-composed structural form: one [`ContainerProbe`],
    /// one [`StructProbe`] ([`interp_containers_struct`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_struct(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_struct(&self.program, env, containers, structs)
    }

    /// The themed form of [`Compiled::interp_containers_struct`]: one
    /// [`TokenSource`], one [`ContainerProbe`], one [`StructProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_containers_struct`]).
    pub fn interp_theme_containers_struct(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_struct(&self.program, tokens, env, containers, structs)
    }

    /// The probe-and-container-composed structural form: one
    /// [`AttrProbe`], one [`ContainerProbe`], one [`StructProbe`]
    /// ([`interp_probes_containers_struct`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_struct(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_struct(&self.program, env, probes, containers, structs)
    }

    /// The FULL walk: one [`TokenSource`], one [`AttrProbe`], one
    /// [`ContainerProbe`], one [`StructProbe`] — every seam the walk
    /// consults rides one call
    /// ([`interp_theme_probes_containers_struct`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_containers_struct`]).
    pub fn interp_theme_probes_containers_struct(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_struct(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            structs,
        )
    }

    /// Resolve this compile's program to its effective declarations
    /// under one probe situation and one [`DescendantProbe`] — the
    /// descendant half ([`interp_descendants`] on [`Compiled::program`]):
    /// the `has-*`/`group-has-*`/`peer-has-*` layers ask the source
    /// (the built-in [`DescendantState`] carries the subtree facts; a
    /// host wires its own). A source-answered NO is CSS-quiet; the
    /// sourceless forms report
    /// [`InterpNote::DescendantUnqueried`].
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_descendants(
        &self,
        env: &Env,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_descendants(&self.program, env, descendants)
    }

    /// The themed form of [`Compiled::interp_descendants`]: one
    /// [`TokenSource`] for the theme forms, one [`DescendantProbe`]
    /// for the `has-*` family — both seams ride one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_descendants`]).
    pub fn interp_theme_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_descendants(&self.program, tokens, env, descendants)
    }

    /// The probe-composed descendant form: one [`AttrProbe`] for the
    /// element-own attribute probes, one [`DescendantProbe`] for the
    /// `has-*` family ([`interp_probes_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_descendants(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_descendants(&self.program, env, probes, descendants)
    }

    /// The themed form of [`Compiled::interp_probes_descendants`]: one
    /// [`TokenSource`], one [`AttrProbe`], one [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_descendants`]).
    pub fn interp_theme_probes_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_descendants(&self.program, tokens, env, probes, descendants)
    }

    /// The container-composed descendant form: one [`ContainerProbe`]
    /// for the named container queries, one [`DescendantProbe`] for
    /// the `has-*` family ([`interp_containers_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_descendants(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_descendants(&self.program, env, containers, descendants)
    }

    /// The themed form of [`Compiled::interp_containers_descendants`]:
    /// one [`TokenSource`], one [`ContainerProbe`], one
    /// [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_containers_descendants`]).
    pub fn interp_theme_containers_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_descendants(&self.program, tokens, env, containers, descendants)
    }

    /// The structural-composed descendant form: one [`StructProbe`]
    /// for the DOM-position layers, one [`DescendantProbe`] for the
    /// `has-*` family ([`interp_struct_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_struct_descendants(
        &self,
        env: &Env,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_struct_descendants(&self.program, env, structs, descendants)
    }

    /// The themed form of [`Compiled::interp_struct_descendants`]: one
    /// [`TokenSource`], one [`StructProbe`], one [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_struct_descendants`]).
    pub fn interp_theme_struct_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_struct_descendants(&self.program, tokens, env, structs, descendants)
    }

    /// The triple-composed descendant form: one [`AttrProbe`], one
    /// [`ContainerProbe`], one [`DescendantProbe`]
    /// ([`interp_probes_containers_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_descendants(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_descendants(&self.program, env, probes, containers, descendants)
    }

    /// The themed form of
    /// [`Compiled::interp_probes_containers_descendants`]: one
    /// [`TokenSource`], one [`AttrProbe`], one [`ContainerProbe`], one
    /// [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_containers_descendants`]).
    pub fn interp_theme_probes_containers_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_descendants(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            descendants,
        )
    }

    /// The triple-composed descendant form: one [`AttrProbe`], one
    /// [`StructProbe`], one [`DescendantProbe`]
    /// ([`interp_probes_struct_descendants`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_struct_descendants(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_struct_descendants(&self.program, env, probes, structs, descendants)
    }

    /// The themed form of
    /// [`Compiled::interp_probes_struct_descendants`]: one
    /// [`TokenSource`], one [`AttrProbe`], one [`StructProbe`], one
    /// [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_struct_descendants`]).
    pub fn interp_theme_probes_struct_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_struct_descendants(
            &self.program,
            tokens,
            env,
            probes,
            structs,
            descendants,
        )
    }

    /// The triple-composed descendant form: one [`ContainerProbe`],
    /// one [`StructProbe`], one [`DescendantProbe`]
    /// ([`interp_containers_struct_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_struct_descendants(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_struct_descendants(&self.program, env, containers, structs, descendants)
    }

    /// The themed form of
    /// [`Compiled::interp_containers_struct_descendants`]: one
    /// [`TokenSource`], one [`ContainerProbe`], one [`StructProbe`],
    /// one [`DescendantProbe`].
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_containers_struct_descendants`]).
    pub fn interp_theme_containers_struct_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_struct_descendants(
            &self.program,
            tokens,
            env,
            containers,
            structs,
            descendants,
        )
    }

    /// The FULL descendant walk: one [`AttrProbe`], one
    /// [`ContainerProbe`], one [`StructProbe`], one [`DescendantProbe`]
    /// — every themeless seam the walk consults rides one call
    /// ([`interp_probes_containers_struct_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_struct_descendants(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_struct_descendants(
            &self.program,
            env,
            probes,
            containers,
            structs,
            descendants,
        )
    }

    /// The FULL themed walk: one [`TokenSource`], one [`AttrProbe`],
    /// one [`ContainerProbe`], one [`StructProbe`], one
    /// [`DescendantProbe`] — every seam the walk consults rides one
    /// call ([`interp_theme_probes_containers_struct_descendants`] on
    /// [`Compiled::program`]).
    ///
    /// # Errors
    /// The source's own typed failures (see
    /// [`interp_theme_probes_containers_struct_descendants`]).
    pub fn interp_theme_probes_containers_struct_descendants(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_struct_descendants(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            structs,
            descendants,
        )
    }

    /// Resolve this compile's program to its effective declarations
    /// under one probe situation and one [`SupportsProbe`] — the
    /// supports half ([`interp_supports`] on [`Compiled::program`]):
    /// the `supports-[…]` layers ask the source (the built-in
    /// [`SupportsState`] carries the render target's capability facts;
    /// a host wires its own). A source-answered NO is CSS-quiet; the
    /// sourceless forms report
    /// [`InterpNote::SupportsUnqueried`].
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_supports(
        &self,
        env: &Env,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_supports(&self.program, env, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_supports(&self.program, env, probes, supports)
    }
    /// The composed supports form (one [`ContainerProbe`], one [`SupportsProbe`])
    /// ([`interp_containers_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_supports(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_supports(&self.program, env, containers, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`ContainerProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_containers_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_supports(&self.program, env, probes, containers, supports)
    }
    /// The composed supports form (one [`StructProbe`], one [`SupportsProbe`])
    /// ([`interp_struct_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_struct_supports(
        &self,
        env: &Env,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_struct_supports(&self.program, env, structs, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`StructProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_struct_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_struct_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_struct_supports(&self.program, env, probes, structs, supports)
    }
    /// The composed supports form (one [`ContainerProbe`], one [`StructProbe`], one [`SupportsProbe`])
    /// ([`interp_containers_struct_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_struct_supports(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_struct_supports(&self.program, env, containers, structs, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`ContainerProbe`], one [`StructProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_containers_struct_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_struct_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_struct_supports(
            &self.program,
            env,
            probes,
            containers,
            structs,
            supports,
        )
    }
    /// The composed supports form (one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_descendants_supports(
        &self,
        env: &Env,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_descendants_supports(&self.program, env, descendants, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_descendants_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_descendants_supports(&self.program, env, probes, descendants, supports)
    }
    /// The composed supports form (one [`ContainerProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_containers_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_descendants_supports(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_descendants_supports(
            &self.program,
            env,
            containers,
            descendants,
            supports,
        )
    }
    /// The composed supports form (one [`AttrProbe`], one [`ContainerProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_containers_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_descendants_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_descendants_supports(
            &self.program,
            env,
            probes,
            containers,
            descendants,
            supports,
        )
    }
    /// The composed supports form (one [`StructProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_struct_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_struct_descendants_supports(
        &self,
        env: &Env,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_struct_descendants_supports(&self.program, env, structs, descendants, supports)
    }
    /// The composed supports form (one [`AttrProbe`], one [`StructProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_probes_struct_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_struct_descendants_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_struct_descendants_supports(
            &self.program,
            env,
            probes,
            structs,
            descendants,
            supports,
        )
    }
    /// The composed supports form (one [`ContainerProbe`], one [`StructProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// ([`interp_containers_struct_descendants_supports`] on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_containers_struct_descendants_supports(
        &self,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_containers_struct_descendants_supports(
            &self.program,
            env,
            containers,
            structs,
            descendants,
            supports,
        )
    }
    /// The composed supports form (one [`AttrProbe`], one [`ContainerProbe`], one [`StructProbe`], one [`DescendantProbe`], one [`SupportsProbe`])
    /// (`interp_probes_containers_struct_descendants_supports` on [`Compiled::program`]).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_probes_containers_struct_descendants_supports(
        &self,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_probes_containers_struct_descendants_supports(
            &self.program,
            env,
            probes,
            containers,
            structs,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_supports`]: one
    /// [`TokenSource`] for the theme forms, one [`SupportsProbe`]
    /// for the `supports-[…]` family — both seams ride one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_supports`]).
    pub fn interp_theme_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_supports(&self.program, tokens, env, supports)
    }
    /// The themed form of [`Compiled::interp_probes_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes`]).
    pub fn interp_theme_probes_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_supports(&self.program, tokens, env, probes, supports)
    }
    /// The themed form of [`Compiled::interp_containers_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_containers`]).
    pub fn interp_theme_containers_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_supports(&self.program, tokens, env, containers, supports)
    }
    /// The themed form of [`Compiled::interp_probes_containers_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_containers`]).
    pub fn interp_theme_probes_containers_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_supports(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_struct_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_struct`]).
    pub fn interp_theme_struct_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_struct_supports(&self.program, tokens, env, structs, supports)
    }
    /// The themed form of [`Compiled::interp_probes_struct_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_struct`]).
    pub fn interp_theme_probes_struct_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_struct_supports(&self.program, tokens, env, probes, structs, supports)
    }
    /// The themed form of [`Compiled::interp_containers_struct_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_containers_struct`]).
    pub fn interp_theme_containers_struct_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_struct_supports(
            &self.program,
            tokens,
            env,
            containers,
            structs,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_probes_containers_struct_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_containers_struct`]).
    pub fn interp_theme_probes_containers_struct_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_struct_supports(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            structs,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_descendants`]).
    pub fn interp_theme_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_descendants_supports(&self.program, tokens, env, descendants, supports)
    }
    /// The themed form of [`Compiled::interp_probes_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_descendants`]).
    pub fn interp_theme_probes_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_descendants_supports(
            &self.program,
            tokens,
            env,
            probes,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_containers_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_containers_descendants`]).
    pub fn interp_theme_containers_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_descendants_supports(
            &self.program,
            tokens,
            env,
            containers,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_probes_containers_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_containers_descendants`]).
    pub fn interp_theme_probes_containers_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_descendants_supports(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_struct_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_struct_descendants`]).
    pub fn interp_theme_struct_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_struct_descendants_supports(
            &self.program,
            tokens,
            env,
            structs,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_probes_struct_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_struct_descendants`]).
    pub fn interp_theme_probes_struct_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_struct_descendants_supports(
            &self.program,
            tokens,
            env,
            probes,
            structs,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_containers_struct_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_containers_struct_descendants`]).
    pub fn interp_theme_containers_struct_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_containers_struct_descendants_supports(
            &self.program,
            tokens,
            env,
            containers,
            structs,
            descendants,
            supports,
        )
    }
    /// The themed form of [`Compiled::interp_probes_containers_struct_descendants_supports`]:
    /// one [`TokenSource`] for the theme forms, the composed seams
    /// beside it — every seam rides one walk.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_theme_probes_containers_struct_descendants`]).
    pub fn interp_theme_probes_containers_struct_descendants_supports(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        probes: &impl AttrProbe,
        containers: &impl ContainerProbe,
        structs: &impl StructProbe,
        descendants: &impl DescendantProbe,
        supports: &impl SupportsProbe,
    ) -> Result<Interped, InterpError> {
        interp_theme_probes_containers_struct_descendants_supports(
            &self.program,
            tokens,
            env,
            probes,
            containers,
            structs,
            descendants,
            supports,
        )
    }

    /// Resolve this compile's program's PSEUDO-ELEMENT cascade for one
    /// [`PseudoTarget`] — the render-target arm ([`interp_pseudo`] on
    /// [`Compiled::program`]): only the layers carrying the target's
    /// condition participate; the element's own layers are a different
    /// target (the element walk's [`InterpNote::PseudoElement`] note
    /// reports them on ITS side).
    ///
    /// # Errors
    /// [`InterpError::ThemeRequired`] when a declaration's value is a
    /// theme form and no token source rides along.
    pub fn interp_pseudo(&self, target: PseudoTarget) -> Result<Interped, InterpError> {
        interp_pseudo(&self.program, target)
    }

    /// The themed form of [`Compiled::interp_pseudo`]: one
    /// [`TokenSource`] resolves the theme forms in the pseudo cascade.
    ///
    /// # Errors
    /// The source's own typed failures (see [`interp_pseudo_theme`]).
    pub fn interp_pseudo_theme(
        &self,
        tokens: &impl TokenSource,
        env: &Env,
        target: PseudoTarget,
    ) -> Result<Interped, InterpError> {
        interp_pseudo_theme(&self.program, tokens, env, target)
    }

    /// Emit this compile's program as the IR's static form — the
    /// static-data arm's ergonomic half ([`emit_static`] on
    /// [`Compiled::program`]): one compilable, byte-stable `static`
    /// item.
    pub fn emit_static(&self) -> String {
        emit_static(&self.program)
    }

    /// Compose a bare program OVER this compile's program, rightmost
    /// wins per longhand — the §3.6 surface (2) note's ergonomic half
    /// ([`overlay`] on [`Compiled::program`]): the override a host
    /// compiled (or froze) at another time rides the same composition
    /// [`cn`] folds through. This compile's own reports ride the
    /// result (a bare `Program` carries no reports of its own).
    pub fn overlay(&self, over: &Program) -> Compiled {
        Compiled {
            program: overlay(&self.program, over),
            diagnostics: self.diagnostics.clone(),
        }
    }
}

/// Why one class did not lower, with the machine-readable code and the
/// help text a linter or editor renders. These are REPORTS, not errors:
/// the string's result is still a program (only an empty input is
/// [`CompileError`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// The offending region's byte range inside the INPUT string (the
    /// editor-squiggle span; the lexer's spans, carried through).
    pub span: (usize, usize),
    /// The raw token text, verbatim.
    pub raw: String,
    /// What refused, and why.
    pub kind: DiagnosticKind,
}

impl Diagnostic {
    pub(crate) fn new(span: (usize, usize), raw: &str, kind: DiagnosticKind) -> Self {
        Self {
            span,
            raw: raw.to_string(),
            kind,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (token {:?}, bytes {}..{})",
            self.kind, self.raw, self.span.0, self.span.1
        )
    }
}

/// The typed boundary set — one variant per reason a class does not
/// lower. Every variant carries a stable [`DiagnosticKind::code`] and
/// [`DiagnosticKind::help`]; the optional `miette` feature wires the
/// same strings into the structured `Diagnostic` impls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    /// The lexer rejected the token (`p--4`, `w-[]`): the syntax
    /// crate's typed miss, carried through with its span — the KIND is
    /// the payload (the stable message renders through
    /// [`LexErrorKind::message`]); no stringly-typed contract crosses
    /// the crate boundary.
    Lex {
        /// Which grammar rule rejected the token.
        kind: LexErrorKind,
    },
    /// No registered root prefixes the body (`not-a-utility`) — the
    /// registry's [`LookupError::UnknownRoot`], spanned.
    UnknownRoot {
        /// The offending body, verbatim.
        body: String,
    },
    /// The longest root matched but every value shape rejected the
    /// suffix (`p-red`) — [`LookupError::ShapeRejected`], spanned.
    ShapeRejected {
        /// The offending body, verbatim.
        body: String,
        /// The longest root that matched.
        root: &'static str,
        /// The deduplicated value-shape labels that were tried.
        tried: Vec<&'static str>,
    },
    /// The variant segment is outside the typed `Cond` surface
    /// (`[@media(print)]:`, `group-data-open:`, `has-[p:hover]:`) — the
    /// element-own and parent-relative attribute probes fold (the
    /// `variant` module's docs carry the grammar); what remains outside
    /// is the arbitrary-variant form, the structural family and the
    /// parent×attribute compositions.
    UnsupportedVariant {
        /// The segment text, verbatim.
        variant: String,
    },
    /// The v4 `!` importance flag: the IR has no slot for it yet.
    UnsupportedImportant,
    /// The `/modifier` suffix: opacity on a known token lowers through
    /// [`compile_theme`]'s TokenTable (one f32 multiply, plan §3.4);
    /// leading and `var()` modifiers stay with the codegen host.
    /// Without a table the whole modifier is this boundary.
    UnsupportedModifier {
        /// The raw modifier text (`"50"`, `"[0.37]"`).
        modifier: String,
    },
    /// The `-` form on a root whose row says `negative = false`
    /// (`-p-4`) — the registry is the legality oracle.
    UnsupportedNegation {
        /// The body WITHOUT the sign (what refused it).
        body: String,
    },
    /// The value half does not lower in this slice — the numeric,
    /// keyword and arbitrary-unit halves landed (the unit grammar's
    /// boundary set lives in the `arbitrary` module), and oversized
    /// keyword tables (colour tokens) lower through the theme pass. The
    /// reason string says which boundary fired (the composite/
    /// property/keyword/hint/table refusals, the shape-mismatch drift
    /// arm, or the non-finite guard).
    UnsupportedValue {
        /// The offending body, verbatim.
        body: String,
        /// The stable reason (one of the `lower::REASON_*` strings).
        reason: &'static str,
    },
}

impl DiagnosticKind {
    /// The stable machine code (`aeolus::compile::*`) a linter keys on —
    /// the same strings the `miette` feature exposes.
    pub fn code(&self) -> &'static str {
        match self {
            DiagnosticKind::Lex { .. } => "aeolus::compile::lex",
            DiagnosticKind::UnknownRoot { .. } => "aeolus::compile::unknown_root",
            DiagnosticKind::ShapeRejected { .. } => "aeolus::compile::shape_rejected",
            DiagnosticKind::UnsupportedVariant { .. } => "aeolus::compile::unsupported_variant",
            DiagnosticKind::UnsupportedImportant => "aeolus::compile::unsupported_important",
            DiagnosticKind::UnsupportedModifier { .. } => "aeolus::compile::unsupported_modifier",
            DiagnosticKind::UnsupportedNegation { .. } => "aeolus::compile::unsupported_negation",
            DiagnosticKind::UnsupportedValue { .. } => "aeolus::compile::unsupported_value",
        }
    }

    /// The actionable help text, stable per kind.
    pub fn help(&self) -> &'static str {
        match self {
            DiagnosticKind::Lex { .. } => {
                "the token breaks the v4 grammar; the rest of the string \
                 still compiles (honest degradation)"
            }
            DiagnosticKind::UnknownRoot { .. } => {
                "check the spelling against `registry::roots()`; the \
                 registry covers the golden corpus's utility surface, not \
                 arbitrary CSS"
            }
            DiagnosticKind::ShapeRejected { .. } => {
                "the root exists but the suffix fits none of its value \
                 shapes; a bracketed arbitrary value may be the legal \
                 spelling"
            }
            DiagnosticKind::UnsupportedVariant { .. } => {
                "the typed Cond surface covers probe states, dark, \
                 breakpoints, containers, the group/peer probes and the \
                 data-/aria-/has- attribute probes (the `variant` module's \
                 docs carry the fold's grammar); arbitrary variants, the \
                 structural family and the parent×attribute compositions \
                 stay typed refusals"
            }
            DiagnosticKind::UnsupportedImportant => {
                "the IR has no importance slot; the `!` flag rides the \
                 codegen pass (P3)"
            }
            DiagnosticKind::UnsupportedModifier { .. } => {
                "the modifier arithmetic is the theme pass: compile_theme() \
                 lowers opacity on a known token (one f32 multiply, plan \
                 §3.4); leading and var() modifiers stay with the codegen host"
            }
            DiagnosticKind::UnsupportedNegation { .. } => {
                "drop the leading `-`; the root's row carries `negative = \
                 false` (the registry is the legality oracle)"
            }
            DiagnosticKind::UnsupportedValue { .. } => {
                "the numeric, keyword and arbitrary-unit value halves lower today (px/rem/%/deg \
                 units, colours, the length:/percentage:/number:/color: hints, var() token \
                 references through the theme pass); the remaining boundaries are the multi-token \
                 composite forms (calc(), underscore joins, url/image values), the arbitrary-property \
                 form and keyword values on the row-relative keyword slots — the codegen host's surface"
            }
        }
    }
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiagnosticKind::Lex { kind } => f.write_str(kind.message()),
            DiagnosticKind::UnknownRoot { body } => {
                write!(f, "no registered utility root prefixes {body:?}")
            }
            DiagnosticKind::ShapeRejected { body, root, tried } => write!(
                f,
                "root {root:?} matched {body:?} but no value shape accepted \
                 the suffix (tried: {})",
                tried.join(", ")
            ),
            DiagnosticKind::UnsupportedVariant { variant } => {
                write!(f, "variant {variant:?} is outside the typed Cond surface")
            }
            DiagnosticKind::UnsupportedImportant => {
                f.write_str("the v4 important flag has no IR slot in this slice")
            }
            DiagnosticKind::UnsupportedModifier { modifier } => {
                write!(
                    f,
                    "modifier {modifier:?} lowers in the theme pass, not the compile seam"
                )
            }
            DiagnosticKind::UnsupportedNegation { body } => {
                write!(
                    f,
                    "{body:?} refuses the negated form (the row's negative flag)"
                )
            }
            DiagnosticKind::UnsupportedValue { body, reason } => {
                write!(f, "{body:?} does not lower in this slice: {reason}")
            }
        }
    }
}

/// Why the whole compile or merge failed. Per-class failures are
/// [`Diagnostic`]s; the only whole-string failures are caller bugs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompileError {
    /// The input holds no candidate at all: an empty/whitespace-only
    /// class string.
    Empty,
    /// [`cn`] was called with no programs to merge — the merge needs at
    /// least one compiled input.
    NoInputs,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::Empty => {
                f.write_str("empty class string: compile needs at least one non-whitespace token")
            }
            CompileError::NoInputs => {
                f.write_str("no inputs: cn needs at least one compiled program to merge")
            }
        }
    }
}

impl std::error::Error for CompileError {}

#[cfg(feature = "miette")]
impl miette::Diagnostic for CompileError {
    fn code(&self) -> Option<Box<dyn fmt::Display + '_>> {
        Some(Box::new(match self {
            CompileError::Empty => "aeolus::compile::empty_input",
            CompileError::NoInputs => "aeolus::compile::cn_no_inputs",
        }))
    }

    fn help(&self) -> Option<Box<dyn fmt::Display + '_>> {
        Some(Box::new(match self {
            CompileError::Empty => {
                "a class string must contain at least one non-whitespace token; \
                 an empty string is a caller bug, not a styling result"
            }
            CompileError::NoInputs => {
                "cn merges one or more already-compiled programs; an empty \
                 input slice is a caller bug, not a styling result"
            }
        }))
    }
}

/// Compile a class string into a cascade-sorted [`Program`] plus the
/// honest per-class [`Diagnostic`]s.
///
/// The pipeline is deterministic and total on any input (plan §3.1):
/// lexing degrades per token, the registry read side types its misses,
/// the value pass types its boundaries, and the only whole-string
/// failure is the empty input. Each compile call interns its program
/// into the leak pool (see the crate docs) — one compile per distinct
/// class string is the intended call pattern.
///
/// This is the theme-less form: colour tokens and opacity modifiers
/// stay typed boundaries (their diagnostics name
/// [`compile_theme`] as the lowering path). Pass a `TokenTable` to
/// lower them.
///
/// ```no_run
/// use aeolus_compile::{compile, Config};
///
/// let compiled = compile("p-4 hover:bg-primary/90", &Config::default())?;
/// assert_eq!(compiled.program.layers.len(), 2); // base + hover
/// // Every class the seam does not lower comes back with a span,
/// // a stable code and help text — never a silent drop.
/// for diagnostic in &compiled.diagnostics {
///     println!("{diagnostic} [{}]", diagnostic.kind.code());
/// }
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
pub fn compile(input: &str, config: &Config) -> Result<Compiled, CompileError> {
    run(input, *config, None, &Customs::new(), None)
}

/// [`compile`] with the custom-authoring seam supplied (plan §5.4's
/// `@utility`/`@custom-variant` surface): registered custom utilities
/// lower exactly like registry rows and registered variant aliases
/// fold like built-in spellings — the registry always wins a name
/// collision, and the typed read side (unknown root vs rejected shape)
/// is byte-shared.
///
/// With EMPTY registrations every contract is byte-identical to
/// [`compile`] (the differential pins it over a battery): the seam is
/// additive, never a behaviour switch.
///
/// ```no_run
/// use aeolus_compile::{compile_with, Config, CustomForm, CustomUtility, Customs};
/// use aeolus_ir::Prop;
///
/// let customs = Customs::new().utility(CustomUtility::functional(
///     "brand-p",
///     CustomForm::Spacing,
///     &[Prop::PaddingTop, Prop::PaddingRight, Prop::PaddingBottom, Prop::PaddingLeft],
/// ));
/// let compiled = compile_with("brand-p-4", &customs, &Config::default())?;
/// assert!(compiled.diagnostics.is_empty()); // the registration lowered
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
pub fn compile_with(
    input: &str,
    customs: &Customs,
    config: &Config,
) -> Result<Compiled, CompileError> {
    #[cfg(feature = "tracing")]
    tracing::debug!(
        utilities = customs.utilities().len(),
        variants = customs.variants().len(),
        "compile_with: the custom seam is supplied"
    );
    run(input, *config, None, customs, None)
}

/// Compile a class string with the theme pass supplied (plan §3.2's
/// signature gaining its second half): colour tokens lower through the
/// tiered `TokenTable` (`bg-red-500` → the tier's `Val` form), and the
/// `/opacity` modifier rides colour-form values — the premultiplied
/// bake for a baked literal, the slot's alpha for a runtime token
/// (plan §3.4, the audited `mix_with_transparent` identity).
///
/// Without a table every other contract is byte-identical to
/// [`compile`]: the same diagnostics, the same spans, the same program
/// shape. A modifier that cannot ride (a non-colour lowering, or an
/// alpha on a baked dark pair) stays the typed `UnsupportedModifier`
/// boundary — never a half-applied modifier.
///
/// ```no_run
/// use aeolus_compile::{compile_theme, Config};
/// use aeolus_theme::{ThemeSource, TokenTable};
///
/// let source = ThemeSource::shadcn_dark()?;
/// let tokens = TokenTable::runtime(&source)?;
/// let compiled = compile_theme("bg-primary/90", &tokens, &Config::default())?;
/// assert!(compiled.diagnostics.is_empty()); // the token lowered
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// The same [`CompileError`] as [`compile`] (only the empty input).
pub fn compile_theme(
    input: &str,
    tokens: &TokenTable,
    config: &Config,
) -> Result<Compiled, CompileError> {
    #[cfg(feature = "tracing")]
    tracing::debug!(
        tokens = tokens.len(),
        tier = ?tokens.tier(),
        "compile_theme: the theme pass is supplied"
    );
    run(input, *config, Some(tokens), &Customs::new(), None)
}

/// [`compile_theme`] with the custom-authoring seam supplied: colour
/// tokens lower through the theme pass AND registered custom
/// utilities/variants lower through the same pipeline (see
/// [`compile_with`] for the seam's contract).
///
/// ```no_run
/// use aeolus_compile::{compile_theme_with, Config, CustomVariant, Customs};
/// use aeolus_ir::Cond;
/// use aeolus_theme::{ThemeSource, TokenTable};
///
/// let source = ThemeSource::shadcn_dark()?;
/// let tokens = TokenTable::runtime(&source)?;
/// let customs = Customs::new().variant(CustomVariant::new("night", Cond::Dark));
/// let compiled = compile_theme_with("night:bg-primary/90", &tokens, &customs, &Config::default())?;
/// assert!(compiled.diagnostics.is_empty()); // the alias folded, the token lowered
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn compile_theme_with(
    input: &str,
    tokens: &TokenTable,
    customs: &Customs,
    config: &Config,
) -> Result<Compiled, CompileError> {
    #[cfg(feature = "tracing")]
    tracing::debug!(
        tokens = tokens.len(),
        tier = ?tokens.tier(),
        utilities = customs.utilities().len(),
        variants = customs.variants().len(),
        "compile_theme_with: the theme pass and the custom seam are supplied"
    );
    run(input, *config, Some(tokens), customs, None)
}

/// The compile walk with the observability seam attached (the dyn-cache
/// face's twin, pointed at the walk): the SAME one-walk pipeline every
/// entry point drives, its stage boundaries reported to the observer as
/// it assembles — the lexer's totals ([`WalkObserver::on_lexed`]), the
/// per-candidate fold/read verdict ([`WalkObserver::on_candidate`], the
/// typed [`CandidateOutcome`]) and the assembly's layer count
/// ([`WalkObserver::on_assembled`]). The theme pass and the custom
/// seam ride their own `Option`/reference slots (the four plain
/// entries are this function with no observer: byte-identical — the
/// differential pins it; the seam adds a channel, never changes a
/// decision).
///
/// ```no_run
/// use std::sync::Arc;
///
/// use aeolus_compile::{compile_observed, Config, Customs, WalkObserver, WalkStats};
///
/// let stats = Arc::new(WalkStats::new());
/// let compiled = compile_observed(
///     "p-4 flex",
///     None,
///     &Customs::new(),
///     &Config::default(),
///     Arc::clone(&stats) as Arc<dyn WalkObserver>,
/// )?;
/// assert!(compiled.diagnostics.is_empty());
/// let snap = stats.snapshot();
/// assert_eq!((snap.candidates, snap.lowered, snap.decls), (2, 2, 5));
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
///
/// # Errors
/// [`CompileError::Empty`] — the empty input, the caller bug every
/// entry names; the per-class misses ride [`Compiled::diagnostics`]
/// and the observer's [`CandidateOutcome::Missed`] arm, never this.
pub fn compile_observed(
    input: &str,
    tokens: Option<&TokenTable>,
    customs: &Customs,
    config: &Config,
    observer: Arc<dyn WalkObserver>,
) -> Result<Compiled, CompileError> {
    #[cfg(feature = "tracing")]
    tracing::debug!(
        input_len = input.len(),
        "compile_observed: the walk is observed"
    );
    run(input, *config, tokens, customs, Some(&*observer))
}

/// Merge already-compiled programs, RIGHTMOST WINS per longhand — the
/// IR-level `cn()` (plan §3.2: "hosts the `cn()` engine at IR level";
/// §3.3: "mask algebra + copy").
///
/// The mechanics are the longhand IR's own algebra, no conflict table
/// needed at this level (the rows' fan-outs ARE the groups; the audited
/// `tw_merge` table stays pinned at the string level — the CLI's `cn`
/// and `aeolus_core::cn`):
///
/// * same-condition layers merge by `Cond` equality; disjoint
///   conditions stay separate layers, re-sorted by specificity (stable,
///   left-then-right source order breaking ties);
/// * within a layer the declarations concatenate left-then-right and
///   the LAST occurrence per longhand wins — `cn(compile("p-4"),
///   compile("px-8"))` is the four-longhand cascade `p-4 px-8`
///   resolves to, and the declarations the merge removes are exactly
///   the overlap [`aeolus_ir::Program::base_conflicts`] names on the
///   raw concatenation (which stays the [`compile`] contract,
///   byte-identical to v0.11.0 — the raw cascade keeps both fan-outs;
///   the MERGE is what dedupes);
/// * diagnostics concatenate in input order with their original spans
///   (the inputs are separate strings; the merge never offsets or
///   drops a report);
/// * the result is conflict-free (`base_conflicts()` empty),
///   specificity-sorted, and interned as the IR's documented dynamic
///   form — the leak-pool dedup (`DynCache`) is the remaining P2
///   slice's job, so one `cn` per distinct composition is the intended
///   call pattern, same as [`compile`].
///
/// The merge is idempotent and associative (the RED-pinned algebra:
/// "concatenate in order, last per longhand wins" groups freely).
///
/// ```no_run
/// use aeolus_compile::{cn, compile, Config};
///
/// let base = compile("p-4 rounded-md", &Config::default())?;
/// let user = compile("px-8 rounded-full", &Config::default())?;
/// let merged = cn(&[&base, &user])?;
/// // px-8 re-sets left/right over p-4; rounded-full wins the radii.
/// assert!(merged.diagnostics.is_empty());
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
///
/// # Errors
/// [`CompileError::NoInputs`] when the slice is empty — the merge needs
/// at least one program. Per-class reports never fail a merge (they
/// ride [`Compiled::diagnostics`]).
pub fn cn(inputs: &[&Compiled]) -> Result<Compiled, CompileError> {
    #[cfg(feature = "tracing")]
    tracing::debug!(inputs = inputs.len(), "cn: the ir-level merge");

    if inputs.is_empty() {
        return Err(CompileError::NoInputs);
    }

    // The composition is the overlay seam's own walk (one
    // implementation, the keyword-alignment precedent); this wrapper
    // carries the diagnostic channel and the N-ary fold (the algebra
    // is associative, so the pairwise fold IS the merge — the
    // differential pins hold it). The fold starts from the EMPTY
    // program so a single overlapping input still normalizes (the
    // same-condition assembly runs for every input, not only between
    // two).
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    for input in inputs {
        diagnostics.extend(input.diagnostics.iter().cloned());
    }
    let mut program = Program::new(&[]);
    for input in inputs {
        program = overlay(&program, &input.program);
    }
    #[cfg(feature = "tracing")]
    tracing::debug!(
        layers = program.layers.len(),
        diagnostics = diagnostics.len(),
        "cn: merged"
    );
    Ok(Compiled {
        program,
        diagnostics,
    })
}

/// Compose two programs, RIGHTMOST WINS per longhand — the §3.6
/// surface (2) note's `Program::overlay` (plan §3.3's "Overlay/`cn()`
/// at IR level = mask algebra + copy"): the composition a host rides
/// when the pieces did not come out of one compile call — a `tw!`-
/// frozen static program under a runtime-compiled user override, two
/// compiled artifacts from different sessions, the dynamic lane's
/// program under the static base.
///
/// The mechanics are the longhand IR's own algebra, the SAME walk
/// [`cn`] delegate-folds through (one implementation; the sketch's
/// "mask + copy" landed as the Prop-discriminant sort + last-wins —
/// the discriminant IS the cascade order, so "sort declarations" is
/// an integer compare, and the masks still answer the contract:
/// `base_conflicts()` on the result comes out empty, test-pinned):
///
/// * same-condition layers fold by `Cond` equality; disjoint
///   conditions stay separate layers, re-sorted by specificity
///   (stable, the base's first-seen order breaking ties);
/// * within a layer the declarations concatenate base-then-over and
///   the LAST occurrence per longhand wins — the overlap the
///   composition removes is exactly
///   [`aeolus_ir::Program::base_conflicts`]'s bits on the raw
///   concatenation;
/// * the result is conflict-free, specificity-sorted, and interned as
///   the IR's documented dynamic form — one composition per distinct
///   pair is the intended call pattern (the SAME story `cn`
///   documents; the [`DynCache`] is the bounded dedupe over the
///   COMPILE surface, not the composition one).
///
/// The function is TOTAL: an empty side contributes nothing, two
/// empty sides compose to the empty program.
///
/// ```no_run
/// use aeolus_compile::{compile, overlay, Config};
///
/// let base = compile("p-4 rounded-md", &Config::default())?;
/// let over = compile("px-8", &Config::default())?;
/// // The runtime-composed form of the same cascade `cn` folds:
/// let merged = overlay(&base.program, &over.program);
/// assert!(merged.base_conflicts().is_empty());
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
pub fn overlay(base: &Program, over: &Program) -> Program {
    #[cfg(feature = "tracing")]
    tracing::debug!(
        base_layers = base.layers.len(),
        over_layers = over.layers.len(),
        "overlay: the ir-level composition"
    );

    // Conditions group first-seen (base then over) beside their
    // cascade origin — an important layer folds with same-condition
    // important layers only, so the origin flag the v4.1.17 grammar
    // carries survives the composition (an important base wins the
    // read over a normal override the way the CSS cascade's origin
    // order runs). Declarations concatenate in the same order. The
    // specificity sort + the per-longhand last-wins dedupe in the
    // assembly step do the rest.
    let mut conds: Vec<(Cond, bool)> = Vec::new();
    let mut groups: Vec<Vec<Decl>> = Vec::new();
    for program in [base, over] {
        for layer in program.layers {
            let key = (layer.cond, layer.important);
            let idx = match conds.iter().position(|&k| k == key) {
                Some(idx) => idx,
                None => {
                    conds.push(key);
                    groups.push(Vec::new());
                    conds.len() - 1
                }
            };
            groups[idx].extend_from_slice(layer.decls);
        }
    }

    // The assembly: stable specificity sort (first-seen order breaks
    // ties; the important origin sorts after its same-specificity
    // normal siblings), per-group cascade order (Prop's discriminant IS
    // the sort order; the stable sort keeps source order within one
    // longhand), then the composition's own contract — the LAST
    // declaration per longhand wins, so the dedupe drops exactly the
    // shadowed earlier decls (the overlap `base_conflicts()` names on
    // the raw concatenation).
    let mut order: Vec<((Cond, bool), Vec<Decl>)> = conds.into_iter().zip(groups).collect();
    order.sort_by_key(|((cond, important), _)| (cond.specificity(), u8::from(*important)));
    let mut layers: Vec<Layer> = Vec::with_capacity(order.len());
    for ((cond, important), mut decls) in order {
        decls.sort_by_key(|decl: &Decl| decl.prop);
        let mut merged: Vec<Decl> = Vec::with_capacity(decls.len());
        for decl in decls {
            if decl.prop == Prop::Arbitrary {
                // The property declarations compose by NAME — the one
                // key the longhand bitset cannot carry (the name is the
                // author's, unbounded): the same name folds last-wins,
                // distinct names coexist, exactly the CSS cascade's own
                // per-property rule. The bit granularity note lives in
                // the Prop::Arbitrary docs; the removed declarations
                // beyond the bit answer are this walk's documented
                // name-keyed half.
                let name = arbitrary::property_name(decl.val);
                if let Some(idx) = merged.iter().rposition(|d: &Decl| {
                    d.prop == Prop::Arbitrary && arbitrary::property_name(d.val) == name
                }) {
                    merged.remove(idx);
                }
                merged.push(decl);
            } else if merged
                .last()
                .is_some_and(|last: &Decl| last.prop == decl.prop)
            {
                merged.pop();
                merged.push(decl);
            } else {
                merged.push(decl);
            }
        }
        let merged: &'static [Decl] = Box::leak(merged.into_boxed_slice());
        layers.push(if important {
            Layer::important(cond, merged)
        } else {
            Layer::new(cond, merged)
        });
    }
    let layers: &'static [Layer] = Box::leak(layers.into_boxed_slice());
    Program::new(layers)
}

// ---------------------------------------------------------------------------
// The keyword annotations (the P3 codegen read side)
// ---------------------------------------------------------------------------

/// One lowered class plus the ROW texts its `Val::Kw` slots index —
/// the annotation the bare [`Program`] cannot recover (the keyword slot
/// is row-relative, so `hidden` and `block` are both `Display` slot 0).
///
/// The P3 codegen crates consume this seam instead of re-deriving the
/// registry walk: the entries are in the class's source order, `cond`
/// is the same folded condition the program carries, and `keywords` is
/// parallel to the declarations the class produced (empty for values
/// that are not row-table keywords).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassKeywords {
    /// The class's byte range inside the input string.
    pub span: (usize, usize),
    /// The class text, verbatim.
    pub raw: String,
    /// The folded condition the class lowered under.
    pub cond: Cond,
    /// The row texts the class's keyword slots index, one entry per
    /// longhand the row fans. Empty for numeric/colour/arbitrary values.
    pub keywords: Vec<(Prop, &'static str)>,
}

/// Collect the row-keyword annotations for a class string — the
/// [`Target::Rust`] arm's read side exposed as a
/// public seam for the P3 codegen crates.
///
/// The walk mirrors [`compile`]'s stages (lex → fold → registry read →
/// value pass) but only READS the row tables: a class that refuses is
/// simply absent from the result (the compiled program's diagnostics
/// already carry the reason). The returned entries are in source order.
/// The `config` rides for signature parity with the compile surface —
/// the row texts are config-independent today (the spacing knob changes
/// values, never a keyword table's text).
///
/// ```no_run
/// use aeolus_compile::{Config, keyword_texts};
///
/// let classes = keyword_texts("hidden flex-col underline", &Config::default())?;
/// assert_eq!(classes.len(), 3);
/// assert_eq!(classes[0].keywords[0].1, "none");
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
///
/// # Errors
/// [`CompileError::Empty`] for an empty class string (the same contract
/// as [`compile`]).
pub fn keyword_texts_with(
    input: &str,
    customs: &Customs,
    config: &Config,
) -> Result<Vec<ClassKeywords>, CompileError> {
    if input.trim().is_empty() {
        return Err(CompileError::Empty);
    }
    let (candidates, _degraded) = parse_class_string(input);
    let mut out = Vec::new();
    for candidate in &candidates {
        // Important candidates annotate like any other (the wave-2
        // grammar lowers them with the important layer origin) — the
        // keyword alignment queues serve their decls too.
        // The fold runs over the SUPPLIED registrations: a custom
        // variant alias's candidate cond is the alias's own typed
        // condition — the exact key the alignment queues consume (the
        // empty-Customs call stays byte-identical to the theme-less
        // walk, the differential pins it).
        let Ok(cond) = variant::fold(&candidate.variants, customs) else {
            continue;
        };
        let joined = candidate
            .modifier
            .map(|modifier| format!("{}/{}", candidate.body, modifier));
        let (rows, effective_body) = match &joined {
            Some(text) => match lookup_detailed(text) {
                Ok(retried) => (Ok(retried), text.as_str()),
                Err(_) => (lookup_detailed(candidate.body), candidate.body),
            },
            None => (lookup_detailed(candidate.body), candidate.body),
        };
        let mut keywords = Vec::new();
        match rows {
            Ok(rows) => {
                for row in rows {
                    // Only READ the row tables: whether the value pass accepts
                    // the suffix is the compile walk's question, not this one.
                    keywords.extend(lower::kw_annotations(*row, effective_body));
                }
            }
            Err(_) => {
                // The customs are additive surface consulted on the
                // registry's miss — the SAME read-side rule the compile
                // walk applies. An applied body's keyword texts ride the
                // registration ([`AppliedBody::keywords`], parallel to
                // the stored decls the compile splices); the fixed and
                // functional forms carry values that name themselves
                // (numbers, colours, tokens) and contribute no texts.
                // A double miss (registry AND customs) keeps the
                // theme-less skip — the candidate never lowers, so it
                // never contributes an alignment slot either.
                let custom_hit = match customs.lookup(candidate.body) {
                    Ok(utilities) => {
                        for utility in utilities {
                            if let CustomValue::Applied(body) = utility.value {
                                keywords.extend(body.keywords.iter().copied());
                            }
                        }
                        true
                    }
                    Err(_) => false,
                };
                if !custom_hit {
                    continue;
                }
            }
        }
        // `config` rides for signature parity with the compile surface;
        // the row tables' texts are config-independent today (the
        // spacing knob changes VALUES, never a keyword table's text) —
        // documented at the seam so the silent ignore is a contract,
        // not an oversight.
        let _ = config;
        out.push(ClassKeywords {
            span: candidate.span,
            raw: candidate.raw.to_string(),
            cond,
            keywords,
        });
    }
    Ok(out)
}

/// The theme-less annotation walk ([`keyword_texts_with`] over empty
/// registrations — the seam's own additive contract: empty customs are
/// byte-identical to the theme-less siblings).
///
/// The row-keyword texts the static form freezes beside the layers —
/// one [`ClassKeywords`] per candidate, each carrying the row tables'
/// texts for the row-relative `Val::Kw` slots the bare IR cannot name.
/// Registered customs produce no texts through this entry point (the
/// theme-less default); the custom seam's callers walk
/// [`keyword_texts_with`].
pub fn keyword_texts(input: &str, config: &Config) -> Result<Vec<ClassKeywords>, CompileError> {
    keyword_texts_with(input, &Customs::new(), config)
}

/// Align the per-class annotations with a compiled program — one ROW
/// text per flattened declaration, in layer-major order, the exact
/// shape the `::aeolus_rt::StaticProgram` keyword slice takes (the
/// static form the macro freezes and the backends walk).
///
/// The seam is the SINGLE source of the alignment every consumer used
/// to hand-roll: the `tw!` macro's freeze path, the codegen target's
/// `lower_class` and the dynamic lane's runtime cell
/// (`aeolus_rt::ClassCell`) all walk it. Duplicate `(cond, prop)` pairs
/// consume in source order — the compile assembly's stable order — so
/// `hidden flex block` keeps the three `Display` texts in class order,
/// and an unfired layer's text can never shadow a winner's (the queue
/// is per-condition, the same key the interp's winner attribution
/// uses). A declaration with no matching annotation aligns to `""` (a
/// value that carries its own text: numbers, colours, tokens).
///
/// The annotations are the themeless read side ([`keyword_texts`]) —
/// the row tables' texts are theme facts, so the themed compiles align
/// through the same call.
///
/// ```no_run
/// use aeolus_compile::{Config, compile, keyword_alignment, keyword_texts};
///
/// let config = Config::default();
/// let compiled = compile("hidden flex-col", &config)?;
/// let annotations = keyword_texts("hidden flex-col", &config)?;
/// let texts = keyword_alignment(&compiled, &annotations);
/// assert_eq!(texts.len(), compiled.program.layers.iter().map(|l| l.decls.len()).sum::<usize>());
/// # Ok::<(), aeolus_compile::CompileError>(())
/// ```
pub fn keyword_alignment(compiled: &Compiled, classes: &[ClassKeywords]) -> Vec<&'static str> {
    let mut queues: std::collections::HashMap<
        (Cond, Prop),
        std::collections::VecDeque<&'static str>,
    > = std::collections::HashMap::new();
    for class in classes {
        for &(prop, text) in &class.keywords {
            queues
                .entry((class.cond, prop))
                .or_default()
                .push_back(text);
        }
    }
    let mut out = Vec::new();
    for layer in compiled.program.layers {
        for decl in layer.decls {
            let text = queues
                .get_mut(&(layer.cond, decl.prop))
                .and_then(std::collections::VecDeque::pop_front)
                .unwrap_or("");
            out.push(text);
        }
    }
    out
}

/// The whole pipeline, theme-less or themed. `tokens` selects whether
/// the colour/modifier surfaces lower (the theme pass) or stay typed
/// boundaries (the honest default); `customs` is the registered
/// custom-authoring surface (empty registrations change nothing — the
/// differential pins it).
fn run(
    input: &str,
    config: Config,
    tokens: Option<&TokenTable>,
    customs: &Customs,
    observer: Option<&dyn walk_observer::WalkObserver>,
) -> Result<Compiled, CompileError> {
    // The internal walk takes the Copy config by value (clippy's
    // trivially-copy pass-by-ref); the public API keeps the reference.
    // The observer rides the same shape: `None` is the every-public-
    // constructor default (byte-neutral — the differential pins it),
    // `Some` the observability face the `compile_observed` entry
    // drives.
    #[cfg(feature = "tracing")]
    tracing::debug!(input_len = input.len(), "compile: lex -> lookup -> lower");

    if input.trim().is_empty() {
        return Err(CompileError::Empty);
    }

    // Stage 1: the zero-copy lexer. Per-token failures degrade; the
    // stage never fails the string (the syntax crate's contract). The
    // degraded channel is TYPED: the failure carries the token's own
    // span inside the input — no re-derivation, no format contract.
    let (candidates, degraded) = parse_class_string(input);
    #[cfg(feature = "tracing")]
    tracing::debug!(
        tokens = candidates.len(),
        degraded = degraded.len(),
        "lexer done"
    );

    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    for failure in &degraded {
        diagnostics.push(Diagnostic {
            span: failure.span,
            raw: failure.raw.to_string(),
            kind: DiagnosticKind::Lex { kind: failure.kind },
        });
    }

    // The observability seam's stage hook: the lexer's totals ride
    // before the candidate walk (the degraded failures are the
    // artifact's own diagnostics — the per-token channel never
    // double-reports them as candidates).
    if let Some(observed) = observer {
        observed.on_lexed(candidates.len(), degraded.len());
    }

    // Stages 2-4: fold the variant stack, read the registry, lower each
    // matched row. Conditions group first-seen; the specificity sort is
    // the assembly step's. The modifier normalizes once per candidate:
    // a modifier that does not parse (or names a var) stays the typed
    // boundary — with or without the theme pass. Arbitrary-valued
    // candidates track their row outputs: the sibling rows that never
    // matched the value's class skip SILENTLY, and the boundary
    // reasons defer to one deduped report per candidate (one class,
    // one boundary — never a per-sibling diagnostic pile, never a
    // silent drop when NO row took the class).
    // The v4.1.17 important grammar rides the group key: an important
    // candidate's declarations assemble into their OWN layer (the
    // cascade-origin fact is per-candidate, the cond alone does not
    // carry it) — the assembly sort places important layers after their
    // same-specificity normal siblings, the front-to-back read's own
    // win order.
    let mut conds: Vec<(Cond, bool)> = Vec::new();
    let mut groups: Vec<Vec<Decl>> = Vec::new();
    // The observability seam's per-candidate deltas: the declarations
    // total so far (the two extend sites add to it) and the diagnostics
    // watermark at the candidate's start — the outcome the walk reports
    // is the DELTA over the candidate's own body, never a recount.
    let mut total_decls = 0usize;
    for candidate in &candidates {
        let (diag_start, decls_start) = (diagnostics.len(), total_decls);
        #[cfg(feature = "tracing")]
        tracing::trace!(raw = %candidate.raw, "candidate");

        let outcome: CandidateOutcome = 'candidate: {
            let cond = match variant::fold(&candidate.variants, customs) {
                Ok(cond) => cond,
                Err(miss) => {
                    diagnostics.push(variant_diagnostic(candidate, &miss));
                    break 'candidate CandidateOutcome::Missed {
                        diagnostics: diagnostics.len() - diag_start,
                    };
                }
            };
            // The v4 arbitrary-PROPERTY form: a bare `[prop:value]` (an
            // empty body with the lexer's property flag) IS the utility —
            // the declaration lowers onto the appended `Prop::Arbitrary`
            // arm (`lower::property_to_decls`). The ROOTED spelling
            // keeps the value pass's typed refusal below (the row already
            // names its own property); the negative flag has no property
            // form (a `-` prefix is not the grammar), so a negated bare
            // bracket keeps the unknown-root miss.
            if candidate.body.is_empty()
                && !candidate.negative
                && candidate.arbitrary.is_some_and(|arb| arb.is_property)
            {
                let lowered = match lower::property_to_decls(
                    candidate.arbitrary.expect("the property flag set"),
                ) {
                    Ok(decls) => {
                        let idx = match conds
                            .iter()
                            .position(|&(c, imp)| c == cond && imp == candidate.important)
                        {
                            Some(idx) => idx,
                            None => {
                                conds.push((cond, candidate.important));
                                groups.push(Vec::new());
                                conds.len() - 1
                            }
                        };
                        let produced = decls.len();
                        total_decls += produced;
                        groups[idx].extend(decls);
                        CandidateOutcome::Lowered {
                            decls: produced,
                            diagnostics: diagnostics.len() - diag_start,
                        }
                    }
                    Err(reject) => {
                        diagnostics.push(reject_diagnostic(
                            candidate,
                            candidate.body,
                            reject,
                            candidate.modifier,
                        ));
                        CandidateOutcome::Missed {
                            diagnostics: diagnostics.len() - diag_start,
                        }
                    }
                };
                break 'candidate lowered;
            }
            // The registry read side, with the value pass's fraction
            // re-attachment (the audited oracle's F1: the raw `/modifier`
            // is the DENOMINATOR for fraction-shaped rows — `w-1/2` lexes
            // body `w-1` plus raw modifier `2`, and the fraction is `1/2`).
            // The first lookup runs on the lexed body; on a miss with a raw
            // modifier riding, the JOINED body retries — the registry's own
            // fraction shape accepts the joined suffix, and the modifier is
            // SPENT (no opacity rides it). `effective_body` is the body the
            // value pass and the diagnostics read.
            let joined = candidate
                .modifier
                .map(|modifier| format!("{}/{}", candidate.body, modifier));
            let (rows, effective_body, fraction_ride) = match &joined {
                // The joined body reads FIRST (the sizing family's own
                // precedence — a bare `w-1` also reads as spacing, so the
                // denominator reading must win the arm choice when a raw
                // modifier rides); a joined miss falls back to the lexed
                // body and the modifier goes through the opacity gate.
                Some(text) => match lookup_detailed(text) {
                    Ok(retried) => (Ok(retried), text.as_str(), true),
                    Err(_) => (lookup_detailed(candidate.body), candidate.body, false),
                },
                None => (lookup_detailed(candidate.body), candidate.body, false),
            };
            // The modifier gate, AFTER the read side: a fraction ride is not
            // an opacity modifier. Everything else normalizes as before —
            // unparseable/var-named modifiers always, parseable modifiers
            // without the theme pass too (the boundary is the theme-less
            // default).
            let alpha = if fraction_ride {
                None
            } else {
                match candidate.modifier {
                    None => None,
                    Some(modifier) => {
                        match normalize_modifier(modifier).filter(|_| tokens.is_some()) {
                            Some(alpha) => Some(alpha),
                            None => {
                                diagnostics.push(Diagnostic::new(
                                    candidate.span,
                                    candidate.raw,
                                    DiagnosticKind::UnsupportedModifier {
                                        modifier: modifier.to_string(),
                                    },
                                ));
                                break 'candidate CandidateOutcome::Missed {
                                    diagnostics: diagnostics.len() - diag_start,
                                };
                            }
                        }
                    }
                }
            };
            let mut produced = 0usize;
            let mut deferred: Vec<&'static str> = Vec::new();
            let mut reported = false;
            match rows {
                Ok(rows) => {
                    for row in rows {
                        match lower::row_to_decls(
                            *row,
                            effective_body,
                            candidate.negative,
                            alpha,
                            tokens,
                            config,
                            candidate.arbitrary,
                        ) {
                            Ok(decls) => {
                                let idx = match conds
                                    .iter()
                                    .position(|&(c, imp)| c == cond && imp == candidate.important)
                                {
                                    Some(idx) => idx,
                                    None => {
                                        conds.push((cond, candidate.important));
                                        groups.push(Vec::new());
                                        conds.len() - 1
                                    }
                                };
                                produced += decls.len();
                                total_decls += decls.len();
                                groups[idx].extend(decls);
                            }
                            Err(reject) => {
                                reported = true;
                                // The arbitrary boundary set defers: the
                                // sibling rows share one miss, and the
                                // report renders once, deduped, below.
                                if let (true, lower::Reject::Value { reason }) =
                                    (candidate.arbitrary.is_some(), &reject)
                                    && arbitrary::is_boundary_reason(reason)
                                {
                                    if !deferred.contains(reason) {
                                        deferred.push(reason);
                                    }
                                    continue;
                                }
                                // The sibling-row gate's non-arbitrary
                                // half: a shape miss on a row whose ROOT
                                // another row already took stays quiet —
                                // the bare `ring`/`border`/`outline` roots
                                // carry a colour-sibling row whose
                                // arbitrary arm accepts the bare root but
                                // has no group to lower, and that refusal
                                // must not shadow the class the width row
                                // lowered. Value rejects with any OTHER
                                // reason (token overflow, non-finite)
                                // still report: they name a real boundary,
                                // not a shape miss.
                                if produced > 0
                                    && matches!(
                                        reject,
                                        lower::Reject::Value {
                                            reason: lower::REASON_SHAPE_MISMATCH
                                        }
                                    )
                                {
                                    continue;
                                }
                                diagnostics.push(reject_diagnostic(
                                    candidate,
                                    effective_body,
                                    reject,
                                    candidate.modifier,
                                ));
                            }
                        }
                    }
                    // The catch-all: an arbitrary candidate whose NO row
                    // took (every sibling skipped silently) and that no
                    // other report answered still reports — the
                    // no-silent-failures rule, applied to the class gate's
                    // quiet half. Deferred boundaries render here, deduped
                    // (one class, one boundary).
                    if candidate.arbitrary.is_some() && produced == 0 {
                        if !deferred.is_empty() {
                            for reason in deferred {
                                diagnostics.push(Diagnostic::new(
                                    candidate.span,
                                    candidate.raw,
                                    DiagnosticKind::UnsupportedValue {
                                        body: effective_body.to_string(),
                                        reason,
                                    },
                                ));
                            }
                        } else if !reported {
                            diagnostics.push(Diagnostic::new(
                                candidate.span,
                                candidate.raw,
                                DiagnosticKind::UnsupportedValue {
                                    body: effective_body.to_string(),
                                    reason: arbitrary::REASON_ARBITRARY_UNIT,
                                },
                            ));
                        }
                    }
                }
                // The registry is the oracle; the customs are additive
                // surface consulted on the registry's unknown-root miss
                // only. A registered custom utility lowers through the SAME
                // group/cond assembly and the SAME typed boundary set. On a
                // custom miss the MORE SPECIFIC report wins: a custom shape
                // rejection names the custom root and its forms (the
                // built-in side said unknown-root — it never saw the
                // registration), while a double miss keeps the built-in
                // UnknownRoot (the two are byte-identical; the differential
                // pins it).
                Err(builtin_err) => match customs.lookup(candidate.body) {
                    Ok(utilities) => {
                        for utility in utilities {
                            match custom::utility_to_decls(
                                utility,
                                candidate.body,
                                candidate.negative,
                                alpha,
                                tokens,
                                config,
                            ) {
                                Ok(decls) => {
                                    let idx = match conds.iter().position(|&(c, imp)| {
                                        c == cond && imp == candidate.important
                                    }) {
                                        Some(idx) => idx,
                                        None => {
                                            conds.push((cond, candidate.important));
                                            groups.push(Vec::new());
                                            conds.len() - 1
                                        }
                                    };
                                    total_decls += decls.len();
                                    groups[idx].extend(decls);
                                }
                                Err(reject) => {
                                    diagnostics.push(reject_diagnostic(
                                        candidate,
                                        effective_body,
                                        reject,
                                        candidate.modifier,
                                    ));
                                }
                            }
                        }
                    }
                    Err(custom_err) => {
                        let err = match custom_err {
                            LookupError::ShapeRejected { .. } => custom_err,
                            LookupError::UnknownRoot { .. } => builtin_err,
                        };
                        diagnostics.push(lookup_diagnostic(candidate, err));
                    }
                },
            }
            if total_decls > decls_start {
                CandidateOutcome::Lowered {
                    decls: total_decls - decls_start,
                    diagnostics: diagnostics.len() - diag_start,
                }
            } else {
                CandidateOutcome::Missed {
                    diagnostics: diagnostics.len() - diag_start,
                }
            }
        };
        if let Some(observed) = observer {
            observed.on_candidate(candidate.raw, outcome);
        }
    }

    // Stage 5: assemble — stable specificity sort (first-seen order
    // breaks ties), the per-group cascade order (Prop's discriminant IS
    // the sort order; the stable sort keeps source order within one
    // longhand, so the later duplicate wins the front-to-back read),
    // then intern into the leak pool. The important origin rides the
    // sort key: an important layer sorts AFTER its same-specificity
    // normal siblings (the CSS cascade's own origin order — important
    // beats normal), so the front-to-back read every consumer runs
    // gives the `p-4!` layer the win with no consumer-side check.
    let mut order: Vec<((Cond, bool), Vec<Decl>)> = conds.into_iter().zip(groups).collect();
    order.sort_by_key(|((cond, important), _)| (cond.specificity(), u8::from(*important)));
    let mut layers: Vec<Layer> = Vec::with_capacity(order.len());
    for ((cond, important), mut decls) in order {
        decls.sort_by_key(|decl: &Decl| decl.prop);
        let decls: &'static [Decl] = Box::leak(decls.into_boxed_slice());
        layers.push(if important {
            Layer::important(cond, decls)
        } else {
            Layer::new(cond, decls)
        });
    }
    let layers: &'static [Layer] = Box::leak(layers.into_boxed_slice());
    // The observability seam's assembly hook: the sorted layer count,
    // the walk's last word before the artifact returns.
    if let Some(observed) = observer {
        observed.on_assembled(layers.len());
    }
    #[cfg(feature = "tracing")]
    tracing::debug!(layers = layers.len(), "program interned");
    Ok(Compiled {
        program: Program::new(layers),
        diagnostics,
    })
}

/// The `/modifier` text → the alpha fraction the theme pass carries:
/// bare digits are percent (`"90"` → `0.9`), a `[...]`-bracketed value
/// is the literal fraction (`"[0.37]"` → `0.37`). Non-finite or
/// unparseable modifiers are `None` — the caller keeps the typed
/// boundary. The clamp itself lives in the audited bake
/// (`mix_with_transparent`) and the table's resolve.
pub(crate) fn normalize_modifier(modifier: &str) -> Option<f32> {
    let bracketed = modifier.starts_with('[') && modifier.ends_with(']');
    let raw = if bracketed {
        &modifier[1..modifier.len() - 1]
    } else {
        modifier
    };
    let value = raw.parse::<f32>().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(if bracketed { value } else { value / 100.0 })
}

/// The unsupported-variant report, spanned to the SEGMENT (the same
/// sequential find the lexer uses; repeated identical segments report
/// the first occurrence).
pub(crate) fn variant_diagnostic(
    candidate: &Candidate<'_>,
    miss: &variant::VariantMiss,
) -> Diagnostic {
    let offset = candidate.raw.find(&miss.variant).unwrap_or(0);
    let start = candidate.span.0 + offset;
    Diagnostic {
        span: (start, start + miss.variant.len()),
        raw: candidate.raw.to_string(),
        kind: DiagnosticKind::UnsupportedVariant {
            variant: miss.variant.clone(),
        },
    }
}

/// The registry read side's typed misses, carried through spanned.
pub(crate) fn lookup_diagnostic(candidate: &Candidate<'_>, err: LookupError) -> Diagnostic {
    let kind = match err {
        LookupError::UnknownRoot { body } => DiagnosticKind::UnknownRoot { body },
        LookupError::ShapeRejected { body, root, tried } => {
            DiagnosticKind::ShapeRejected { body, root, tried }
        }
    };
    Diagnostic::new(candidate.span, candidate.raw, kind)
}

/// The value pass's typed refusals, carried through spanned. `body` is
/// the EFFECTIVE body the value pass read (the fraction re-attachment's
/// joined form when the raw modifier rode as a denominator); the
/// modifier boundary renders the candidate's raw modifier text (the
/// value pass refuses the WHOLE row when an alpha cannot ride).
pub(crate) fn reject_diagnostic(
    candidate: &Candidate<'_>,
    body: &str,
    reject: lower::Reject,
    modifier: Option<&str>,
) -> Diagnostic {
    let kind = match reject {
        lower::Reject::Negation => DiagnosticKind::UnsupportedNegation {
            body: body.to_string(),
        },
        lower::Reject::Value { reason } => DiagnosticKind::UnsupportedValue {
            body: body.to_string(),
            reason,
        },
        lower::Reject::Modifier => DiagnosticKind::UnsupportedModifier {
            modifier: modifier.unwrap_or_default().to_string(),
        },
        // Internal marker: `row_to_decls` resolves it (the token path or
        // the typed REASON_TOKEN_TABLE value) before returning.
        lower::Reject::TokenOverflow => DiagnosticKind::UnsupportedValue {
            body: body.to_string(),
            reason: lower::REASON_TOKEN_TABLE,
        },
    };
    Diagnostic::new(candidate.span, candidate.raw, kind)
}
