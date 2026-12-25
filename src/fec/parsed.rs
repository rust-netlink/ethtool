// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolBitset, EthtoolCmd,
    EthtoolError, EthtoolFecAttr, EthtoolFecMode, EthtoolFecSet,
    EthtoolFecStatAttr, EthtoolInterfaceHeader, EthtoolMessage,
};

/// FEC configuration of one interface.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolFecParsed::other_attrs]. The active FEC mode and statistics are
/// read-only and are ignored by [EthtoolFecParsed::build].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolFecParsed {
    pub header: EthtoolInterfaceHeader,
    pub modes: Option<EthtoolBitset>,
    pub auto: Option<bool>,
    /// Active FEC mode, read-only.
    pub active: Option<EthtoolFecMode>,
    /// Corrected blocks, read-only.
    pub corrected: Option<Vec<u64>>,
    /// Uncorrectable blocks, read-only.
    pub uncorrected: Option<Vec<u64>>,
    /// Corrected bits, read-only.
    pub corrected_bits: Option<Vec<u64>>,
    /// Unrecognized attributes retained losslessly.
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolFecParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::FecGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected FecGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Fec(fec_attr) => match fec_attr {
                    EthtoolFecAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolFecAttr::Modes(value) => parsed.modes = Some(value),
                    EthtoolFecAttr::Auto(value) => parsed.auto = Some(value),
                    EthtoolFecAttr::Active(value) => {
                        parsed.active = Some(value)
                    }
                    EthtoolFecAttr::Stats(stats) => {
                        let mut other_stats = Vec::new();
                        for stat in stats {
                            match stat {
                                EthtoolFecStatAttr::Corrected(values) => {
                                    parsed.corrected = Some(values)
                                }
                                EthtoolFecStatAttr::Uncorrected(values) => {
                                    parsed.uncorrected = Some(values)
                                }
                                EthtoolFecStatAttr::CorrectedBits(values) => {
                                    parsed.corrected_bits = Some(values)
                                }
                                other => other_stats.push(other),
                            }
                        }
                        if !other_stats.is_empty() {
                            parsed.other_attrs.push(EthtoolAttr::Fec(
                                EthtoolFecAttr::Stats(other_stats),
                            ));
                        }
                    }
                    other => parsed.other_attrs.push(EthtoolAttr::Fec(other)),
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolFecParsed {
    /// Build the `FEC_SET` [EthtoolMessage].
    ///
    /// Only writable fields holding `Some` are emitted. The active mode,
    /// statistics, and unknown attributes are ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => EthtoolFecSet::new_with_name(name),
            InterfaceTarget::Index(index) => {
                EthtoolFecSet::new_with_index(index)
            }
        };
        if let Some(modes) = self.modes.clone() {
            builder = builder.modes(modes);
        }
        if let Some(auto) = self.auto {
            builder = builder.auto(auto);
        }
        Ok(builder.build())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EthtoolBit, EthtoolBitsetValue, EthtoolHeaderAttr};
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    #[test]
    fn parses_fec_reply() {
        let raw: Vec<u8> = vec![
            0x1e, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x28, 0x00, 0x02, 0x80, 0x04,
            0x00, 0x01, 0x00, 0x08, 0x00, 0x02, 0x00, 0x7d, 0x00, 0x00, 0x00,
            0x18, 0x00, 0x03, 0x80, 0x14, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x32, 0x00, 0x00, 0x00, 0x07, 0x00, 0x02, 0x00, 0x52, 0x53,
            0x00, 0x00, 0x05, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08,
            0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolFecParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("sim0"));
        assert_eq!(parsed.auto, Some(false));
        assert_eq!(parsed.active, Some(EthtoolFecMode::Rs));
        assert_eq!(
            parsed.modes.as_ref().unwrap().value,
            EthtoolBitsetValue::Bits {
                bits: vec![EthtoolBit::new(50, Some("RS".to_string()), true,)],
                no_mask: true
            }
        );
    }

    #[test]
    fn build_emits_writable_fields_only() {
        let modes = EthtoolBitset::new(
            0,
            EthtoolBitsetValue::Bits {
                bits: vec![EthtoolBit::named("RS", true)],
                no_mask: true,
            },
        );
        let parsed = EthtoolFecParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            modes: Some(modes.clone()),
            auto: Some(false),
            active: Some(EthtoolFecMode::Rs),
            corrected: Some(vec![1]),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::FecSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Fec(EthtoolFecAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Fec(EthtoolFecAttr::Modes(modes)),
                EthtoolAttr::Fec(EthtoolFecAttr::Auto(false)),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }
}
