// SPDX-License-Identifier: MIT

use ethtool::EthtoolTsInfoGet;
use futures_util::stream::StreamExt;

// Once we find a way to load netsimdev kernel module in CI, we can convert this
// to a test
fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    let iface_name = std::env::args().nth(1);
    rt.block_on(get_tsinfo(iface_name.as_deref()));
}

async fn get_tsinfo(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let message = match iface_name {
        Some(iface_name) => EthtoolTsInfoGet::new_with_name(iface_name).build(),
        None => EthtoolTsInfoGet::new().build(),
    };
    let mut tsinfo_handle = handle.tsinfo().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = tsinfo_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{:?}", msg);
    }
}
