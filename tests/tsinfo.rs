// SPDX-License-Identifier: MIT

//! Query test for the timestamping subsystem.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolCmd, EthtoolHeaderAttr, EthtoolTsInfoAttr,
    EthtoolTsInfoGet,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_tsinfo_lo() {
    let handle = common::connect().await;

    // The loopback interface provides software timestamping.
    let message = EthtoolTsInfoGet::new_with_name("lo").build();
    let mut stream = handle.tsinfo().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a timestamping reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::TsInfoGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::TsInfo(EthtoolTsInfoAttr::Header(headers)) => {
            assert!(
                headers.contains(&EthtoolHeaderAttr::DevName("lo".to_string())),
                "unexpected timestamping header {headers:?}"
            );
        }
        nla => panic!("unexpected first timestamping attribute {nla:?}"),
    }

    let parsed = handle
        .get_tsinfo("lo")
        .await
        .expect("failed to parse timestamping capabilities");
    assert_eq!(parsed.header.iface_name.as_deref(), Some("lo"));
    assert!(parsed.timestamping.is_some());

    let dumped = handle
        .dump_tsinfo()
        .await
        .expect("failed to dump timestamping capabilities");
    assert!(!dumped.is_empty());
}
