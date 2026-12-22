// SPDX-License-Identifier: MIT

//! Query test for the module EEPROM subsystem.
//!
//! Module EEPROM requires SFP hardware which none of the virtual NICs
//! provide, therefore the test skips unless the queried interface has one.

mod common;

use ethtool::EthtoolModuleEepromGet;
use futures_util::stream::StreamExt;

#[tokio::test]
async fn query_eeprom_lo() {
    let handle = common::connect().await;
    let message = EthtoolModuleEepromGet::new_with_name("lo")
        .offset(0)
        .length(1)
        .page(0)
        .bank(0)
        .i2c_address(0x50)
        .build();
    let mut stream = handle.eeprom().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = stream.next().await {
        match reply {
            Ok(msg) => msgs.push(msg),
            Err(err) if common::is_skippable(&err) => {
                eprintln!("skipped query_eeprom_lo: no module EEPROM: {err}");
                return;
            }
            Err(err) => {
                panic!("failed to parse the module EEPROM reply: {err:?}")
            }
        }
    }

    assert_eq!(msgs.len(), 1);
}
