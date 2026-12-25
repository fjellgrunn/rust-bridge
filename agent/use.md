# Transfer in Rust · fjell-bridge 0.1.0

A transfer has at least three possible outcomes for each address. It can be absent, identical or occupied by different content.

## Check the fit

Use a direct copy for a single disposable value if there is no existing destination state to reconcile.

A receipt records checked progress. It cannot supply a cross-store transaction, freeze concurrent writers or authorize source deletion.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-bridge/tree/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461). Use the matching guide as an external reference.

Use a checked source revision and its lockfile. A version label alone does not establish registry availability.

## Start with the public surface

`plan`, `advance`, `verify`, `rollback`, `pack`, `unpack`

Implement the Store contract for a bounded transfer. Exercise the MemoryStore first. Persist a packed receipt at a successful boundary, resume and test a conflicting edit before rollback.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-bridge/blob/da60bc9d9f63d5e2fbe381dc55b13f2afc9cf461/tests/transfer.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Plan against a closed source snapshot and an isolated destination. Apply a bounded step, retain its receipt and resume in a second process.

Keep application policy separate from what a library demonstrates. A new record appears once. A matching existing record is preserved. Verification shows the same complete identities and content. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-bridge manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Plan against a closed source snapshot and an isolated destination. Apply a bounded step, retain its receipt and resume in a second process. First propose a failing check. Place a different amount at one destination address, then try a rollback after an independent edit. Stop at a conflict and preserve the outside edit. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Report planned, kept, written and conflicting counts, receipt verification and which records a rollback is still allowed to change.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
