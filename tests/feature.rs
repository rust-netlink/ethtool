// SPDX-License-Identifier: MIT

//! Query test for the feature subsystem.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolBit, EthtoolBitset, EthtoolBitsetValue, EthtoolCmd,
    EthtoolError, EthtoolFeatureAttr, EthtoolFeatureGet, EthtoolFeatureSet,
    EthtoolHandle, EthtoolHeaderAttr,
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

    let parsed = handle
        .get_feature("lo")
        .await
        .expect("failed to parse the feature configuration");
    assert_eq!(parsed.header.iface_name.as_deref(), Some("lo"));
    assert!(parsed.wanted.is_some());
    assert!(parsed.active.is_some());

    let dumped = handle
        .dump_feature()
        .await
        .expect("failed to dump feature configurations");
    assert!(!dumped.is_empty());
}

#[tokio::test]
async fn set_features_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped set_features_netdevsim: netdevsim is not available");
        return;
    };

    let wanted = EthtoolBitset::new(
        0,
        EthtoolBitsetValue::Bits {
            bits: vec![EthtoolBit::named("tx-checksum-ip-generic", true)],
            no_mask: false,
        },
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

    let config = handle
        .get_feature(&iface_name)
        .await
        .expect("failed to request the feature configuration");
    if let Err(err) = handle.apply_feature(config).await {
        if common::is_skippable(&err) {
            eprintln!("skipped set_features_netdevsim: {err}");
            return;
        }
        panic!("failed to apply the parsed feature configuration: {err}");
    }
}

async fn feature_is_active(
    handle: &EthtoolHandle,
    iface_name: &str,
    feature: &str,
) -> bool {
    let config = handle
        .get_feature(iface_name)
        .await
        .expect("failed to request the feature configuration");
    config
        .active
        .expect("the feature reply has no active bitset")
        .iter_bits()
        .any(|(_, name, value)| name == Some(feature) && value)
}

#[tokio::test]
async fn set_features_by_name_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!(
            "skipped set_features_by_name_netdevsim: netdevsim is not \
             available"
        );
        return;
    };

    let handle = common::connect().await;
    for enable in [true, false] {
        let unapplied = match handle
            .feature()
            .set(&iface_name)
            .feature("hw-tc-offload", enable)
            .execute()
            .await
        {
            Ok(unapplied) => unapplied,
            Err(err) if common::is_skippable(&err) => {
                eprintln!("skipped set_features_by_name_netdevsim: {err}");
                return;
            }
            Err(err) => panic!("failed to set the features: {err}"),
        };
        assert!(unapplied.is_empty(), "{unapplied:?}");
        assert_eq!(
            feature_is_active(&handle, &iface_name, "hw-tc-offload").await,
            enable
        );
    }
}

#[tokio::test]
async fn set_unchangeable_feature_lo() {
    let handle = common::connect().await;

    // `loopback` is a fixed feature of `lo`, the request fails before
    // anything is sent.
    let err = handle
        .feature()
        .set("lo")
        .feature("loopback", false)
        .execute()
        .await
        .unwrap_err();

    assert!(matches!(err, EthtoolError::InvalidInput(_)), "{err:?}");
}
