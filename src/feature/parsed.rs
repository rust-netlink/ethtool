// SPDX-License-Identifier: MIT

use std::collections::BTreeSet;

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolBit, EthtoolBitset,
    EthtoolBitsetValue, EthtoolCmd, EthtoolError, EthtoolFeatureAttr,
    EthtoolFeatureSet, EthtoolInterfaceHeader, EthtoolMessage,
};

/// Feature configuration of one interface, as `ethtool -k` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolFeatureParsed::other_attrs]. The hardware, active, and no-change
/// bitsets are read-only and are ignored by [EthtoolFeatureParsed::build].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolFeatureParsed {
    pub header: EthtoolInterfaceHeader,
    /// Hardware features, read-only.
    pub hw: Option<EthtoolBitset>,
    pub wanted: Option<EthtoolBitset>,
    /// Active features, read-only.
    pub active: Option<EthtoolBitset>,
    /// Features that cannot be changed, read-only.
    pub no_change: Option<EthtoolBitset>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolFeatureParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if !matches!(
            msg.cmd,
            EthtoolCmd::FeatureGetReply | EthtoolCmd::FeatureSetReply
        ) {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected FeatureGetReply or FeatureSetReply message, got \
                 {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Feature(feature_attr) => match feature_attr {
                    EthtoolFeatureAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolFeatureAttr::Hw(value) => parsed.hw = Some(value),
                    EthtoolFeatureAttr::Wanted(value) => {
                        parsed.wanted = Some(value)
                    }
                    EthtoolFeatureAttr::Active(value) => {
                        parsed.active = Some(value)
                    }
                    EthtoolFeatureAttr::NoChange(value) => {
                        parsed.no_change = Some(value)
                    }
                    other => {
                        parsed.other_attrs.push(EthtoolAttr::Feature(other))
                    }
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolFeatureParsed {
    /// Build the `FEATURES_SET` [EthtoolMessage].
    ///
    /// The `wanted` bitset is required. A no-mask `wanted` bitset parsed from
    /// a reply is converted to a masked request bitset so bits listed in
    /// `no_change` are not sent and omitted bits are cleared. Read-only
    /// bitsets and unknown attributes are ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => {
                EthtoolFeatureSet::new_with_name(name)
            }
            InterfaceTarget::Index(index) => {
                EthtoolFeatureSet::new_with_index(index)
            }
        };
        let wanted = self.wanted.as_ref().ok_or_else(|| {
            EthtoolError::InvalidInput(
                "`wanted` is required for a feature set request".to_string(),
            )
        })?;
        builder =
            builder.wanted(wanted_for_set(wanted, self.no_change.as_ref()));
        Ok(builder.build())
    }
}

fn bitset_set_indices(bitset: &EthtoolBitset) -> BTreeSet<u32> {
    bitset.iter_bits().map(|(index, _, _)| index).collect()
}

