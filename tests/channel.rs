// SPDX-License-Identifier: MIT

//! Query and set tests for the channel subsystem.
//!
//! The loopback interface does not support channels, netdevsim is required.
//! See [common::netdevsim_iface] for how to instantiate one, the tests skip
//! when netdevsim is not available.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolChannelAttr, EthtoolChannelGet, EthtoolChannelSet,
    EthtoolCmd, EthtoolHeaderAttr,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_channels_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!(
            "skipped query_channels_netdevsim: netdevsim is not available"
        );
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolChannelGet::new_with_name(&iface_name).build();
    let mut stream = handle.channel().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a channel reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::ChannelGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::Channel(EthtoolChannelAttr::Header(headers)) => {
            assert!(
                headers
                    .contains(&EthtoolHeaderAttr::DevName(iface_name.clone())),
                "unexpected channel header {headers:?}"
            );
        }
        nla => panic!("unexpected first channel attribute {nla:?}"),
    }
}

#[tokio::test]
async fn set_channel_count_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!(
            "skipped set_channel_count_netdevsim: netdevsim is not available"
        );
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolChannelSet::new_with_name(&iface_name)
        .combined_count(1)
        .build();
    match handle.channel().set(message).execute_with_reply().await {
        Ok(None) => {}
        Ok(Some(reply)) => {
            panic!("unexpected channel set reply: {reply:?}");
        }
        Err(err) if common::is_skippable(&err) => {
            eprintln!("skipped set_channel_count_netdevsim: {err}");
        }
        Err(err) => panic!("failed to set the channel count: {err}"),
    }
}
