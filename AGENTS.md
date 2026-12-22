# nim-rs

Keep this guide focused on programming and collaboration. Document public
behavior in Rust API docs and show common usage in examples and READMEs.

## Crate boundaries

- Keep the application API in [nim](nim/src/lib.rs) and the raw C declarations
  in [nim_sys](nim-sys/src/lib.rs). Keep native business logic in the SDK.
- Use typed Rust parameters and results. Keep raw pointers, callback contexts,
  and native handles inside the binding. Preserve unknown native values and
  error details so callers can diagnose failures.
- Follow existing Rust naming conventions. Avoid redundant `Nim` and version
  prefixes in the safe API. Preserve exact C symbol names in `nim_sys`.
- Keep async APIs independent of a particular executor. Reuse existing
  request and stream implementations before introducing new abstractions.

## FFI and callback safety

- Check changed declarations against the matching SDK headers. Verify calling
  conventions, field order, widths, alignment, and nullability. Update layout
  tests when a native type changes.
- Explain the safety conditions of unsafe code near the operation. Check
  pointers and lengths before constructing slices. Copy borrowed data before
  its lifetime ends and release allocations through their owning API.
- Keep callbacks short. Never hold a lock across an await, a user callback,
  or the destruction of user-owned callback state.
- Account for synchronous completion, cancellation, late callbacks, and
  shutdown. Dropping a Rust future does not by itself cancel native work.
  Keep callback state alive until native code can no longer access it.
- Prevent panics from crossing the C ABI. Never log credentials or message
  contents.

## Panic safety

- Do not use `unwrap()`, `expect()`, `panic!()`, `assert!()`, or `unreachable!()`
  in production code unless a proven invariant rules out the panic. Prefer
  types, checked access, and explicit error handling.
- For each exception, verify all callers, construction and mutation paths,
  locking, and state changes across `await`. Document the invariant and why
  it holds next to the operation. An assertion that failure is unlikely or
  an `expect()` message alone is insufficient.
- Handle invalid input, configuration errors, network and system failures,
  and missing runtime prerequisites explicitly. Check indexing, arithmetic,
  and cleanup paths for implicit panics.
- Tests may use assertions to verify expected behavior and fail fast on
  invalid fixtures. The production code under test follows the rules above.

## Builds and dependencies

- A clean checkout must build without a sibling repository, private registry,
  or machine-specific path. Prefer direct Cargo commands over helper scripts.
- Keep both crates on the workspace version and pin the `nim_sys` dependency
  to that exact version. Update `Cargo.lock` with version changes.
- Keep SDK selection in `nim-sys`. Match the target architecture and runtime.
  Use libraries from one SDK build. Preserve certificate and digest checks.
  Never silently change sources after a download or verification failure.

## Documentation

- Keep `README.md` in English and `README.zh-CN.md` in Simplified Chinese
  at the root and in both crates. Keep examples and links in sync.
- Lead with installation and a short example. Keep build internals, debugging
  overrides, and development history out of quick starts.
- Document public APIs with Rustdoc. Explain prerequisites, ownership, errors,
  and cleanup where callers need them. In Chinese prose, separate Chinese
  text from English words, numbers, and inline code with spaces.

## Verification

For code changes, run the [CI](.github/workflows/ci.yml) commands locally.

```sh
cargo build --locked --workspace
cargo test --locked --workspace --lib -- --include-ignored --test-threads=1
```

- Add focused regression tests for changed behavior and failure paths.
  The library tests above exclude integration tests. For SDK selection or
  download changes, run `cargo test --locked -p nim_sys --test catalog --test download`.
- For documentation changes, check links, example consistency, and both
  languages. Run affected examples or doctests when their code changes.
- Report what ran and on which platform. Distinguish local checks, GitHub
  Actions, package verification, and live service tests.

## Git and releases

### Git Flow

Use Git Flow with two long-lived branches. `main` holds production releases
and `develop` integrates work for the next release. Start routine changes
from `develop` and submit them through pull requests.

| Branch | Purpose | Start from | Merge into |
| --- | --- | --- | --- |
| `feature/<description>` | New features and routine changes | `develop` | `develop` |
| `bugfix/<description>` | Non-urgent fixes | `develop` | `develop` |
| `release/<major>.<minor>.<patch>` | Release stabilization | `develop` | `main` and `develop` |
| `hotfix/<major>.<minor>.<patch>` | Urgent production fixes | `main` | `main` and `develop` |

- Use lowercase, hyphen-separated descriptions such as `feature/message-search`.
- If a release branch is active, merge the hotfix into that branch as well
  so the upcoming release includes the fix.
- Tag each approved release on `main` at the corresponding release or hotfix
  merge. Obtain explicit authorization before creating or pushing tags.

### Commits and authorization

- Preserve unrelated work. Stage only files within the requested scope.
- Commit, push, and publish only with explicit authorization for each action.
- Use English Conventional Commits with an imperative subject. Explain the
  reason for the change in the body and wrap it at 72 characters. Sign off
  with `git commit -s`.
