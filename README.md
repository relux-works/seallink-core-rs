# SealLink client core · Rust

A native client may restore a profile from a different operator. Before applying a response it needs to know whether the operator answered the original question. This crate implements that first correlation step. It is an early SDK prototype. Publishing to crates.io is disabled.

## Implemented surface

`Query::correlate` compares typed network, genesis, registration outpoint, actor, evaluation point E and observation horizon H. Both positions carry their block hashes. The function checks the safe integer bound, ordering and agreement of heights with hashes. Missing evidence and mismatched inputs have distinct local errors. A match gives **no authorization**. A caller must still verify registration history, active-chain membership, freshness, signatures, revocations and subject continuity.

Reference baseline — [SealLink draft.29 through PR 3](https://github.com/relux-works/seallink-spec/tree/9abfe735c417efbc908a0e4c7a40f26bf2eabf57), SPEC-02 §1 and SPEC-03 §10. The design follows Swarma's [authority boundary](https://github.com/relux-works/swarma-docs/blob/dac2201adb3e956685cd67d5c5cf10c04986401d/book/ru/06-granty.md) and [independent retrieval model](https://github.com/relux-works/swarma-docs/blob/dac2201adb3e956685cd67d5c5cf10c04986401d/book/ru/27-socialnyj-sloj.md). The pinned SealLink specification owns wire semantics.

## Native architecture

| Component | Input → output | Responsibility |
|---|---|---|
| Observation | Pinned request and supplied context → match or mismatch | Implemented here. No I/O or clock access. |
| Evidence provider | Typed payload ID or immutable address → bounded candidates and source | Planned. Preserve provider identity and exact bytes. Support switching origins and cancellation. |
| Verifier | Request, policy, evidence and chain → typed status, horizons and causes | Planned. Keep historical queries read-only and distinguish unavailable evidence from authenticated closure. |
| Wallet | Explicit user intent → unsigned plan → verified result | Planned. Host holds key handles, controls sponsorship, signing prompts, rotation and recovery. |
| Bindings | Typed records → Swift and Kotlin values | Planned. Package a Swift module with XCFramework and Kotlin AAR. Preserve stable error codes and byte widths. |

The first binding milestone exports the observation example on iOS and Android. Keep cancellation, memory ownership and offline restoration in the binding tests. Product-specific relationships, screens and local trust policy belong to consumers such as [Staya](https://github.com/relux-works/staya).

## Tools

With stable Rust and rustfmt, run from this directory. The example uses only synthetic inputs and no registry dependencies.

```sh
cargo fmt --all --check
cargo check --offline --locked --all-targets
cargo run --offline --locked --example observations
cargo doc --offline --locked --no-deps
```

The first two commands check formatting and compilation. The example checks matching, missing, wrong-chain, different registration, changed actor and replaced block observations. Rustdoc writes `target/doc/seallink_core/`. CI repeats these commands.

## Qualification boundary

A future independent implementation must track its sources and exercise published positive and negative vectors without calling the Python or Go verifier. This prototype has no clean-room, PQ, SPV or custody qualification. Advance the pinned revision only with reviewed evidence of compatibility and migration.
