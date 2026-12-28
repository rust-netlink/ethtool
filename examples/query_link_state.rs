// SPDX-License-Identifier: MIT

use ethtool::EthtoolLinkStateGet;
use futures_util::stream::StreamExt;

fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    let iface_name = std::env::args().nth(1);
    rt.block_on(get_link_state(iface_name.as_deref()));
}

async fn get_link_state(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let message = match iface_name {
        Some(iface_name) => {
            EthtoolLinkStateGet::new_with_name(iface_name).build()
        }
        None => EthtoolLinkStateGet::new().build(),
    };
    let mut link_state_handle = handle.link_state().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = link_state_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{msg:?}");
    }
}
