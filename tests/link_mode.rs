// SPDX-License-Identifier: MIT

//! Query test for the link mode subsystem.

mod common;

use ethtool::{EthtoolCmd, EthtoolLinkModeGet};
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
}
