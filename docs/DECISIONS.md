# Decisions

Why the project is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## Template defaults

These came with the template; revisit any that doesn't fit the project.

### Workspace: a library and a binary

(Superseded by "Layered crates in `crates/`" below.)

**Decision**: domain logic in `lib<name>`, the program in `<name>`. **Why**: the library
can be tested without a process, reused, and published on its own; the boundary keeps
CLI and config concerns out of the logic (ARCHITECTURE.md §14). **Alternatives**: a single
binary crate; fine for a small tool, but splitting later is harder than starting split.

### Quality gates in one script

(When they run changed: see "Quick gate per commit, all gates before a push" below.)

**Decision**: `scripts/gates.sh` runs locally the commands the lint, typos, deny, test and
doc workflows run in CI. **Why**: one command before committing instead of nine, with a
PASS/FAIL summary. When a workflow's command changes, change the script too.
**Alternatives**: `just` or `cargo xtask` (one more tool, or a crate to build first).

### Python for measurements

**Decision**: `scripts/measure.py` (Python 3 standard library). **Why**: peak memory needs
`wait4`, which a shell can't reach portably and `/usr/bin/time` isn't always installed.
**Alternatives**: `hyperfine` (no memory numbers; not always installed).

### Layered crates in `crates/`

**Decision**: every crate lives in `crates/`, in layers with dependencies pointing down
only: `<name>-core` (domain, no IO), `<name>-app` (use cases and ports), the frontends
(`<name>`, the command line; `<name>-tui`), and a design system per UI toolkit
(`<name>-tui-ui`). `scripts/init.sh --ui none` drops the UI crates. **Why**: a frontend
that holds loading, saving or a session's logic has to be copied for the next frontend or
tool; a design system that can see the domain grows domain logic. Separate crates make the
compiler enforce both. **Alternatives**: a library and a binary (the earlier default: no
place for use cases shared by two frontends, and UI code mixed into the binary), one
library with features (a frontend's code still reaches everything). **Cost**: more
manifests; a tiny tool may merge the core and the use cases until it needs them apart.

### The crate rules are one table, checked by a gate

**Decision**: `crates/README.md` holds the graph, a table of what each crate may depend on
(workspace crates, those its tests add, and the restricted libraries: those that decide a
terminal, a toolkit, a command line or a file format) and who owns what.
`scripts/check_crates.py` (the `crates` gate, and a CI job) fails on any manifest that
breaks it and on a diagram that disagrees with the table. **Why**: prose rules drift;
a table that a gate reads can't. **Alternatives**: rules only in prose (checked by people
and audits), a Rust test (needs a host crate outside the graph). **Cost**: a table edit
for each new crate, edge or restricted library; Python 3 for the gates.

### UI: design system, screens as state + view model + view

**Decision**: a UI is a design system crate (`tokens/`, `atoms/`, `molecules/`, each built
from the levels below it; plain values only, no domain) and a frontend crate whose screens
are three parts: `mod.rs` (state and what keys do), `view_model/` (a pure function from the
state to a plain struct) and `view/` (a pure function from that struct to the frame), with
domain-aware widgets as `Props`, a pure `props(...)` and `render`. The loop takes its clock
and key source as ports. **Why**: what a screen says is tested without a terminal, how
it's laid out from a view model built by hand, and the loop without waiting; the look is
set in one place; a second frontend reuses the same reading of the use cases.
**Alternatives**: draw functions that read state directly (every test goes through the
terminal), one `ui/` module with a file per element (look and domain mixed), a fourth
"organisms" level (anything that big knows the domain, so it's a frontend widget).

### A GUI's display protocol in a platform crate

**Decision**: a GUI drawn on a display protocol (Wayland, X11) keeps the protocol in a
library crate of its own (`<name>-wayland`): the connection, surfaces, buffers, outputs and
input as plain events. The headless library never sees it, and neither does the frontend's
screen code, which reaches it through ports; the design system draws on a canvas it is
given. **Why**: the protocol plumbing and the look change for different reasons and are
tested differently (a compositor versus an in-memory canvas); in the headless library it
would make the domain need a display, and in the frontend it would mix with screens.
**Alternatives**: the protocol in the headless library (not headless any more), or in the
frontend binary (protocol, look and screens in one crate, testable only with a
compositor).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a network) sits
behind a port, and tests give it a hand-written fake (`ManualClock`, scripted keys,
`TestBackend`). **Why**: expectations on calls pin how code works inside, so refactors
break mock-based tests while behaviour is unchanged; fakes are asserted on results and
state. **Alternatives**: `mockall` (the above).