fn wanted_for_set(
    wanted: &EthtoolBitset,
    no_change: Option<&EthtoolBitset>,
) -> EthtoolBitset {
    match &wanted.value {
        EthtoolBitsetValue::Bits {
            bits,
            no_mask: true,
        } => {
            let excluded =
                no_change.map(bitset_set_indices).unwrap_or_default();
            let mut set_indices = BTreeSet::new();
            let mut masked_bits = Vec::new();
            for bit in bits.iter().filter(|bit| bit.value) {
                if let Some(index) = bit.index {
                    if excluded.contains(&index) {
                        continue;
                    }
                    set_indices.insert(index);
                }
                masked_bits.push(bit.clone());
            }
            if no_change.is_some() {
                for index in 0..wanted.size {
                    if excluded.contains(&index) || set_indices.contains(&index)
                    {
                        continue;
                    }
                    masked_bits.push(EthtoolBit::new(index, None, false));
                }
            }
            let mut result = wanted.clone();
            result.value = EthtoolBitsetValue::Bits {
                bits: masked_bits,
                no_mask: false,
            };
            result
        }
        EthtoolBitsetValue::Compact {
            value: words,
            mask: None,
        } => {
            let nwords = words.len().max((wanted.size as usize).div_ceil(32));
            let mut value = words.clone();
            value.resize(nwords, 0);
            let mut mask = vec![u32::MAX; nwords];
            let tail_bits = wanted.size % 32;
            if tail_bits != 0 {
                let tail_mask = (1u32 << tail_bits) - 1;
                value[nwords - 1] &= tail_mask;
                mask[nwords - 1] &= tail_mask;
            }
            if let Some(no_change) = no_change {
                for index in bitset_set_indices(no_change) {
                    if index >= wanted.size {
                        continue;
                    }
                    let word = (index / 32) as usize;
                    mask[word] &= !(1u32 << (index % 32));
                }
            }
            let mut result = wanted.clone();
            result.value = EthtoolBitsetValue::Compact {
                value,
                mask: Some(mask),
            };
            result
        }
        _ => wanted.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EthtoolBit, EthtoolBitsetValue, EthtoolHeaderAttr};
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    #[test]
    fn parses_feature_reply() {
        let raw: Vec<u8> = vec![
            0x0c, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x0d, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x02, 0x00, 0x65, 0x6e,
            0x69, 0x31, 0x6e, 0x70, 0x31, 0x00, 0x24, 0x00, 0x03, 0x80, 0x08,
            0x00, 0x02, 0x00, 0x40, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x04, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x05,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x24, 0x00,
            0x04, 0x80, 0x08, 0x00, 0x02, 0x00, 0x40, 0x00, 0x00, 0x00, 0x0c,
            0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x0c, 0x00, 0x05, 0x00, 0x08, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
            0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolFeatureParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("eni1np1"));
        assert!(parsed.wanted.is_some());
        assert!(parsed.active.is_some());
        assert!(parsed.hw.is_none());
    }

    #[test]
    fn build_requires_wanted_and_emits_set_message() {
        let header = EthtoolInterfaceHeader {
            iface_name: Some("eth0".to_string()),
            ..Default::default()
        };
        let missing = EthtoolFeatureParsed {
            header: header.clone(),
            ..Default::default()
        };
        assert!(matches!(
            missing.build().unwrap_err(),
            EthtoolError::InvalidInput(_)
        ));

        let wanted = EthtoolBitset::new(
            0,
            EthtoolBitsetValue::Bits {
                bits: vec![EthtoolBit::named("tx-checksum-ip-generic", false)],
                no_mask: false,
            },
        );
        let parsed = EthtoolFeatureParsed {
            header,
            wanted: Some(wanted.clone()),
            active: Some(EthtoolBitset::new(
                0,
                EthtoolBitsetValue::Bits {
                    bits: vec![],
                    no_mask: false,
                },
            )),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::FeatureSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(wanted)),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }

    #[test]
    fn build_converts_nomask_wanted_without_no_change() {
        let parsed = EthtoolFeatureParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            wanted: Some(EthtoolBitset::new(
                8,
                EthtoolBitsetValue::Bits {
                    bits: vec![EthtoolBit::new(
                        3,
                        Some("rx-gro".to_string()),
                        true,
                    )],
                    no_mask: true,
                },
            )),
            ..Default::default()
        };
        let set = parsed.build().unwrap();
        let wanted = set
            .attrs
            .iter()
            .find_map(|attr| match attr {
                EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(bitset)) => {
                    Some(bitset)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(
            wanted.value,
            EthtoolBitsetValue::Bits {
                bits: vec![EthtoolBit::new(
                    3,
                    Some("rx-gro".to_string()),
                    true,
                )],
                no_mask: false
            }
        );
    }

    #[test]
    fn build_masks_nomask_wanted_and_excludes_no_change_bits() {
        let parsed = EthtoolFeatureParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            wanted: Some(EthtoolBitset::new(
                4,
                EthtoolBitsetValue::Bits {
                    bits: vec![EthtoolBit::new(
                        1,
                        Some("rx-gro".to_string()),
                        true,
                    )],
                    no_mask: true,
                },
            )),
            no_change: Some(EthtoolBitset::new(
                4,
                EthtoolBitsetValue::Bits {
                    bits: vec![EthtoolBit::new(
                        2,
                        Some("vlan-challenged".to_string()),
                        true,
                    )],
                    no_mask: true,
                },
            )),
            ..Default::default()
        };
        let set = parsed.build().unwrap();
        let wanted = set
            .attrs
            .iter()
            .find_map(|attr| match attr {
                EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(bitset)) => {
                    Some(bitset)
                }
                _ => None,
            })
            .unwrap();
        let EthtoolBitsetValue::Bits {
            bits,
            no_mask: false,
        } = &wanted.value
        else {
            panic!("expected masked bitset, got {:?}", wanted.value);
        };
        let by_index: Vec<_> =
            bits.iter().map(|bit| (bit.index, bit.value)).collect();
        assert_eq!(
            by_index,
            vec![(Some(1), true), (Some(0), false), (Some(3), false),]
        );
    }

    #[test]
    fn build_converts_compact_nomask_wanted() {
        let parsed = EthtoolFeatureParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            wanted: Some(EthtoolBitset::new(
                40,
                EthtoolBitsetValue::Compact {
                    value: vec![0x1, 0x1],
                    mask: None,
                },
            )),
            no_change: Some(EthtoolBitset::new(
                40,
                EthtoolBitsetValue::Compact {
                    value: vec![0x4, 0x2],
                    mask: None,
                },
            )),
            ..Default::default()
        };
        let set = parsed.build().unwrap();
        let wanted = set
            .attrs
            .iter()
            .find_map(|attr| match attr {
                EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(bitset)) => {
                    Some(bitset)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(
            wanted.value,
            EthtoolBitsetValue::Compact {
                value: vec![0x1, 0x1],
                mask: Some(vec![0xfffffffb, 0xfd]),
            }
        );
    }
}
