# Rust crate for Linux ethtool netlink management

This crate provides methods to query and configure Linux network interface
settings through the ethtool generic netlink protocol.

## Notes

- Build requests with a command-specific message builder such as
  `EthtoolPauseGet`, pass the built `EthtoolMessage` to a subsystem handle,
  and call `execute()`.
- Query builders without `dev_name()` or `dev_index()` generate dump
  requests. Builders with an interface target generate a single-interface
  request.
- Query `execute()` methods return a fallible stream of
  `EthtoolMessage` values and remain the lossless low-level path. Most set
  `execute()` methods return `Result<(), EthtoolError>`; the name-based
  feature set builder returns the requested features the kernel reports as
  not applied.
- Set requests with an optional kernel reply provide `execute_with_reply()`,
  which returns `Result<Option<EthtoolMessage>, EthtoolError>`. `execute()`
  discards the optional reply. All subsystem set commands have message
  builders, request objects, and handle `set()` methods.
- `handle.feature().set("eth0")` starts a builder that changes features by
  the name `ethtool -k` shows, for example
  `handle.feature().set("eth0").feature("tls-hw-tx-offload", true).execute()`.
  Like `ethtool -K`, it reads the changeable features first, so an unknown or
  fixed feature fails with `EthtoolError::InvalidInput` before sending the set
  request. It returns the requested features the driver reports as not
  applied. Passing a prepared `EthtoolMessage` to `set()` remains available as
  the raw request path.
- Query handles whose requests need no extra parameters provide `dump()`
  for all-interface requests, for example
  `handle.feature().dump().execute()`. Module EEPROM requests need explicit
  read parameters, so build them with `EthtoolModuleEepromGet` and pass them
  to `get()`.
- Parsed `get_*()` and `dump_*()` helpers are available on `EthtoolHandle`
  for pause, channel, feature, ring, coalesce, link mode, link state, FEC,
  and timestamping information; writable subsystems also provide
  `apply_*()`. `EthtoolModuleEepromParsed` parses raw module EEPROM replies.
  Parsed configuration types implement `TryFrom<EthtoolMessage>` and retain
  unknown attributes losslessly in `other_attrs`.
- Parsed `build()` methods on writable configuration types emit only
  writable fields holding `Some`, so read-only and unknown attributes are
  not sent back to the kernel. Timestamping information, link state, and
  module EEPROM parsed types are read-only and do not provide `build()`.
- `EthtoolInterfaceHeader` provides the shared interface name, index,
  flags, and unknown header attributes for parsed types and raw replies.
- Handles are cheap to clone and do not require `&mut self`.
- Request execution validates that the message command matches the handle.
- Packet types such as `EthtoolMessage`, `EthtoolAttr`, and
  `EthtoolHeaderAttr` come from `netlink-packet-ethtool` and are re-exported
  from the crate root (also available as `ethtool::packet_ethtool`).
  `EthtoolBitset::iter_bits()` yields resolved `(index, name, value)` bits
  from verbose and compact bitsets, treating empty names as absent and
  applying no-mask semantics.
- `new_connection()` and `new_connection_with_socket()` return the raw
  `netlink-proto` connection (`Connection<RawGenlMessage, S>`) and a
  `NetlinkMessageStream` yielding `NetlinkMessage<RawGenlMessage>` as the
  low-level escape hatch. The upstream types are re-exported as
  `ethtool::genl` and `ethtool::proto`; typed ethtool operations go through
  `EthtoolHandle`.
- `EthtoolMessageBuilder::header_flags()` accepts `EthtoolHeaderFlags` to
  request verbose bitsets or other ethtool header flags. Without it, replies
  use the kernel's default representation.
- Parsed configuration types are `#[non_exhaustive]`. Build one with
  `Default::default()` and assign the required properties.
- A property holding `None` is not emitted by `build()`, so the kernel keeps
  its current value.
- Read-only fields such as pause statistics, ring maximums, feature active
  bitsets, link peer/state fields, and FEC active mode are ignored when
  building a set request.

The examples require `CAP_NET_ADMIN`. Build them as a normal user and run
the binaries with `sudo`:

```bash
cargo build --examples
sudo ./target/debug/examples/get_pause_conf
```

## Query

```rust,no_run
use ethtool::new_connection;

#[tokio::main]
async fn main() -> Result<(), ethtool::EthtoolError> {
    let (connection, handle, _) = new_connection().unwrap();
    tokio::spawn(connection);

    let config = handle.get_feature("lo").await?;
    println!("{config:?}");

    let configs = handle.dump_feature().await?;
    println!("got {} feature replies", configs.len());
    Ok(())
}
```

Raw replies remain available through the subsystem handles:

```rust,no_run
use ethtool::{new_connection, EthtoolFeatureGet};
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), ethtool::EthtoolError> {
    let (connection, handle, _) = new_connection().unwrap();
    tokio::spawn(connection);

    let message = EthtoolFeatureGet::new_with_name("lo").build();
    let mut replies = handle.feature().get(message).execute();
    while let Some(reply) = replies.next().await {
        println!("{:?}", reply?);
    }
    Ok(())
}
```

- [get or dump pause configuration](examples/get_pause_conf.rs)
- [query features](examples/query_features.rs)
- [query link modes](examples/query_link_mode.rs)
- [query link state](examples/query_link_state.rs)
- [query rings](examples/query_rings.rs)
- [query coalesce](examples/query_coalesce.rs)
- [query timestamping information](examples/query_tsinfo.rs)
- [query FEC](examples/query_fec.rs)
- [query channels](examples/query_channels.rs)
- [query module EEPROM](examples/query_eeprom.rs)

## Set

- [apply pause configuration](examples/apply_pause_conf.rs)
- [set channel count](examples/set_channel_count.rs)
- [set features](examples/set_feature.rs)
- [set link modes](examples/set_link_mode.rs)
- [set ring size](examples/set_ring_size.rs)
- [set coalescing](examples/set_coalesce.rs)
- [set FEC](examples/set_fec.rs)
