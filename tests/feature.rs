// SPDX-License-Identifier: MIT

//! Query test for the feature subsystem.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolBit, EthtoolBitset, EthtoolBitsetValue, EthtoolCmd,
    EthtoolFeatureAttr, EthtoolFeatureGet, EthtoolFeatureSet,
    EthtoolHeaderAttr,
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
    assert!(ethtool_msg.attrs.len() > 1);
    assert_eq!(
        ethtool_msg.attrs[0],
        EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
            EthtoolHeaderAttr::DevIndex(1),
            EthtoolHeaderAttr::DevName("lo".into())
        ]))
    );
}

#[tokio::test]
async fn set_features_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped set_features_netdevsim: netdevsim is not available");
        return;
    };

    let wanted = EthtoolBitset::new(
        0,
        EthtoolBitsetValue::Bits(vec![EthtoolBit::named(
            "tx-checksum-ip-generic",
            true,
        )]),
    );
    let message = EthtoolFeatureSet::new_with_name(&iface_name)
        .wanted(wanted)
        .build();

    let handle = common::connect().await;
    match handle.feature().set(message).execute_with_reply().await {
        Ok(Some(reply)) => {
            assert_eq!(reply.cmd, EthtoolCmd::FeatureSetReply);
        }
        Ok(None) => panic!("feature set reply is missing"),
        Err(err) if common::is_skippable(&err) => {
            eprintln!("skipped set_features_netdevsim: {err}");
        }
        Err(err) => panic!("failed to set the features: {err}"),
    }
}
