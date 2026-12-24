// SPDX-License-Identifier: MIT

//! Query test for the link mode subsystem.

mod common;

use ethtool::{EthtoolCmd, EthtoolLinkModeGet, EthtoolLinkModeSet};
use futures_util::stream::StreamExt;

#[tokio::test]
// CI container normally have a veth for external communication which support
// link modes of ethtool.
async fn query_link_modes_dump() {
    let handle = common::connect().await;
    let message = EthtoolLinkModeGet::new().build();
    let mut stream = handle.link_mode().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a link mode reply"));
    }

    assert!(!msgs.is_empty());
    let ethtool_msg = &msgs[0];
    println!("ethtool_msg {ethtool_msg:?}");

    assert_eq!(ethtool_msg.cmd, EthtoolCmd::LinkModeGetReply);
    assert!(ethtool_msg.attrs.len() > 1);

    let parsed = handle
        .dump_link_mode()
        .await
        .expect("failed to parse link mode configurations");
    assert!(!parsed.is_empty());
}

#[tokio::test]
async fn set_link_mode_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!(
            "skipped set_link_mode_netdevsim: netdevsim is not available"
        );
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolLinkModeSet::new_with_name(&iface_name)
        .autoneg(false)
        .build();
    if let Err(err) = handle.link_mode().set(message).execute().await {
        if common::is_skippable(&err) {
            eprintln!("skipped set_link_mode_netdevsim: {err}");
            return;
        }
        panic!("failed to set link mode: {err}");
    }
}
