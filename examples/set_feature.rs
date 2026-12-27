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
    rt.block_on(set_feature(link_name));
}

async fn set_feature(iface_name: &str) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let result = handle
        .feature()
        .set(iface_name)
        .feature("tx-checksum-ip-generic", true)
        .execute()
        .await;

    match result {
        Ok(unapplied) if unapplied.is_empty() => {}
        Ok(unapplied) => panic!("the driver refused {unapplied:?}"),
        Err(error) => panic!("{error:?}"),
    }
}

fn usage() {
    eprintln!(
        "usage:
    cargo run --example set_feature -- <link name>"
    );
}
