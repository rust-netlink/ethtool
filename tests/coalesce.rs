// SPDX-License-Identifier: MIT

//! Query test for the coalesce subsystem.
//!
//! The loopback interface does not support coalesce, netdevsim is required.
//! See [common::netdevsim_iface] for how to instantiate one, the test skips
//! when netdevsim is not available.

mod common;

use ethtool::{
    EthtoolAttr, EthtoolCmd, EthtoolCoalesceAttr, EthtoolCoalesceGet,
    EthtoolHeaderAttr,
};
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_coalesce_netdevsim() {
    let Some(iface_name) = common::netdevsim_iface() else {
        eprintln!(
            "skipped query_coalesce_netdevsim: netdevsim is not available"
        );
        return;
    };

    let handle = common::connect().await;
    let message = EthtoolCoalesceGet::new_with_name(&iface_name).build();
    let mut stream = handle.coalesce().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        msgs.push(reply.expect("failed to parse a coalesce reply"));
    }

    assert_eq!(msgs.len(), 1);
    let ethtool_msg = &msgs[0];
    assert_eq!(ethtool_msg.cmd, EthtoolCmd::CoalesceGetReply);
    match &ethtool_msg.attrs[0] {
        EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(headers)) => {
            assert!(
                headers
                    .contains(&EthtoolHeaderAttr::DevName(iface_name.clone())),
                "unexpected coalesce header {headers:?}"
            );
        }
        nla => panic!("unexpected first coalesce attribute {nla:?}"),
    }
}
