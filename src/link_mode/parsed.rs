// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolBitset, EthtoolCmd,
    EthtoolError, EthtoolInterfaceHeader, EthtoolLinkModeAttr,
    EthtoolLinkModeControllerSubordinateCfg,
    EthtoolLinkModeControllerSubordinateState, EthtoolLinkModeDuplex,
    EthtoolLinkModeRateMatching, EthtoolLinkModeSet, EthtoolMessage,
};

/// Link mode configuration of one interface.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolLinkModeParsed::other_attrs]. The peer bitset, controller or
/// subordinate state, and rate matching are read-only and are ignored by
/// [EthtoolLinkModeParsed::build].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolLinkModeParsed {
    pub header: EthtoolInterfaceHeader,
    pub autoneg: Option<bool>,
    pub ours: Option<EthtoolBitset>,
    /// Peer advertised modes, read-only.
    pub peer: Option<EthtoolBitset>,
    pub speed: Option<u32>,
    pub duplex: Option<EthtoolLinkModeDuplex>,
    pub controller_subordinate_cfg:
        Option<EthtoolLinkModeControllerSubordinateCfg>,
    /// Current controller/subordinate state, read-only.
    pub controller_subordinate_state:
        Option<EthtoolLinkModeControllerSubordinateState>,
    pub lanes: Option<u32>,
    /// Rate matching setting, read-only.
    pub rate_matching: Option<EthtoolLinkModeRateMatching>,
    /// Unrecognized attributes retained losslessly.
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolLinkModeParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::LinkModeGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected LinkModeGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::LinkMode(link_mode_attr) => match link_mode_attr {
                    EthtoolLinkModeAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolLinkModeAttr::Autoneg(value) => {
                        parsed.autoneg = Some(value)
                    }
                    EthtoolLinkModeAttr::Ours(value) => {
                        parsed.ours = Some(value)
                    }
                    EthtoolLinkModeAttr::Peer(value) => {
                        parsed.peer = Some(value)
                    }
                    EthtoolLinkModeAttr::Speed(value) => {
                        parsed.speed = Some(value)
                    }
                    EthtoolLinkModeAttr::Duplex(value) => {
                        parsed.duplex = Some(value)
                    }
                    EthtoolLinkModeAttr::ControllerSubordinateCfg(value) => {
                        parsed.controller_subordinate_cfg = Some(value)
                    }
                    EthtoolLinkModeAttr::ControllerSubordinateState(value) => {
                        parsed.controller_subordinate_state = Some(value)
                    }
                    EthtoolLinkModeAttr::Lanes(value) => {
                        parsed.lanes = Some(value)
                    }
                    EthtoolLinkModeAttr::RateMatching(value) => {
                        parsed.rate_matching = Some(value)
                    }
                    other => {
                        parsed.other_attrs.push(EthtoolAttr::LinkMode(other))
                    }
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolLinkModeParsed {
    /// Build the `LINKMODES_SET` [EthtoolMessage].
    ///
    /// Only writable fields holding `Some` are emitted. Read-only peer,
    /// state, rate matching, and unknown attributes are ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => {
                EthtoolLinkModeSet::new_with_name(name)
            }
            InterfaceTarget::Index(index) => {
                EthtoolLinkModeSet::new_with_index(index)
            }
        };
        if let Some(value) = self.autoneg {
            builder = builder.autoneg(value);
        }
        if let Some(value) = self.ours.clone() {
            builder = builder.ours(value);
        }
        if let Some(value) = self.speed {
            builder = builder.speed(value);
        }
        if let Some(value) = self.duplex {
            builder = builder.duplex(value);
        }
        if let Some(value) = self.controller_subordinate_cfg {
            builder = builder.controller_subordinate_cfg(value);
        }
        if let Some(value) = self.lanes {
            builder = builder.lanes(value);
        }
        Ok(builder.build())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EthtoolBitsetValue, EthtoolHeaderAttr};
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    #[test]
    fn parses_link_mode_reply() {
        let raw: Vec<u8> = vec![
            0x04, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x02, 0x00, 0x65, 0x6e,
            0x70, 0x32, 0x73, 0x30, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x10, 0x00, 0x03, 0x80, 0x08, 0x00, 0x02, 0x00,
            0x7d, 0x00, 0x00, 0x00, 0x04, 0x00, 0x03, 0x80, 0x08, 0x00, 0x05,
            0x00, 0x10, 0x27, 0x00, 0x00, 0x05, 0x00, 0x06, 0x00, 0x01, 0x00,
            0x00, 0x00, 0x05, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolLinkModeParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("enp2s0"));
        assert_eq!(parsed.autoneg, Some(false));
        assert_eq!(parsed.speed, Some(10000));
        assert_eq!(parsed.duplex, Some(EthtoolLinkModeDuplex::Full));
        assert_eq!(
            parsed.rate_matching,
            Some(EthtoolLinkModeRateMatching::None)
        );
        assert_eq!(
            parsed.ours.unwrap().value,
            EthtoolBitsetValue::Bits {
                bits: vec![],
                no_mask: false
            }
        );
    }

    #[test]
    fn build_emits_writable_fields_only() {
        let parsed = EthtoolLinkModeParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            autoneg: Some(false),
            speed: Some(1000),
            duplex: Some(EthtoolLinkModeDuplex::Full),
            peer: Some(EthtoolBitset::new(
                0,
                EthtoolBitsetValue::Bits {
                    bits: vec![],
                    no_mask: false,
                },
            )),
            controller_subordinate_state: Some(
                EthtoolLinkModeControllerSubordinateState::Controller,
            ),
            rate_matching: Some(EthtoolLinkModeRateMatching::Pause),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::LinkModeSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Autoneg(false)),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Speed(1000)),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Duplex(
                    EthtoolLinkModeDuplex::Full
                )),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }
}
