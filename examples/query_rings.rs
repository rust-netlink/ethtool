// SPDX-License-Identifier: MIT

use ethtool::EthtoolRingGet;
use futures_util::stream::StreamExt;

// Once we find a way to load netsimdev kernel module in CI, we can convert this
// to a test
fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    rt.block_on(get_ring(None));
}

async fn get_ring(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let message = match iface_name {
        Some(iface_name) => EthtoolRingGet::new_with_name(iface_name).build(),
        None => EthtoolRingGet::new().build(),
    };
    let mut ring_handle = handle.ring().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = ring_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{msg:?}");
    }
}
