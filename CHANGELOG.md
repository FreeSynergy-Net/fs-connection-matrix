# Changelog

Version = tag.

## Unreleased

- Changed (breaking, pre-V1 working version, only lightly tested, may change; AI-assisted by Claude Sonnet 5.5): move 6 catch-up PORT: the dependencies leave the git revs and old tags and come from the registry: `fs-message` 0.2, `fs-objects` 0.5.1, `fs-kernel-interfaces` 0.8.6 (the old name `fs-interfaces` goes); a registry config `.cargo/config.toml` names the index; the tests and the example open owned stores (`with_owner`: a store without an owner accepts no write since fs-objects 0.5).

- First slice: legacy `fs-messages-matrix` moved here as crate `fs-connection-matrix` (renamed, nothing else changed; rustfmt reflow of a few lines). 166 test attributes before and after.
