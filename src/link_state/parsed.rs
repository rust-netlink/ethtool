// SPDX-License-Identifier: MIT

use crate::{
    EthtoolAttr, EthtoolCmd, EthtoolError, EthtoolInterfaceHeader,
    EthtoolLinkStateAttr, EthtoolMessage,
};

/// Link state of one interface, as `ethtool <iface>` reports it.
///
/// The reply is read-only. Unknown attributes are retained losslessly in
/// [EthtoolLinkStateParsed::other_attrs].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolLinkStateParsed {
    pub header: EthtoolInterfaceHeader,
    /// Whether the link is up (`ETHTOOL_A_LINKSTATE_LINK`).
    pub link: Option<bool>,
    /// Signal quality indicator.
    pub sqi: Option<u32>,
    /// Maximum signal quality indicator.
    pub sqi_max: Option<u32>,
    /// Extended link state (`ETHTOOL_LINK_EXT_STATE_*`).
    pub ext_state: Option<u8>,
    /// Extended link substate (`ETHTOOL_LINK_EXT_SUBSTATE_*`).
    pub ext_substate: Option<u8>,
    /// Number of link down events.
    pub ext_down_cnt: Option<u32>,
    /// Unrecognized attributes retained losslessly.
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolLinkStateParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::LinkStateGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected LinkStateGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::LinkState(link_state_attr) => {
                    match link_state_attr {
                        EthtoolLinkStateAttr::Header(headers) => {
                            parsed.header.add_attrs(headers);
                        }
                        EthtoolLinkStateAttr::Link(value) => {
                            parsed.link = Some(value)
                        }
                        EthtoolLinkStateAttr::Sqi(value) => {
                            parsed.sqi = Some(value)
                        }
                        EthtoolLinkStateAttr::SqiMax(value) => {
                            parsed.sqi_max = Some(value)
                        }
                        EthtoolLinkStateAttr::ExtState(value) => {
                            parsed.ext_state = Some(value)
                        }
                        EthtoolLinkStateAttr::ExtSubstate(value) => {
                            parsed.ext_substate = Some(value)
                        }
                        EthtoolLinkStateAttr::ExtDownCnt(value) => {
                            parsed.ext_down_cnt = Some(value)
                        }
                        other => parsed
                            .other_attrs
                            .push(EthtoolAttr::LinkState(other)),
                    }
                }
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
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    /// Parse a captured generic netlink payload (starting at the generic
    /// netlink header, the 16 bytes netlink header having been stripped) and
    /// verify it can be emitted back byte for byte.
    fn parse_and_round_trip(raw: &[u8]) -> EthtoolMessage {
        let header = GenlHeader::parse(raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let mut buffer = Vec::new();
        header.emit(&mut buffer).unwrap();
        msg.emit(&mut buffer).unwrap();
        assert_eq!(buffer, raw);
        msg
    }

    #[test]
    fn parses_link_state_reply() {
        // `ethtool enp2s0` reply captured from the kernel.
        let raw: Vec<u8> = vec![
            0x06, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x02, 0x00, 0x65, 0x6e,
            0x70, 0x32, 0x73, 0x30, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x01,
            0x00, 0x00, 0x00,
        ];

        let msg = parse_and_round_trip(&raw);
        assert_eq!(
            msg,
            EthtoolMessage::new(
                EthtoolCmd::LinkStateGetReply,
                vec![
                    EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(vec![
                        EthtoolHeaderAttr::DevIndex(2),
                        EthtoolHeaderAttr::DevName("enp2s0".to_string()),
                    ])),
                    EthtoolAttr::LinkState(EthtoolLinkStateAttr::Link(true)),
                ],
            )
        );

        let parsed = EthtoolLinkStateParsed::try_from(msg).unwrap();

        assert_eq!(
            parsed,
            EthtoolLinkStateParsed {
                header: EthtoolInterfaceHeader {
                    iface_name: Some("enp2s0".to_string()),
                    iface_index: Some(2),
                    ..Default::default()
                },
                link: Some(true),
                ..Default::default()
            }
        );
    }

    #[test]
    fn parses_all_link_state_attributes() {
        // Reply carrying link, SQI, and extended link state attributes.
        let raw: Vec<u8> = vec![
            0x06, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x01,
            0x00, 0x00, 0x00, 0x08, 0x00, 0x03, 0x00, 0x0a, 0x00, 0x00, 0x00,
            0x08, 0x00, 0x04, 0x00, 0x64, 0x00, 0x00, 0x00, 0x05, 0x00, 0x05,
            0x00, 0x04, 0x00, 0x00, 0x00, 0x05, 0x00, 0x06, 0x00, 0x01, 0x00,
            0x00, 0x00, 0x08, 0x00, 0x07, 0x00, 0x05, 0x00, 0x00, 0x00,
        ];

        let msg = parse_and_round_trip(&raw);
        let parsed = EthtoolLinkStateParsed::try_from(msg).unwrap();

        assert_eq!(
            parsed,
            EthtoolLinkStateParsed {
                header: EthtoolInterfaceHeader {
                    iface_name: Some("sim0".to_string()),
                    iface_index: Some(163),
                    ..Default::default()
                },
                link: Some(true),
                sqi: Some(10),
                sqi_max: Some(100),
                ext_state: Some(4),
                ext_substate: Some(1),
                ext_down_cnt: Some(5),
                ..Default::default()
            }
        );
    }

    #[test]
    fn parsing_rejects_wrong_command() {
        let msg = EthtoolMessage::new(EthtoolCmd::PauseGetReply, Vec::new());
        assert!(matches!(
            EthtoolLinkStateParsed::try_from(msg),
            Err(EthtoolError::InvalidInput(_))
        ));
    }

    #[test]
    fn parsing_retains_unknown_attributes() {
        let msg = EthtoolMessage::new(
            EthtoolCmd::LinkStateGetReply,
            vec![
                EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(vec![
                    EthtoolHeaderAttr::DevIndex(163),
                    EthtoolHeaderAttr::Other(
                        netlink_packet_core::DefaultNla::new(
                            3,
                            vec![8, 0, 1, 0, 1, 0, 0, 0],
                        ),
                    ),
                ])),
                EthtoolAttr::LinkState(EthtoolLinkStateAttr::Other(
                    netlink_packet_core::DefaultNla::new(8, vec![1, 0, 0, 0]),
                )),
                EthtoolAttr::Other(netlink_packet_core::DefaultNla::new(
                    9,
                    vec![1, 0, 0, 0],
                )),
            ],
        );

        let parsed = EthtoolLinkStateParsed::try_from(msg).unwrap();
        assert_eq!(parsed.header.other_attrs.len(), 1);
        assert_eq!(parsed.other_attrs.len(), 2);
    }
}
