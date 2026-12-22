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
  `EthtoolMessage` values. Set `execute()` methods return
  `Result<(), EthtoolError>`.
- Set requests with an optional kernel reply provide `execute_with_reply()`,
  which returns `Result<Option<EthtoolMessage>, EthtoolError>`. `execute()`
  discards the optional reply.
- Only pause provides parsed configuration helpers (`get_pause()`,
  `dump_pause()`, and `apply_pause()`). Other subsystems use low-level
  query and set requests; their query replies are `EthtoolMessage` values
  whose attributes are exposed through `EthtoolAttr`.
- Handles are cheap to clone and do not require `&mut self`.
- Request execution validates that the message command matches the handle.
- Packet types such as `EthtoolMessage`, `EthtoolAttr`, and
  `EthtoolHeaderAttr` come from `netlink-packet-ethtool` and are re-exported
  from the crate root (also available as `ethtool::packet_ethtool`).
- `new_connection()` and `new_connection_with_socket()` return the raw
  `netlink-proto` connection (`Connection<RawGenlMessage, S>`) and a
  `NetlinkMessageStream` yielding `NetlinkMessage<RawGenlMessage>` as the
  low-level escape hatch. The upstream types are re-exported as
  `ethtool::genl` and `ethtool::proto`; typed ethtool operations go through
  `EthtoolHandle`.
- `EthtoolMessageBuilder::header_flags()` accepts `EthtoolHeaderFlags` to
  request verbose bitsets or other ethtool header flags. Without it, replies
  use the kernel's default representation.
- `EthtoolPauseParsed` is `#[non_exhaustive]`. Build one with
  `Default::default()` and assign the required properties.
- A pause property holding `None` is not emitted by
  `EthtoolPauseParsed::build()`, so the kernel keeps its current value.
- Pause statistics are read-only and are ignored when building a set
  request.

The examples require `CAP_NET_ADMIN`. Build them as a normal user and run
the binaries with `sudo`:

```bash
cargo build --examples
sudo ./target/debug/examples/get_pause_conf
```

## Query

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
- [query rings](examples/query_rings.rs)
- [query coalesce](examples/query_coalesce.rs)
- [query timestamping information](examples/query_tsinfo.rs)
- [query FEC](examples/query_fec.rs)
- [query channels](examples/query_channels.rs)
- [query module EEPROM](examples/query_eeprom.rs)

## Set

- [apply pause configuration](examples/apply_pause_conf.rs)
- [set channel count](examples/set_channel_count.rs)
