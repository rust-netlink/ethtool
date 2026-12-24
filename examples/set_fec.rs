// SPDX-License-Identifier: MIT

use std::env;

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
    rt.block_on(set_fec(link_name));
}

async fn set_fec(iface_name: &str) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let mut config = handle.get_fec(iface_name).await.unwrap();
    config.auto = Some(false);
    if let Err(error) = handle.apply_fec(config).await {
        panic!("{error:?}");
    }
}

fn usage() {
    eprintln!(
        "usage:
    cargo run --example set_fec -- <link name>"
    );
}
