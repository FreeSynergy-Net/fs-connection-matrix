# Open work – fs-connection-matrix

- [ ] Adapt to the message-provider contract and the 0.7.x interfaces and move to matrix-sdk 0.20 in one upgrade commit.
- [ ] Limits are fixed numbers in code: requests per call and per operation (8 and 16), retries (3), page sizes and events per fetch (100, 500, 20 pages, 8 empty pages), pending events (256 events, 1 MiB, 64 KiB per event), room checks (64), gaps per room (8), given-up and away lists (32, 256), echo memory (4096), members checked (500), journal fold (512), default timeline limit (100), default request timeout (30 s). Move them into a limits profile read at start (named data, stricter only for security floors) and add the limiter hook.
- [ ] Hard-coded text and address rules: the user agent `FreeSynergy.Messenger`, the capability name and the plain-HTTP-only-for-loopback rule (`localhost`, `127.0.0.1`, `[::1]`). Keep the loopback rule as a security floor; the rest becomes data.
- [ ] The capability list says "bridge: not built" and the crate assumes one homeserver per account with no bridged rooms or foreign identities; define how bridged rooms and puppet users are treated before any bridge is used.
- [ ] The capability name given to the host (`fs-connection-matrix`) came from the crate name by rename only; check it against the connection naming once the contract exists.
- [ ] Live-server tests (Tuwunel, 33 `#[ignore]`) in their own Linux workflow, skipped on Windows with a reason; the helper script starts a local Tuwunel container.
- [ ] Not a module yet: implement the ONE module trait or extend a base (CLAUDE.md §7a.5) after the provider contract exists.
- [ ] Files over 200 lines (check_rust_rules warnings, 4): split when touched.
- [ ] Move the first-slice branch to `main` after review.
- [ ] 21.12. Matrix connection move from legacy messages · Move fs-messages-matrix (10,517 lines, matrix-sdk pinned to 0.19.1) after reading the cooperation plan and the connection contract; limits profile and limiter hook, no bridge assumptions
- [ ] 23.12. Move 6 catch-up is not a pin round here: this repo depends by git rev on `fs-message` (fs-module-message 0.0.1, frozen core) and by git tag on the old names `fs-objects` 0.0.6 / `fs-interfaces` 0.0.27. It moves to the registry (`fs-kernel-types` 0.2.5, `fs-kernel-interfaces` 0.8.6, `fs-objects` 0.5.1) together with the switch to the message contract crate (fs-module-message 0.2) as a port with its own rows, after the message natives release; then `fs-release pin-deps` for the minimums.
