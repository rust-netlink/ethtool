# Plan: mid-level set API and parsed API

## Goal

Add complete mid-level set support first, then build the parsed/typed API
on top of it. The raw `EthtoolMessage` path must remain available and
lossless.

## Milestone 1: mid-level set API support

Add set operations before any parsed set types depend on them.

### Upstream packet prerequisite

In `netlink-packet-ethtool`:

- Add the missing set commands and command IDs: `FeatureSet`, `RingSet`,
  `CoalesceSet`, `LinkModeSet`, and `FecSet`.
- Add any missing set-reply commands if the kernel UAPI defines them.
- Verify the existing attributes cover the set payloads; add missing
  request attributes where needed.
- Add emit and parse tests using captured kernel set requests and replies.

### Builder and request API

In this crate:

- Add command markers and builders: `EthtoolFeatureSet`,
  `EthtoolRingSet`, `EthtoolCoalesceSet`, `EthtoolLinkModeSet`, and
  `EthtoolFecSet`.
- Extend `AttrScope::from_cmd()` and `header_attr()` for every new set
  command.
- Add typed setters for all kernel-accepted writable attributes. Reject
  or omit read-only reply-only attributes from builders.
- Add request types with the existing pattern:
  - `EthtoolFeatureSetRequest`
  - `EthtoolRingSetRequest`
  - `EthtoolCoalesceSetRequest`
  - `EthtoolLinkModeSetRequest`
  - `EthtoolFecSetRequest`
- Add `set()` methods to the corresponding subsystem handles.
- Support `execute()` and `execute_with_reply()` and `set_flags()` where
  relevant. Feature set needs optional-reply support.
- Keep request command validation and deterministic attribute ordering
  consistent with the existing pause and channel set APIs.

### Tests and acceptance criteria

- Builder tests cover replacement semantics, attribute order, and
  read-only filtering.
- Captured packet tests verify every new request can be emitted and
  parsed back byte for byte.
- Integration tests cover one query and one set per subsystem, using
  `lo` where possible and skipping netdevsim tests when unavailable.
- Public API compile tests include all new set builders and requests.
- `cargo test` and examples pass after this milestone, with no parsed
  API changes yet.

## Milestone 2: parsed API foundations

Build shared infrastructure before adding subsystem parsed types.

### Shared interface header

- Add a public `EthtoolInterfaceHeader` type with interface name, index,
  header flags, and retained unknown header attributes.
- Provide parsing from `EthtoolHeaderAttr` slices and from a raw
  `EthtoolMessage`.
- Use this type in all parsed subsystem structs instead of repeating
  name/index extraction.
- Refactor `EthtoolPauseParsed` to use it. This is a small API break,
  acceptable before 1.0.

### Losslessness and parsing contract

- Decide and document the normal query API contract. Keep raw
  `execute()` returning `EthtoolMessage` streams as the lossless path,
  and make parsed access explicit, or add a raw path if `execute()` is
  retyped.
- Parsed types retain unknown attributes or the source message so they
  do not silently drop future kernel data.
- Validate the message command when parsing; use `TryFrom` or a fallible
  `parse()` helper instead of silently accepting the wrong command.
- Shared `build()` helpers validate interface name/index using the same
  ALTIFNAMSIZ and NUL-byte rules as pause.
- Document that `build()` emits only writable `Some` fields and ignores
  read-only values and unknown retained attributes.

### Query convenience

- Add `dump()` to query handles whose requests have no required
  parameters so the common case is `handle.feature().dump().execute()`.
  Module EEPROM requires explicit offset, length, page, and I2C address,
  so it keeps using its builder with `get()`.
- Consider matching `get_by_name()` and `get_by_index()` helpers while
  keeping the message-taking `get()` for header flags and advanced use.
- Add `dump()` for pause as well, replacing only the low-level
  construction step while keeping the existing async helpers working.

## Milestone 3: parsed types and build methods

Add parsed types in this order, reusing the shared header and parsing
rules from milestone 2.

1. `EthtoolChannelParsed` with `From`/`parse` and `build()`, because
   channel set already exists.
2. `EthtoolRingParsed` with `build()` using the new ring set API.
3. `EthtoolFecParsed` with `build()` emitting only writable modes/auto;
   active mode and stats stay read-only.
4. `EthtoolCoalesceParsed` with `build()` emitting only `Some` writable
   fields.
5. `EthtoolLinkModeParsed` with `build()` emitting writable
   configuration fields and excluding peer/state read-only fields.
6. `EthtoolFeatureParsed` with `build()` for the wanted bitset and
   read-only hw/active/nochange fields excluded. Preserve bitsets and
   unknown bit data rather than flattening to names.

For each subsystem:

- Use `#[non_exhaustive]`, `Default`, public `Option` fields, and the
  same read-only/writable distinction as pause.
- Add captured-reply tests for parsing and captured-request tests for
  `build()`.
- Verify lossless unknown attribute retention.
- Decide whether `tsinfo` and `module_eeprom` get read-only parsed types
  or are documented as raw-only. Channel must be included; the others
  should not be left as accidental omissions.

## Milestone 4: high-level API consistency

- Decide whether parsed query methods live on `EthtoolHandle` (matching
  `get_pause()` / `dump_pause()` / `apply_pause()`) or on subsystem
  handles, then provide consistent `get_*` and `dump_*` parsed helpers
  for supported query subsystems and `apply_*` helpers for writable
  subsystems.
- Make sure `dump()` and parsed helpers do not create contradictory
  return types for the same request.
- Update examples with one query and one set example per subsystem.
- Update README notes, module docs, and `CHANGELOG` for the 1.0 API.

## Milestone 5: verification and 1.0 readiness

- Run formatting, clippy, unit tests, captured packet tests, public API
  tests, and integration tests.
- Confirm every subsystem has query/set coverage and that netdevsim-only
  tests skip cleanly when unavailable.
- Review all parsed types for unknown-attribute retention and all
  `build()` methods for writable-only behavior.
- Confirm no raw-message functionality was lost and the public API is
  ready for 1.0.
