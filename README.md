# fjell-bridge · Rust

Plan a snapshot transfer, advance one batch and verify the destination. A saved checkpoint records the progress needed for a retry or rollback.

[Source release 0.1.0](https://github.com/fjellgrunn/rust-bridge/tree/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Resume a transfer

Copy a bounded batch, save the checkpoint and retry from that point. Compare complete keys and values at the destination. Only undo writes that still match what the transfer wrote. Check application query results separately from record equality.

**Public API** · `plan`, `advance`, `verify`, `rollback`, `pack`, `unpack`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-bridge = { git = "https://github.com/fjellgrunn/rust-bridge", rev = "da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461" }
```

[API reference](https://getfjell.com/item-bridge.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-item-bridge) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-bridge)

**Source release 0.1.0** · [Specification](https://github.com/fjellgrunn/specification) · [Conformance](https://github.com/fjellgrunn/conformance) · [Playbook](docs/playbooks.md) · [Agent guide](AGENTS.md) · [TypeScript](https://github.com/fjellgrunn/bridge) · [Python](https://github.com/fjellgrunn/python-bridge)

## Run locally

Rust 1.89+ with Cargo and a system linker. Git is required for pinned source dependencies. Run at the repository root.

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo
```

```rust
use fjell_bridge::{Store, SQLiteStore, plan, advance, verify};
let mut store = SQLiteStore::open(":memory:", "demo/ledger")?;
let transfer = plan(&d, &source, &store.read()?)?;
let mut state = advance(&transfer, &mut store, None, 2)?;
while state["complete"] != true {
    state = advance(&transfer, &mut store, Some(&state), 2)?;
}
let report = verify(&transfer, &store.read()?)?;
```

SQLite is opt-in. `cargo run --locked --features sqlite --example catalog`
uses the bundled SQLite driver. [The default example](examples/demo.rs)
works without a native driver.

## Verify stored data and query results

1. Read a single consistent, authorized source snapshot. Validate `domain` and
   the full owner and reference graph. `pack` nests Items by immediate owner.
   `unpack` rejects a misplaced child even when its original key is intact.
2. Call `plan` with the target's read-only head. Review `create`, `keep`,
   `conflicts` and `atomicFrom`. Identity lists use full, typed key tokens.
   Equal records are retained. Any conflict blocks the entire operation.
3. Persist the original plan securely. `advance` adds at most the given number of
   Items in dependency order, checks the target revision and reads back the
   exact result. Persist each progress object beside its plan. A cycle and
   anything blocked behind it form one final group. `ATOMIC` means the group
   does not fit in this batch. All committed prefixes are closed snapshots.
4. `verify` compares complete source records and pre-existing unrelated target
   records. Check independent [application contracts](https://github.com/fjellgrunn/contracts)
   before switching consumers. Never delete a source as a side effect.
5. `rollback` restores the base under the same conditional write rule. An
   intervening writer, even one that wrote the same values, invalidates the
   receipt. Rollback needs a receipt, even for a plan with no creates.
   Restoring changed data also advances the target revision. A verified
   no-op leaves the revision alone. Integral JSON counts such as `1.0`
   are accepted on resume. Strings, booleans and fractions are rejected.

## Adapter contract and limits

Use an isolated namespace for each authority, tenant, domain and version.
`read` returns `{scope, revision, items}` from a single snapshot.
`commit(scope, revision, items)` must check the bound scope and generation and
replace exactly that namespace in one atomic operation. It returns a fresh,
never reused generation or absence on a mismatch. Other failures propagate.
Every writer must use the same protocol. Echoing a generation after an
unconditional write does not provide this guarantee.

This preview materializes the complete bounded dataset, including the base,
in memory. Each checkpoint replaces the namespace as a transaction. Use
dedicated staging stores. Large online migrations, change streams, arbitrary
database table layouts and cross-store atomicity are outside this profile.
Private plans contain full records. Receipts and plans must come from a
trusted journal. Treat missing acknowledgments and readback errors as
indeterminate. Inspect the durable target and replan, preserving any records
already present. A fresh plan cannot claim ownership of an earlier write.

## Interoperate

All three languages use the same version 1 wire plan, receipt, nested document
and SQLite staging tables. A header stores the current revision. Each row
stores its complete identity, ordinal and original JSON. Positions provide
stable iteration, while keys determine equality. See the [three-process
relay](https://github.com/fjellgrunn/conformance/blob/main/relay.py).
The resume programs take a trusted local journal on stdin and a disposable
SQLite path. They never contact a production service.

The synthetic Cup and Ledger records are adapted from [example-team](https://github.com/fjellgrunn/example-team/tree/785acd728d555d5a5e91841f5bb22b3ba64e72cc/fixtures) under Apache-2.0.
