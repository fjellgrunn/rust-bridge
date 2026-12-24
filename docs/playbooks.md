# Fjell Bridge playbook · Rust

1. Start with a temporary SQLite catalog. Import Ledger in batches of two.
   Expect 2, 4 and 5 records, then verify the sum of −3550 minor units.
2. Close the process after the first receipt, reopen in a second language and
   continue. Verify that a completed receipt is safe to replay.
3. Simulate a competing write after a checkpoint. Resume and rollback must
   both report `STALE`. Preserve the data, inspect the new owner and replan.
4. Restore a clean run and compare all original keys and fields. A conflict
   never authorizes an overwrite. If verification fails, pause cutover.

## Verify in a clean checkout

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo
```

Record the revision and versions used. Keep real customer records and connection
strings out of reports. When the expected behavior changes, add a small failing
fixture to [Conformance](https://github.com/fjellgrunn/conformance) and name the affected guarantee.
