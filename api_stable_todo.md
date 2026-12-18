# API stability review for 1.0.0-rc1

This review covers public API decisions and behavior that should be settled
before publishing `1.0.0-rc1`. Additive APIs and documentation-only work
are listed separately.

## Compared with `wl-nl80211`

- [ ] Normalize connection constructor errors. `wl-nl80211` returns its
  crate error from every connection constructor, while
  `new_connection()` and `new_connection_with_socket()` currently return
  `GenetlinkError` directly. Returning `EthtoolError` would stop exposing
  a separate constructor error surface.
- [ ] Decide whether to add generic-netlink multicast monitor support
  before rc1 or explicitly defer it. The ethtool family has an
  `ETHTOOL_MCGRP_MONITOR` group, but there is no multicast connection or
  group API comparable to `wl-nl80211`.
- [ ] Add public API compile tests like `wl-nl80211`: verify that public
  dependency paths are re-exported, public request/builder types are
  nameable, and connection constructors retain their documented error
  type.
- [ ] Settle generic attribute builder semantics. `wl-nl80211` provides
  `replace()`, `append()`, and `remove()` with deterministic sorting by
  attribute kind. Ethtool only has `append_nla()`, so repeated typed
  builder calls can emit duplicate attributes and order follows call
  order.
- [ ] Standardize public dependency aliases across sibling crates.
  `wl-nl80211` exports `genl`, `packet_core`, `packet_generic`,
  `packet_nl80211`, `proto`, and `sys`. Ethtool uses `genetlink` for the
  same generic-netlink crate. Renaming this alias after rc1 is breaking.
- [ ] Decide whether setter execution should be consistent across all
  generic-netlink crates. Ethtool and `rtnetlink` return
  `Result<(), Error>` from setters; many `wl-nl80211` mutating requests
  return a reply stream instead.

Patterns to retain from the current ethtool API:

- All handles and subsystem accessors take `&self`.
- Request types are consistently `Clone + Debug + #[must_use]`.
- The connection notification receiver is wrapped in
  `NetlinkMessageStream`.
- `EthtoolError::RequestFailed` retains the original `GenetlinkError`
  source.

## Release-blocking decisions

- [ ] Decide whether to normalize UAPI acronym naming before rc1.
  Current public names mix styles: `EthtoolModuleEEPROMGet`,
  `EthtoolTsInfoGet`, `EthtoolFecGet`, `EthtoolLinkModeGet`, and
  `EthtoolMessage`. Renaming after rc1 is a breaking change.
- [ ] Decide whether raw generic-netlink types remain part of the
  low-level escape hatch. `NetlinkMessageStream` still yields
  `NetlinkMessage<RawGenlMessage>`, and `new_connection_with_socket()`
  returns a `Connection<RawGenlMessage, S>`. The upstream crates are now
  re-exported, but the raw types still freeze the transport model.
- [ ] Decide whether `EthtoolMessageBuilder::append_nla()` remains public.
  It permits attributes from the wrong subsystem and duplicate attributes.
  It is useful as an advanced escape hatch but cannot be hidden after rc1
  without a breaking change.
- [ ] Decide whether builders for set operations must reject a missing
  device target in `build()`. Current builders are infallible and let the
  kernel reject `pause()` or `channel()` set messages without a target.
- [ ] Decide whether `EthtoolBit`, `EthtoolBitset`, and related types keep
  public fields. These fields are convenient for constructing set requests
  but prevent adding invariants without a breaking change.
- [ ] Decide whether `InvalidInput(String)` and `Bug(String)` should remain
  stringly typed. `RequestFailed(GenetlinkError)` is now structured, but a
  later structured-input-error migration will be breaking.

## API additions to settle

- [ ] Add `set()` support and command builders for features, link modes,
  rings, coalesce, FEC, timestamping, and EEE. The kernel supports these
  writes, but the crate currently exposes only pause and channel set.
- [ ] Add parsed configuration and apply support for the remaining set
  operations, following the pause pilot. This is additive.
- [ ] Add high-level get wrappers for subsystems other than pause, or
  document that low-level query requests return `EthtoolMessage`. This is
  additive.
- [ ] Add `Display` implementations for commands and modes where textual
  output is useful. This is additive.

## Protocol and coverage gaps

- [ ] Add captured-packet coverage for module EEPROM replies. This needs SFP
  hardware.
- [ ] Add captured-packet coverage for non-empty link-mode `Ours` and
  `Peer` bitsets. Available virtual NICs do not report them.
- [ ] Add captured-packet coverage for timestamps TX types and RX filters.
  Available virtual NICs do not report them.
- [ ] Add captured-packet coverage for pause storm events. netdevsim does
  not report them.
- [ ] Compact bitsets retain raw words and have no bit-name table. Callers
  cannot resolve compact feature names without a separate mapping.
- [ ] Add typed coverage for current attributes still represented as
  `Other`: header PHY index, ring RX push and buffer/HDS fields, TSInfo
  statistics and hardware timestamp provider fields, and FEC statistics
  histogram.

## Integration and release checks

- [ ] Update `Cargo.toml` to `1.0.0-rc1` and add the matching
  `CHANGELOG` entry as the final release step, after API cleanup.
- [ ] Mark every example and integration test as requiring
  `tokio_socket` in `Cargo.toml`; otherwise a no-default-features
  all-targets build cannot compile them.
- [ ] Add repository and rust-version metadata to `Cargo.toml`.
- [ ] Add a checked public API snapshot or semver-checks job so the rc API
  cannot drift accidentally.
