// SPDX-License-Identifier: MIT

use crate::{
    EthtoolAttr, EthtoolCmd, EthtoolError, EthtoolInterfaceHeader,
    EthtoolMessage, EthtoolModuleEepromAttr,
};

/// Module EEPROM reply of one interface, as `ethtool -m` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolModuleEepromParsed::other_attrs].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolModuleEepromParsed {
    pub header: EthtoolInterfaceHeader,
    pub offset: Option<u32>,
    pub length: Option<u32>,
    pub page: Option<u8>,
    pub bank: Option<u8>,
    pub i2c_address: Option<u8>,
    pub data: Option<Vec<u8>>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolModuleEepromParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::ModuleEepromGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected ModuleEepromGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::ModuleEeprom(eeprom_attr) => match eeprom_attr {
                    EthtoolModuleEepromAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolModuleEepromAttr::Offset(value) => {
                        parsed.offset = Some(value)
                    }
                    EthtoolModuleEepromAttr::Length(value) => {
                        parsed.length = Some(value)
                    }
                    EthtoolModuleEepromAttr::Page(value) => {
                        parsed.page = Some(value)
                    }
                    EthtoolModuleEepromAttr::Bank(value) => {
                        parsed.bank = Some(value)
                    }
                    EthtoolModuleEepromAttr::I2cAddress(value) => {
                        parsed.i2c_address = Some(value)
                    }
                    EthtoolModuleEepromAttr::Data(value) => {
                        parsed.data = Some(value)
                    }
                    other => parsed
                        .other_attrs
                        .push(EthtoolAttr::ModuleEeprom(other)),
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EthtoolHeaderAttr;
    use netlink_packet_core::DefaultNla;

    #[test]
    fn parses_eeprom_reply_and_retains_unknown() {
        let msg = EthtoolMessage::new(
            EthtoolCmd::ModuleEepromGetReply,
            vec![
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(
                    vec![
                        EthtoolHeaderAttr::DevIndex(2),
                        EthtoolHeaderAttr::DevName("eth0".to_string()),
                    ],
                )),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Offset(4)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Length(2)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Data(vec![
                    0xaa, 0xbb,
                ])),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Other(
                    DefaultNla::new(9, vec![1, 0, 0, 0]),
                )),
            ],
        );
        let parsed = EthtoolModuleEepromParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("eth0"));
        assert_eq!(parsed.offset, Some(4));
        assert_eq!(parsed.length, Some(2));
        assert_eq!(parsed.data, Some(vec![0xaa, 0xbb]));
        assert_eq!(parsed.other_attrs.len(), 1);
    }
}
