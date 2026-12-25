# Source map · fjell-bridge 0.1.0

Check `fjell-bridge` in Cargo.lock. The default crate name in source is `fjell_bridge`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`plan`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L129) · declaration
- [`advance`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L249) · declaration
- [`verify`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L285) · declaration
- [`rollback`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L271) · declaration
- [`pack`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L306) · declaration
- [`unpack`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/src/lib.rs#L328) · declaration

Implement the Store contract for a bounded transfer. Exercise the MemoryStore first. Persist a packed receipt at a successful boundary, resume and test a conflicting edit before rollback.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`document_and_wrong_parent`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L8)
- [`memory`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L58)
- [`sqlite`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L63)
- [`compare_and_swap`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L100)
- [`cycles`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L130)
- [`resume_old_integral_plan`](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs#L149)

The [reference file](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs) comes from `da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461`. Its SHA-256 is `17ee8aa57676e700b33c048dff15cf82cd1abb69bfd6a83412db5bd83967c730`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Place a different amount at one destination address, then try a rollback after an independent edit. Stop at a conflict and preserve the outside edit.

[Run the source checks](verify.md) · [Plan an integration](use.md)
