## Summary

<!-- What does this PR do? -->

## Changes

<!-- List the key changes -->

## Testing

- [ ] `cargo test --workspace` passes
- [ ] `cargo test --workspace --test selfhost` passes (the self-hosting differential, which the line above skips)
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo clippy --all-features --test selfhost -- -D warnings` passes (`--all-targets` skips that target)
- [ ] New tests added for new functionality
- [ ] CHANGELOG.md updated

## Stability

<!-- See docs/stability.md. Tick what applies. -->

- [ ] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

## Phase Gate Criteria

<!-- If this PR advances a phase gate, list which criteria it satisfies -->
