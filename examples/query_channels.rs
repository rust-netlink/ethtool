// SPDX-License-Identifier: MIT

use ethtool::EthtoolChannelGet;
use futures_util::stream::StreamExt;

// Once we find a way to load netsimdev kernel module in CI, we can convert this
// to a test
fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    rt.block_on(get_channels(None));
}

async fn get_channels(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let message = match iface_name {
        Some(iface_name) => {
            EthtoolChannelGet::new_with_name(iface_name).build()
        }
        None => EthtoolChannelGet::new().build(),
    };
    let mut channel_handle = handle.channel().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = channel_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{msg:?}");
    }
}
