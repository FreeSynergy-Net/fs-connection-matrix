# Open work – fs-connection-matrix

- [ ] Adapt to the message-provider contract and the 0.7.x interfaces (the matrix-sdk move to 0.21.0 is done; the new state field `unavailable_global_profiles` of the SDK is not persisted by our own store).
- [ ] The host fills `Limits` and `Names` from its settings object: today the crate takes a typed value or `Limits::from_json` (it has no toml dependency); wire the host format once the host contract exists.
- [ ] The limiter port: the base (fs-core-connections limiter port) decides every request; four ask points (before fetch, send, plan, each /messages page of gap and check, named by `RequestKind`) get the base port when it exists; `MatrixError::Limited` comes with that head.
- [ ] The new limits rows in `src/limits_tests.rs` and the changed unit tests were only type-checked (`cargo check --tests`), not run; run them in CI.
- [ ] The capability list says "bridge: not built" and the crate assumes one homeserver per account with no bridged rooms or foreign identities; define how bridged rooms and puppet users are treated before any bridge is used.
- [ ] The capability name given to the host (`fs-connection-matrix`) came from the crate name by rename only; check it against the connection naming once the contract exists.
- [ ] Live-server tests (Tuwunel, 33 `#[ignore]`) in their own Linux workflow, skipped on Windows with a reason; the helper script starts a local Tuwunel container.
- [ ] Not a module yet: implement the ONE module trait or extend a base (CLAUDE.md §7a.5) after the provider contract exists.
- [ ] Files over 200 lines (check_rust_rules warnings, 4): split when touched.
- [ ] Move the first-slice branch to `main` after review.
- [ ] 21.12. Matrix connection move from legacy messages · Move fs-messages-matrix (10,517 lines, matrix-sdk pinned to 0.19.1) after reading the cooperation plan and the connection contract; limits profile, no bridge assumptions
- [x] 23.12. Move 6 catch-up done as a port (registry deps fs-message 0.2, fs-objects 0.5.1, fs-kernel-interfaces 0.8.6; owned stores in the tests); the owner of the frozen-repos list was told.
- [ ] The dehydrated-device delete in `src/store/crypto/decorate.rs` (`delete_dehydrated_device_pickle_key`) forwards to the memory store without taking `self.saving` and without journaling, unlike `delete_next_batch_token`: make it journal the same way, or document why a delete of this key needs no journal entry.
- [ ] 31.12.2026: `main` still builds against the frozen `fs-crates` index (`.cargo/config.toml`) and against frozen crates (`fs-kernel-interfaces`, `fs-kernel-decision`, `fs-kernel-formats`, `fs-kernel-registry`, `fs-kernel-risk`, `fs-kernel-storage`, `fs-kernel-types`, `fs-types`, `fs-object-model`, `fs-message`, `fs-module-message-contract`). The frozen-dependency gate is green only because of that: on the sparse `Repository` index it names those crates red (checked: the same lock with the sparse source lines is red in exactly them). The move-6 port (the crate's construction sites onto the new `fs-core-*` crates) lifts both: it carries the switch to the sparse index and the lock made from that index. No tag and no release from this repository before that port; no further head lands on the old index except the port.
- [ ] 31.12.2026: the public fields `request_timeout` and `timeline_limit` of the account are not checked by `connect`: route them through `Limits` only (one source, validated). Part of the migration onto the core line (no fix before it).
- [ ] 31.12.2026: `names.rs` carries the doc line "Pattern: none, but not allowed by section 2": give it a real pattern line (Value object) as the rules ask. Part of the migration onto the core line (no fix before it).

- [ ] Onto the core line (an item of fs-core-connector, fs-core-value types) when the outside connections are unparked. Until then no fixes, no pins, no release; the frozen-dependency gate is red by design (plan rule 4).
