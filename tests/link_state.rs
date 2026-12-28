// SPDX-License-Identifier: MIT

//! Query test for the link state subsystem.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolCmd, EthtoolHeaderAttr, EthtoolLinkStateAttr,
    EthtoolLinkStateGet,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_link_state_lo() {
    let handle = common::connect().await;

    // The loopback interface reports its link as always on.
    let message = EthtoolLinkStateGet::new_with_name("lo").build();
    let mut stream = handle.link_state().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a link state reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::LinkStateGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(headers)) => {
            assert!(
                headers.contains(&EthtoolHeaderAttr::DevName("lo".to_string())),
                "unexpected link state header {headers:?}"
            );
        }
        nla => panic!("unexpected first link state attribute {nla:?}"),
    }

    let parsed = handle
        .get_link_state("lo")
        .await
        .expect("failed to parse the link state");
    assert_eq!(parsed.header.iface_name.as_deref(), Some("lo"));
    assert!(parsed.link.is_some());

    let dumped = handle
        .dump_link_state()
        .await
        .expect("failed to dump link states");
    assert!(!dumped.is_empty());
}
