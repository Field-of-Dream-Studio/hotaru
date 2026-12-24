# Contributing to Hotaru

## Start with a normal PR

For a fix or improvement, open a normal PR against the
[`bug-fix` branch](https://github.com/Field-of-Dream-Studio/hotaru/tree/bug-fix).
You do not need an Update Report or Live QA to start on this personal-branch
route. Check with a Maintainer before targeting another personal working
branch. PRs to `theme/xxx` or `master` use the governed workflow below.

Everyone is welcome to help with Rust framework bugs, HTTP handling, runtime
and I/O adapters, endpoint macros, regression tests, documentation, and
examples.

- Describe what changed and how you tested it. Flag anything uncertain.
- Keep changes focused and commit messages short and technical.
- Keep AI-use notices, AI-tool attribution, and AI co-author trailers out of
  commit messages. For this lightweight route, mention AI assistance in the PR
  description and understand the work you submit.
- Follow the [Code of Conduct](./CODE_OF_CONDUCT.md) and repository license.

Merging into a personal branch is not canonical acceptance; if a Maintainer
carries the work into `theme/xxx` or `master`, they handle the formal records
and QA while preserving authorship credit.

<a id="pull-request-workflow"></a>

## Full FDS governance

PRs targeting `theme/xxx` or `master` follow the canonical FDS documents:

- **Governance Policy**: [canonical policy][policy].
- **Full Governed PR Workflow**: [complete procedure][workflow].

See [GOVERNANCE.md](./GOVERNANCE.md) for current roles, scopes, and
assignments.
This lightweight guide adds no role, merge gate, approval, or policy exception.
`POLICY.md` controls any conflict.

## Repository-specific details

### Get involved

- [Issues](https://github.com/Field-of-Dream-Studio/hotaru/issues) for bugs and
  reproducible examples.
- [Discussions](https://github.com/Field-of-Dream-Studio/hotaru/discussions) for
  questions and design discussions.
- Maintainer email: [redstone@fds.moe](mailto:redstone@fds.moe).

### Local setup and checks

Use Rust 1.88 or newer. CI uses the stable toolchain:

```sh
rustup toolchain install stable --profile minimal
rustup default stable
```

The following package commands are used by this repository's CI. Run the ones
relevant to your change and use the matching workflow for feature coverage:

```sh
cargo build -p hotaru --bin hotaru
cargo check -p hotaru_core
cargo check -p hotaru_trans
cargo test -p hotaru_http
cargo test -p hotaru_http --features "tokio,tls,compression"
```

Existing code-style guidance uses Rustfmt and Clippy. For a core-only change:

```sh
rustup component add rustfmt clippy
cargo fmt --package hotaru_core --check
cargo clippy --package hotaru_core
```

Select the affected package when working elsewhere. The workspace contains
incompatible `std` and embedded feature sets, so use package-specific checks.
Embedded work also needs the target and toolchain selected by its CI job. See
the [core](./.github/workflows/hotaru-core.yml),
[HTTP](./.github/workflows/hotaru-http.yml),
[macro](./.github/workflows/hotaru-trans.yml), and
[I/O/runtime](./.github/workflows/hotaru-io-rt.yml) workflows for exact matrices.

<a id="code-standards"></a>

### Repository conventions

- Framework crates live at the workspace root; examples live in `examples/`.
  Register new workspace examples in `Cargo.toml`; starter examples have
  separate workspaces to keep macro features independent.
- Keep mechanical edits separate from behavior changes. Format the files you
  touch and add tests and documentation when their contracts change.
- Follow the [framework style guide](./CONTRIBUTOR_STYLE.md) and the
  [canonical engineering standards][engineering].
- Keep `readme.md` and `hotaru/readme.md` identical, as checked by
  [documentation CI](./.github/workflows/documentation.yml).
- During release preparation, keep exact internal crate versions aligned.
  Third-party dependencies normally retain their semver requirements.

See the [README](./readme.md) for capabilities and current development status.

### License

Contributions are licensed under the [MIT License](./LICENSE.txt).

[policy]: https://github.com/Field-of-Dream-Studio/hotaru/blob/master/POLICY.md
[workflow]: ./governance/PR_WORKFLOW.md
[engineering]: ./governance/PR_WORKFLOW.md#code-standards
