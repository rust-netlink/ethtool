// SPDX-License-Identifier: MIT

use ethtool::EthtoolCoalesceGet;
use futures_util::stream::StreamExt;

// Once we find a way to load netsimdev kernel module in CI, we can convert this
// to a test
fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    rt.block_on(get_coalesce(None));
}

async fn get_coalesce(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let message = match iface_name {
        Some(iface_name) => {
            EthtoolCoalesceGet::new_with_name(iface_name).build()
        }
        None => EthtoolCoalesceGet::new().build(),
    };
    let mut coalesce_handle = handle.coalesce().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = coalesce_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{msg:?}");
    }
}
