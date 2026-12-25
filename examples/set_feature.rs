// SPDX-License-Identifier: MIT

use std::env;

use ethtool::{
    EthtoolBit, EthtoolBitset, EthtoolBitsetValue, EthtoolFeatureSet,
};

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

    let wanted = EthtoolBitset::new(
        0,
        EthtoolBitsetValue::Bits {
            bits: vec![EthtoolBit::named("tx-checksum-ip-generic", true)],
            no_mask: false,
        },
    );
    let message = EthtoolFeatureSet::new_with_name(iface_name)
        .wanted(wanted)
        .build();
    if let Err(error) = handle.feature().set(message).execute().await {
        panic!("{error:?}");
    }
}

fn usage() {
    eprintln!(
        "usage:
    cargo run --example set_feature -- <link name>"
    );
}
