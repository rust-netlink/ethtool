// SPDX-License-Identifier: MIT

use crate::{
    EthtoolAttr, EthtoolBitset, EthtoolCmd, EthtoolError,
    EthtoolInterfaceHeader, EthtoolMessage, EthtoolTsInfoAttr,
};

/// Timestamping capabilities of one interface, as `ethtool -T` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolTsInfoParsed::other_attrs].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolTsInfoParsed {
    pub header: EthtoolInterfaceHeader,
    pub timestamping: Option<EthtoolBitset>,
    pub tx_types: Option<EthtoolBitset>,
    pub rx_filters: Option<EthtoolBitset>,
    pub phc_index: Option<u32>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolTsInfoParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::TsInfoGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected TsInfoGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::TsInfo(tsinfo_attr) => match tsinfo_attr {
                    EthtoolTsInfoAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolTsInfoAttr::Timestamping(value) => {
                        parsed.timestamping = Some(value)
                    }
                    EthtoolTsInfoAttr::TxTypes(value) => {
                        parsed.tx_types = Some(value)
                    }
                    EthtoolTsInfoAttr::RxFilters(value) => {
                        parsed.rx_filters = Some(value)
                    }
                    EthtoolTsInfoAttr::PhcIndex(value) => {
                        parsed.phc_index = Some(value)
                    }
                    other => {
                        parsed.other_attrs.push(EthtoolAttr::TsInfo(other))
                    }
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
    use netlink_packet_core::ParseableParametrized;
    use netlink_packet_generic::GenlHeader;

    #[test]
    fn parses_tsinfo_reply() {
        let raw: Vec<u8> = vec![
            0x1a, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x60, 0x00, 0x02, 0x80, 0x04,
            0x00, 0x01, 0x00, 0x08, 0x00, 0x02, 0x00, 0x13, 0x00, 0x00, 0x00,
            0x50, 0x00, 0x03, 0x80, 0x24, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x03, 0x00, 0x00, 0x00, 0x15, 0x00, 0x02, 0x00, 0x73, 0x6f,
            0x66, 0x74, 0x77, 0x61, 0x72, 0x65, 0x2d, 0x72, 0x65, 0x63, 0x65,
            0x69, 0x76, 0x65, 0x00, 0x00, 0x00, 0x00, 0x28, 0x00, 0x01, 0x80,
            0x08, 0x00, 0x01, 0x00, 0x04, 0x00, 0x00, 0x00, 0x1a, 0x00, 0x02,
            0x00, 0x73, 0x6f, 0x66, 0x74, 0x77, 0x61, 0x72, 0x65, 0x2d, 0x73,
            0x79, 0x73, 0x74, 0x65, 0x6d, 0x2d, 0x63, 0x6c, 0x6f, 0x63, 0x6b,
            0x00, 0x00, 0x00, 0x08, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x14, 0x00, 0x07, 0x80, 0x08, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x08, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00,
            0x08, 0x00, 0x01, 0x00, 0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolTsInfoParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("sim0"));
        assert!(parsed.timestamping.is_some());
        assert_eq!(parsed.phc_index, Some(0));
        assert_eq!(parsed.other_attrs.len(), 2);
    }

    #[test]
    fn wrong_command_is_rejected() {
        let msg = EthtoolMessage::new(EthtoolCmd::PauseGetReply, Vec::new());
        assert!(matches!(
            EthtoolTsInfoParsed::try_from(msg),
            Err(EthtoolError::InvalidInput(_))
        ));
    }
}
