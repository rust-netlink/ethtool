// SPDX-License-Identifier: MIT

use ethtool::EthtoolModuleEepromGet;
use futures_util::stream::StreamExt;

fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    let iface_name = std::env::args().nth(1);
    rt.block_on(get_eeprom(iface_name.as_deref()));
}

async fn get_eeprom(iface_name: Option<&str>) {
    let (connection, handle, _) = ethtool::new_connection().unwrap();
    tokio::spawn(connection);

    let builder = match iface_name {
        Some(iface_name) => EthtoolModuleEepromGet::new_with_name(iface_name),
        None => EthtoolModuleEepromGet::new(),
    };
    let message = builder
        .offset(0)
        .length(1)
        .page(0)
        .bank(0)
        .i2c_address(0x50)
        .build();
    let mut eeprom_handle = handle.eeprom().get(message).execute();

    let mut msgs = Vec::new();
    while let Some(reply) = eeprom_handle.next().await {
        msgs.push(reply.unwrap());
    }
    assert!(!msgs.is_empty());
    for msg in msgs {
        println!("{:?}", msg);
    }
}