### Questions go through the QA selector, up front

**Decision**: agents ask every open question before a job starts, in the question
selector: one decision per question, options with the recommended one first, each
explaining its pros and cons, a preview where designs are compared (AGENTS.md rule 9).
A point enters the docs only once agreed there (rule 12). **Why**: the user decides
everything that matters once, with the trade-offs in front of them, instead of finding a
guess built into the code. **Alternatives**: questions in prose (easy to miss, no
trade-offs), deciding and reporting afterwards (rework when the guess was wrong).

### `ratatui` for terminal UIs

**Decision**: `ratatui` (with its `crossterm` backend, re-exported as
`ratatui::crossterm`), only in the TUI design system and frontend. **Why**: the maintained
standard for Rust TUIs, with a `TestBackend` for layout tests. **Alternatives**: `cursive`
(retained-mode, harder to test as pure functions), raw `crossterm` (every widget by hand).
**Cost**: about 40 crates in the build of the TUI crates; none in the headless ones.

### `thiserror` and `tempfile`

**Decision**: `thiserror` for error enums (ARCHITECTURE.md §6); `tempfile` for tests'
directories (§7.3). **Why**: the standard ways to write both, small and maintained.
**Alternatives**: hand-written `Display` and `Error` impls (boilerplate), fixed paths
under `/tmp` (shared between tests, not cleaned).

### Dependabot: one grouped pull request

**Decision**: dependabot groups every Cargo update, majors included, into one weekly pull
request, and every GitHub Actions update into another. **Why**: one pull request a week to
review and merge, and the lockfile moves as a whole instead of in conflicting single-crate
pull requests. **Alternatives**: majors in pull requests of their own (a breaking major
never holds back the rest, at the cost of more pull requests). **Cost**: a major that
breaks the build holds the whole group until it's fixed in that pull request.

### Issue forms and pull request template

**Decision**: YAML issue forms in `.github/ISSUE_TEMPLATE/` (bug report and feature
request, with GitHub's default `bug` and `enhancement` labels and `blank_issues_enabled: true`
in `config.yml`), plus a concise `.github/PULL_REQUEST_TEMPLATE.md` covering summary,
verification and a short checklist tied to `scripts/gates.sh`, tests, and docs/CHANGELOG.
**Why**: structured forms prompt for reproduction steps, version, and context without
reporters breaking Markdown headings, while keeping blank issues open avoids friction for
chores or questions; the PR template reinforces the repository's own gates without
boilerplate. **Alternatives**: Markdown issue templates (no required fields or structure),
disabling blank issues (friction when GitHub Discussions isn't enabled), a checklist-free
or heavyweight PR template. **Cost**: YAML forms only render as interactive forms on
GitHub's web UI (CLI falls back to plain text), and default labels are ignored if deleted.

### Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

### `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

### Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

### Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

### The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

### Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

### One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-22 The rust template, adopted

**Decision** (the user, through the QA selector): geotiles follows the rust template: its
agent docs, scripts, workflows and rules (ARCHITECTURE.md), its crates in `crates/` and the
library renamed from `libgeotiles` to `geotiles-core`. The code was brought into line in the
same job: directory modules with sibling tests (§1.3) and the workspace lints
(`missing_docs`, `unsafe_code = "forbid"`). There is no `geotiles-app`: the library holds
the domain and its one use case, `generate` (§1.1, ARCHITECTURE.md §0). **Why**: one set
of rules and gates across the user's Rust projects, checked the same way locally and in CI.
**Alternatives**: keeping geotiles' own workflows and layout (a project outside the rules
the others follow); only recording the code's gaps for a later job. **Cost**: a breaking
rename of the library crate.

## 2026-12-22 No crates.io publishing for now

**Decision** (the user): `deploy.yml`'s crates.io job is commented out; a tag makes the
GitHub release only. **Why**: the user took their crates off crates.io until they decide
how to publish. **Alternatives**: keeping the job (it would fail without a crates.io
token, or publish what the user withdrew).

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.
