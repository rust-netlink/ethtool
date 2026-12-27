// SPDX-License-Identifier: MIT

//! Query test for the ring subsystem.
//!
//! The loopback interface does not support rings, netdevsim is required.
//! See [common::netdevsim_iface] for how to instantiate one, the test skips
//! when netdevsim is not available.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolCmd, EthtoolHeaderAttr, EthtoolRingAttr,
    EthtoolRingGet, EthtoolRingParsed,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_rings_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped query_rings_netdevsim: netdevsim is not available");
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolRingGet::new_with_name(&iface_name).build();
    let mut stream = handle.ring().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a ring reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::RingGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::Ring(EthtoolRingAttr::Header(headers)) => {
            assert!(
                headers
                    .contains(&EthtoolHeaderAttr::DevName(iface_name.clone())),
                "unexpected ring header {headers:?}"
            );
        }
        nla => panic!("unexpected first ring attribute {nla:?}"),
    }

    let parsed = handle
        .get_ring(&iface_name)
        .await
        .expect("failed to parse the ring configuration");
    assert_eq!(
        parsed.header.iface_name.as_deref(),
        Some(iface_name.as_str())
    );
    assert!(parsed.rx.is_some());
    assert!(parsed.rx_max.is_some());
}

#[tokio::test]
async fn set_ring_size_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped set_ring_size_netdevsim: netdevsim unavailable");
        return;
    };

    let handle = common::connect().await;
    let mut config = EthtoolRingParsed::default();
    config.header.iface_name = Some(iface_name.clone());
    config.rx = Some(512);
    if let Err(err) = handle.apply_ring(config).await {
        if common::is_skippable(&err) {
            eprintln!("skipped set_ring_size_netdevsim: {err}");
            return;
        }
        panic!("failed to set the ring size: {err}");
    }

    let config = handle
        .get_ring(&iface_name)
        .await
        .expect("failed to request the ring configuration");
    assert_eq!(config.rx, Some(512));
}
