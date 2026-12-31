# Changelog

Version = tag.

## Unreleased

- Changed (breaking, pre-V1 working version, only lightly tested, may change; AI-assisted by Claude Sonnet 5.5): move 6 catch-up PORT: the dependencies leave the git revs and old tags and come from the registry: `fs-message` 0.2, `fs-objects` 0.5.1, `fs-kernel-interfaces` 0.8.6 (the old name `fs-interfaces` goes); a registry config `.cargo/config.toml` names the index; the tests and the example open owned stores (`with_owner`: a store without an owner accepts no write since fs-objects 0.5).
- Added: limits profile `Limits` (21 named fields, `Default` = the old constants, no behaviour change), read once when an account is built (`MatrixAccount::with_limits`, `Limits::from_json`). Security fields (requests, retries, fetch and page budgets, pending events and bytes, checks, gaps, given-up and away lists, members checked) may only be stricter than the shipped value; tunable fields (page sizes, echo memory, journal fold, default timeline limit and request timeout) have a documented range; zero is refused. `Names` holds user agent, device name and capability name as data (default as before). The plain-HTTP-only-for-loopback rule stays in code as a security floor.
- Changed: `MatrixAccount::device_name` is now `MatrixAccount::names.device_name`; the cursor methods `plan_gap`, `give_up`, `become_`, `wait_for` and `apply` take the profile; `FsJournal::fold_after` sets the fold count.
- Changed: matrix-sdk family moved from the exact pin `=0.19.1` to `0.21.0` (matrix-sdk, -base, -crypto, -common, -test; licence Apache-2.0); dev-dependencies ruma `0.18` and vodozemac `0.12` as the sdk asks. Our two store decorators forward the new trait method `get_missing_global_profiles` to the memory store, and the crypto decorator journals `delete_next_batch_token` so a deleted token stays gone after a restart; crate recursion limit 256 for the deeper sdk futures.
- First slice: legacy `fs-messages-matrix` moved here as crate `fs-connection-matrix` (renamed, nothing else changed; rustfmt reflow of a few lines). 166 test attributes before and after.
