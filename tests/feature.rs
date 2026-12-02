// SPDX-License-Identifier: MIT

//! Query test for the feature subsystem.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolCmd, EthtoolFeatureAttr, EthtoolFeatureGet,
    EthtoolHeader,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_features_lo() {
    let handle = common::connect().await;
    let message = EthtoolFeatureGet::new_with_name("lo").build();
    let mut stream = handle.feature().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a feature reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];

    assert_eq!(ethtool_msg.cmd, EthtoolCmd::FeatureGetReply);
    assert!(ethtool_msg.nlas.len() > 1);
    assert_eq!(
        ethtool_msg.nlas[0],
        EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
            EthtoolHeader::DevIndex(1),
            EthtoolHeader::DevName("lo".into())
        ]))
    );
}
