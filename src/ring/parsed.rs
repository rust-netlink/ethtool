// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolCmd, EthtoolError,
    EthtoolInterfaceHeader, EthtoolMessage, EthtoolRingAttr, EthtoolRingSet,
    EthtoolTcpDataSplit,
};

/// Ring configuration of one interface, as `ethtool -g` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolRingParsed::other_attrs]. The maximum values are read-only and
/// are ignored by [EthtoolRingParsed::build].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolRingParsed {
    pub header: EthtoolInterfaceHeader,
    pub rx_max: Option<u32>,
    pub rx_mini_max: Option<u32>,
    pub rx_jumbo_max: Option<u32>,
    pub tx_max: Option<u32>,
    pub rx: Option<u32>,
    pub rx_mini: Option<u32>,
    pub rx_jumbo: Option<u32>,
    pub tx: Option<u32>,
    pub rx_buf_len: Option<u32>,
    pub tcp_data_split: Option<EthtoolTcpDataSplit>,
    pub cqe_size: Option<u32>,
    pub tx_push: Option<bool>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolRingParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::RingGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected RingGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Ring(ring_attr) => match ring_attr {
                    EthtoolRingAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolRingAttr::RxMax(value) => {
                        parsed.rx_max = Some(value)
                    }
                    EthtoolRingAttr::RxMiniMax(value) => {
                        parsed.rx_mini_max = Some(value)
                    }
                    EthtoolRingAttr::RxJumboMax(value) => {
                        parsed.rx_jumbo_max = Some(value)
                    }
                    EthtoolRingAttr::TxMax(value) => {
                        parsed.tx_max = Some(value)
                    }
                    EthtoolRingAttr::Rx(value) => parsed.rx = Some(value),
                    EthtoolRingAttr::RxMini(value) => {
                        parsed.rx_mini = Some(value)
                    }
                    EthtoolRingAttr::RxJumbo(value) => {
                        parsed.rx_jumbo = Some(value)
                    }
                    EthtoolRingAttr::Tx(value) => parsed.tx = Some(value),
                    EthtoolRingAttr::RxBufLen(value) => {
                        parsed.rx_buf_len = Some(value)
                    }
                    EthtoolRingAttr::TcpDataSplit(value) => {
                        parsed.tcp_data_split = Some(value)
                    }
                    EthtoolRingAttr::CqeSize(value) => {
                        parsed.cqe_size = Some(value)
                    }
                    EthtoolRingAttr::TxPush(value) => {
                        parsed.tx_push = Some(value)
                    }
                    other => parsed.other_attrs.push(EthtoolAttr::Ring(other)),
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolRingParsed {
    /// Build the `RINGS_SET` [EthtoolMessage].
    ///
    /// Only writable fields holding `Some` are emitted. The read-only maximum
    /// fields and unknown attributes are ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => EthtoolRingSet::new_with_name(name),
            InterfaceTarget::Index(index) => {
                EthtoolRingSet::new_with_index(index)
            }
        };
        if let Some(value) = self.rx {
            builder = builder.rx(value);
        }
        if let Some(value) = self.rx_mini {
            builder = builder.rx_mini(value);
        }
        if let Some(value) = self.rx_jumbo {
            builder = builder.rx_jumbo(value);
        }
        if let Some(value) = self.tx {
            builder = builder.tx(value);
        }
        if let Some(value) = self.rx_buf_len {
            builder = builder.rx_buf_len(value);
        }
        if let Some(value) = self.tcp_data_split {
            builder = builder.tcp_data_split(value);
        }
        if let Some(value) = self.cqe_size {
            builder = builder.cqe_size(value);
        }
        if let Some(value) = self.tx_push {
            builder = builder.tx_push(value);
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
    fn parses_rings_reply() {
        let raw: Vec<u8> = vec![
            0x10, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x02, 0x00, 0x00,
            0x10, 0x00, 0x00, 0x08, 0x00, 0x06, 0x00, 0x00, 0x02, 0x00, 0x00,
            0x08, 0x00, 0x05, 0x00, 0x00, 0x10, 0x00, 0x00, 0x08, 0x00, 0x09,
            0x00, 0x00, 0x02, 0x00, 0x00, 0x05, 0x00, 0x0b, 0x00, 0x02, 0x00,
            0x00, 0x00, 0x05, 0x00, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolRingParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("sim0"));
        assert_eq!(parsed.rx_max, Some(4096));
        assert_eq!(parsed.rx, Some(512));
        assert_eq!(parsed.tx, Some(512));
        assert_eq!(parsed.tcp_data_split, Some(EthtoolTcpDataSplit::Enabled));
        assert_eq!(parsed.tx_push, Some(false));
    }

    #[test]
    fn build_matches_captured_ring_set_request() {
        // Request of `ethtool -G eth0 rx 256 tcp-data-split on` on virtio-net,
        // captured with strace on Linux 6.18 (the kernel refuses it with
        // EOPNOTSUPP, virtio-net has no header/data split). The 16 bytes
        // netlink header is stripped.
        let raw_request: Vec<u8> = vec![
            0x10, 0x01, 0x00, 0x00, 0x10, 0x00, 0x01, 0x80, 0x09, 0x00, 0x02,
            0x00, 0x65, 0x74, 0x68, 0x30, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00,
            0x06, 0x00, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x0b, 0x00, 0x02,
            0x00, 0x00, 0x00,
        ];

        let config = EthtoolRingParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                iface_index: Some(2),
                ..Default::default()
            },
            rx_max: Some(256),
            tx_max: Some(256),
            rx: Some(256),
            tcp_data_split: Some(EthtoolTcpDataSplit::Enabled),
            ..Default::default()
        };
        let msg = config.build().unwrap();
        let header = GenlHeader {
            cmd: EthtoolCmd::RingSet.into(),
            version: 1,
        };
        let mut buffer = Vec::new();
        header.emit(&mut buffer).unwrap();
        msg.emit(&mut buffer).unwrap();

        assert_eq!(buffer, raw_request);

        // The request attributes parse back into what they were built from.
        let parsed_header = GenlHeader::parse(&raw_request).unwrap();
        assert_eq!(
            EthtoolMessage::parse_with_param(&raw_request[4..], parsed_header)
                .unwrap()
                .attrs,
            msg.attrs
        );
    }

    #[test]
    fn build_emits_writable_fields_only() {
        let parsed = EthtoolRingParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            rx_max: Some(4096),
            rx: Some(256),
            tx: Some(512),
            tx_push: Some(true),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::RingSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Ring(EthtoolRingAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Ring(EthtoolRingAttr::Rx(256)),
                EthtoolAttr::Ring(EthtoolRingAttr::Tx(512)),
                EthtoolAttr::Ring(EthtoolRingAttr::TxPush(true)),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }
}
