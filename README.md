# fs-connection-matrix

The Matrix connection of FreeSynergy: matrix-sdk behind the message module's provider, end-to-end encrypted only, stores over `fs-objects`.

State: first slice, moved unchanged from the legacy `fs-messages-matrix` (fs-messages at fed08d4). Not yet behind the new provider contract and not adapted to the 0.7.x interfaces; no release.

- `crates/fs-connection-matrix`: the crate; its `DESIGN.md` describes the receive rules, stores and tests. Core types come from `fs-module-message` (git rev, dev pin until its next tag); `fs-interfaces` v0.0.27 and `fs-objects` v0.0.6 (old pins). matrix-sdk is pinned exactly (`=0.19.1`).
- Live tests against a Matrix server (Tuwunel) are `#[ignore]` and need that server; they run in their own workflow later.

Parts of this repository are written with the help of AI (Claude, Anthropic); every change is reviewed.
