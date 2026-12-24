// SPDX-License-Identifier: MIT

use std::env;

use ethtool::EthtoolRingParsed;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        usage();
        return;
    }
    let link_name = &args[1];
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    rt.block_on(set_ring_size(link_name));
}

async fn set_ring_size(iface_name: &str) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let mut config = EthtoolRingParsed::default();
    config.header.iface_name = Some(iface_name.to_string());
    config.rx = Some(512);
    if let Err(error) = handle.apply_ring(config).await {
        panic!("{error:?}");
    }
}

fn usage() {
    eprintln!(
        "usage:
    cargo run --example set_ring_size -- <link name>"
    );
}
