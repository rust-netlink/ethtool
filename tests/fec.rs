// SPDX-License-Identifier: MIT

//! Query test for the FEC subsystem.
//!
//! The loopback interface does not support FEC, netdevsim is required. See
//! [common::netdevsim_iface] for how to instantiate one, the test skips
//! when netdevsim is not available.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolBit, EthtoolBitset, EthtoolBitsetValue, EthtoolCmd,
    EthtoolFecAttr, EthtoolFecGet, EthtoolFecSet, EthtoolHeaderAttr,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_fec_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped query_fec_netdevsim: netdevsim is not available");
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolFecGet::new_with_name(&iface_name).build();
    let mut stream = handle.fec().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a FEC reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::FecGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::Fec(EthtoolFecAttr::Header(headers)) => {
            assert!(
                headers
                    .contains(&EthtoolHeaderAttr::DevName(iface_name.clone())),
                "unexpected FEC header {headers:?}"
            );
        }
        nla => panic!("unexpected first FEC attribute {nla:?}"),
    }
}

#[tokio::test]
async fn set_fec_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!("skipped set_fec_netdevsim: netdevsim is not available");
        return;
    };

    let modes = EthtoolBitset::new(
        0,
        EthtoolBitsetValue::BitsNoMask(vec![EthtoolBit::named("RS", true)]),
    );
    let handle = common::connect().await;
    let message = EthtoolFecSet::new_with_name(&iface_name)
        .modes(modes)
        .auto(false)
        .build();
    if let Err(err) = handle.fec().set(message).execute().await {
        if common::is_skippable(&err) {
            eprintln!("skipped set_fec_netdevsim: {err}");
            return;
        }
        panic!("failed to set FEC: {err}");
    }
}
