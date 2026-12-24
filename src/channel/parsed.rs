// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolChannelAttr,
    EthtoolChannelSet, EthtoolCmd, EthtoolError, EthtoolInterfaceHeader,
    EthtoolMessage,
};

/// Channel configuration of one interface, as `ethtool -l` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolChannelParsed::other_attrs]. The maximum values are read-only and
/// are ignored by [EthtoolChannelParsed::build].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolChannelParsed {
    pub header: EthtoolInterfaceHeader,
    pub rx_max: Option<u32>,
    pub tx_max: Option<u32>,
    pub other_max: Option<u32>,
    pub combined_max: Option<u32>,
    pub rx_count: Option<u32>,
    pub tx_count: Option<u32>,
    pub other_count: Option<u32>,
    pub combined_count: Option<u32>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolChannelParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::ChannelGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected ChannelGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Channel(channel_attr) => match channel_attr {
                    EthtoolChannelAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolChannelAttr::RxMax(value) => {
                        parsed.rx_max = Some(value)
                    }
                    EthtoolChannelAttr::TxMax(value) => {
                        parsed.tx_max = Some(value)
                    }
                    EthtoolChannelAttr::OtherMax(value) => {
                        parsed.other_max = Some(value)
                    }
                    EthtoolChannelAttr::CombinedMax(value) => {
                        parsed.combined_max = Some(value)
                    }
                    EthtoolChannelAttr::RxCount(value) => {
                        parsed.rx_count = Some(value)
                    }
                    EthtoolChannelAttr::TxCount(value) => {
                        parsed.tx_count = Some(value)
                    }
                    EthtoolChannelAttr::OtherCount(value) => {
                        parsed.other_count = Some(value)
                    }
                    EthtoolChannelAttr::CombinedCount(value) => {
                        parsed.combined_count = Some(value)
                    }
                    other => {
                        parsed.other_attrs.push(EthtoolAttr::Channel(other))
                    }
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolChannelParsed {
    /// Build the `CHANNELS_SET` [EthtoolMessage].
    ///
    /// Only count fields holding `Some` are emitted. The read-only maximum
    /// fields and unknown attributes are ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => {
                EthtoolChannelSet::new_with_name(name)
            }
            InterfaceTarget::Index(index) => {
                EthtoolChannelSet::new_with_index(index)
            }
        };
        if let Some(value) = self.rx_count {
            builder = builder.rx_count(value);
        }
        if let Some(value) = self.tx_count {
            builder = builder.tx_count(value);
        }
        if let Some(value) = self.other_count {
            builder = builder.other_count(value);
        }
        if let Some(value) = self.combined_count {
            builder = builder.combined_count(value);
        }
        Ok(builder.build())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EthtoolHeaderAttr;
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    #[test]
    fn parses_channels_reply() {
        let raw: Vec<u8> = vec![
            0x12, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x05, 0x00, 0x01,
            0x00, 0x00, 0x00, 0x08, 0x00, 0x09, 0x00, 0x01, 0x00, 0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolChannelParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("sim0"));
        assert_eq!(parsed.combined_max, Some(1));
        assert_eq!(parsed.combined_count, Some(1));
    }

    #[test]
    fn build_emits_set_message() {
        let parsed = EthtoolChannelParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            combined_count: Some(2),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::ChannelSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Channel(EthtoolChannelAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Channel(EthtoolChannelAttr::CombinedCount(2)),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }
}
