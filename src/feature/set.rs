// SPDX-License-Identifier: MIT

use netlink_packet_core::{NLM_F_ACK, NLM_F_REQUEST};

use crate::{
    ethtool_execute_set, header::validate_iface_name, EthtoolBit,
    EthtoolBitset, EthtoolBitsetValue, EthtoolCmd, EthtoolError,
    EthtoolFeatureParsed, EthtoolFeatureSet, EthtoolHandle, EthtoolMessage,
};

/// A target accepted by [`EthtoolFeatureHandle::set()`].
///
/// A prepared [`EthtoolMessage`] starts a raw
/// [`EthtoolFeatureSetRequest`], while an interface name starts an
/// [`EthtoolFeatureSetByNameRequest`] builder.
///
/// [`EthtoolFeatureHandle::set()`]: crate::EthtoolFeatureHandle::set
pub trait EthtoolFeatureSetTarget {
    /// The request type produced for this target.
    type Request;

    /// Create the feature set request for `handle`.
    fn into_feature_set_request(self, handle: EthtoolHandle) -> Self::Request;
}

impl EthtoolFeatureSetTarget for EthtoolMessage {
    type Request = EthtoolFeatureSetRequest;

    fn into_feature_set_request(self, handle: EthtoolHandle) -> Self::Request {
        EthtoolFeatureSetRequest::new(handle, self)
    }
}

impl EthtoolFeatureSetTarget for &str {
    type Request = EthtoolFeatureSetByNameRequest;

    fn into_feature_set_request(self, handle: EthtoolHandle) -> Self::Request {
        EthtoolFeatureSetByNameRequest::new(handle, self)
    }
}

impl EthtoolFeatureSetTarget for String {
    type Request = EthtoolFeatureSetByNameRequest;

    fn into_feature_set_request(self, handle: EthtoolHandle) -> Self::Request {
        EthtoolFeatureSetByNameRequest::new(handle, self)
    }
}

impl EthtoolFeatureSetTarget for &String {
    type Request = EthtoolFeatureSetByNameRequest;

    fn into_feature_set_request(self, handle: EthtoolHandle) -> Self::Request {
        EthtoolFeatureSetByNameRequest::new(handle, self.as_str())
    }
}

/// A request to apply an `ETHTOOL_MSG_FEATURES_SET` message.
#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolFeatureSetRequest {
    handle: EthtoolHandle,
    message: EthtoolMessage,
    flags: u16,
}

impl EthtoolFeatureSetRequest {
    pub(crate) fn new(handle: EthtoolHandle, message: EthtoolMessage) -> Self {
        Self {
            handle,
            message,
            flags: NLM_F_REQUEST | NLM_F_ACK,
        }
    }

    /// Return a mutable reference to the request message.
    pub fn message_mut(&mut self) -> &mut EthtoolMessage {
        &mut self.message
    }

    /// Override the netlink header flags.
    pub fn set_flags(mut self, flags: u16) -> Self {
        self.flags = flags;
        self
    }

    /// Execute the request.
    ///
    /// Any optional kernel reply is discarded; use
    /// [`EthtoolFeatureSetRequest::execute_with_reply()`] to inspect it.
    pub async fn execute(self) -> Result<(), EthtoolError> {
        let Self {
            handle,
            message,
            flags,
        } = self;
        ethtool_execute_set(&handle, EthtoolCmd::FeatureSet, message, flags)
            .await
            .map(|_| ())
    }

    /// Execute the request and return the optional kernel reply.
    pub async fn execute_with_reply(
        self,
    ) -> Result<Option<EthtoolMessage>, EthtoolError> {
        let Self {
            handle,
            message,
            flags,
        } = self;
        ethtool_execute_set(&handle, EthtoolCmd::FeatureSet, message, flags)
            .await
    }
}

/// Change the features of an interface by name (equivalent to
/// `ethtool -K eth1 ...`).
///
/// Features are named as `ethtool -k` names them, for example
/// `tls-hw-tx-offload`. Features that are not requested keep their state.
#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolFeatureSetByNameRequest {
    handle: EthtoolHandle,
    iface_name: String,
    features: Vec<(String, bool)>,
    flags: u16,
}

impl EthtoolFeatureSetByNameRequest {
    pub(crate) fn new(
        handle: EthtoolHandle,
        iface_name: impl Into<String>,
    ) -> Self {
        Self {
            handle,
            iface_name: iface_name.into(),
            features: Vec::new(),
            flags: NLM_F_REQUEST | NLM_F_ACK,
        }
    }

    /// Request feature `name` to be turned on or off.
    pub fn feature(mut self, name: impl Into<String>, enable: bool) -> Self {
        self.features.push((name.into(), enable));
        self
    }

    /// Override the netlink header flags.
    pub fn set_flags(mut self, flags: u16) -> Self {
        self.flags = flags;
        self
    }

    /// Send the request.
    ///
    /// The kernel only changes the features the driver lists as changeable
    /// (`ETHTOOL_A_FEATURES_HW`). To fail early on a typo or on a feature
    /// the device can not change, the changeable features are queried
    /// first, like `ethtool -K` does, and a feature that is not one of them
    /// fails with [EthtoolError::InvalidInput].
    ///
    /// The driver may still refuse a change it lists as possible, for
    /// example because the change depends on another feature. The returned
    /// bits are the requested features whose state differs from the request
    /// after the kernel applied it (the `ETHTOOL_A_FEATURES_WANTED` bitset of
    /// the reply), each holding the requested value. An empty list means
    /// every requested change took effect.
    pub async fn execute(self) -> Result<Vec<EthtoolBit>, EthtoolError> {
        let Self {
            handle,
            iface_name,
            features,
            flags,
        } = self;

        validate_iface_name(&iface_name)?;
        let config = handle.get_feature(&iface_name).await?;
        let changeable = config.hw.ok_or_else(|| {
            EthtoolError::Bug(format!(
                "Got no ETHTOOL_A_FEATURES_HW from kernel for interface \
                 `{iface_name}`"
            ))
        })?;
        let message = build_feature_set(&iface_name, &changeable, &features)?;
        let reply = EthtoolFeatureSetRequest::new(handle, message)
            .set_flags(flags)
            .execute_with_reply()
            .await?;
        match reply {
            Some(reply) => feature_set_unapplied(reply),
            None => Ok(Vec::new()),
        }
    }
}

/// Build the `FEATURES_SET` [EthtoolMessage] requesting `features` on
/// `iface_name`, resolving each feature name against the `changeable`
/// bitset of the interface.
pub(crate) fn build_feature_set(
    iface_name: &str,
    changeable: &EthtoolBitset,
    features: &[(String, bool)],
) -> Result<EthtoolMessage, EthtoolError> {
    validate_iface_name(iface_name)?;
    let EthtoolBitsetValue::Bits { bits: hw_bits, .. } = &changeable.value
    else {
        return Err(EthtoolError::Bug(
            "Got compact ETHTOOL_A_FEATURES_HW bitset from kernel, which \
             carries no feature names"
                .to_string(),
        ));
    };
    let mut bits = Vec::with_capacity(features.len());
    for (name, enable) in features {
        let changeable_bit = hw_bits.iter().find(|bit| {
            !name.is_empty()
                && bit.value
                && bit.name.as_deref() == Some(name.as_str())
        });
        let Some(bit) = changeable_bit else {
            return Err(EthtoolError::InvalidInput(format!(
                "`{name}` is not a feature `{iface_name}` can change"
            )));
        };
        let wanted_bit = match bit.index {
            Some(index) => EthtoolBit::new(index, bit.name.clone(), *enable),
            None => EthtoolBit::named(name.clone(), *enable),
        };
        bits.push(wanted_bit);
    }

    // A bitset with mask, so the kernel changes the listed bits only.
    let wanted = EthtoolBitset::new(
        changeable.size,
        EthtoolBitsetValue::Bits {
            bits,
            no_mask: false,
        },
    );
    Ok(EthtoolFeatureSet::new_with_name(iface_name)
        .wanted(wanted)
        .build())
}

/// The requested features a `FEATURES_SET` reply says were not applied.
pub(crate) fn feature_set_unapplied(
    reply: EthtoolMessage,
) -> Result<Vec<EthtoolBit>, EthtoolError> {
    let parsed = EthtoolFeatureParsed::try_from(reply)?;
    let Some(wanted) = parsed.wanted else {
        return Ok(Vec::new());
    };
    match wanted.value {
        EthtoolBitsetValue::Bits { bits, .. } => Ok(bits),
        _ => Err(EthtoolError::Bug(
            "Got compact ETHTOOL_A_FEATURES_WANTED bitset from kernel, which \
             was not requested"
                .to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use netlink_packet_core::{Emitable, ParseableParametrized};
    use netlink_packet_generic::GenlHeader;

    use super::*;
    use crate::{EthtoolAttr, EthtoolFeatureAttr, EthtoolHeaderAttr};

    /// `tx-nocache-copy` (bit 41) as the `ETHTOOL_A_FEATURES_HW` bitset of a
    /// dummy interface lists it: changeable, with the other bits left out.
    fn changeable_nocache_copy() -> EthtoolBitset {
        EthtoolBitset::new(
            64,
            EthtoolBitsetValue::Bits {
                bits: vec![EthtoolBit::new(
                    41,
                    Some("tx-nocache-copy".to_string()),
                    true,
                )],
                no_mask: false,
            },
        )
    }

    #[test]
    fn test_building_features_set_dummy() {
        // Request turning `tx-nocache-copy` on for a dummy interface, captured
        // with strace on Linux 6.18, which the kernel applied. The 16 bytes
        // netlink header is stripped.
        let raw_request: Vec<u8> = vec![
            0x0c, 0x01, 0x00, 0x00, 0x10, 0x00, 0x01, 0x80, 0x0b, 0x00, 0x02,
            0x00, 0x64, 0x75, 0x6d, 0x6d, 0x79, 0x30, 0x00, 0x00, 0x34, 0x00,
            0x03, 0x80, 0x08, 0x00, 0x02, 0x00, 0x40, 0x00, 0x00, 0x00, 0x28,
            0x00, 0x03, 0x80, 0x24, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01, 0x00,
            0x29, 0x00, 0x00, 0x00, 0x14, 0x00, 0x02, 0x00, 0x74, 0x78, 0x2d,
            0x6e, 0x6f, 0x63, 0x61, 0x63, 0x68, 0x65, 0x2d, 0x63, 0x6f, 0x70,
            0x79, 0x00, 0x04, 0x00, 0x03, 0x00,
        ];

        let msg = build_feature_set(
            "dummy0",
            &changeable_nocache_copy(),
            &[("tx-nocache-copy".to_string(), true)],
        )
        .unwrap();
        let header = GenlHeader {
            cmd: EthtoolCmd::FeatureSet.into(),
            version: 1,
        };
        let mut buffer = Vec::new();
        header.emit(&mut buffer).unwrap();
        msg.emit(&mut buffer).unwrap();

        assert_eq!(buffer, raw_request);
    }

    #[test]
    fn test_building_features_set_refuses_unchangeable_features() {
        let hw = changeable_nocache_copy();

        for name in ["tls-hw-tx-offload", ""] {
            let err =
                build_feature_set("dummy0", &hw, &[(name.to_string(), true)])
                    .unwrap_err();
            assert!(matches!(err, EthtoolError::InvalidInput(_)), "{err:?}");
        }

        let mut fixed = hw.clone();
        if let EthtoolBitsetValue::Bits { bits, .. } = &mut fixed.value {
            bits[0].value = false;
        }
        let err = build_feature_set(
            "dummy0",
            &fixed,
            &[("tx-nocache-copy".to_string(), true)],
        )
        .unwrap_err();
        assert!(matches!(err, EthtoolError::InvalidInput(_)), "{err:?}");
    }

    #[test]
    fn test_parsing_features_set_reply_dummy() {
        // Kernel reply to the request of `test_building_features_set_dummy`,
        // captured with strace on Linux 6.18: nothing of the request is left
        // unapplied (empty `WANTED`) and `tx-nocache-copy` became active.
        let raw: Vec<u8> = vec![
            0x0c, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x02, 0x00, 0x64, 0x75,
            0x6d, 0x6d, 0x79, 0x30, 0x00, 0x00, 0x10, 0x00, 0x03, 0x80, 0x08,
            0x00, 0x02, 0x00, 0x40, 0x00, 0x00, 0x00, 0x04, 0x00, 0x03, 0x80,
            0x34, 0x00, 0x04, 0x80, 0x08, 0x00, 0x02, 0x00, 0x40, 0x00, 0x00,
            0x00, 0x28, 0x00, 0x03, 0x80, 0x24, 0x00, 0x01, 0x80, 0x08, 0x00,
            0x01, 0x00, 0x29, 0x00, 0x00, 0x00, 0x14, 0x00, 0x02, 0x00, 0x74,
            0x78, 0x2d, 0x6e, 0x6f, 0x63, 0x61, 0x63, 0x68, 0x65, 0x2d, 0x63,
            0x6f, 0x70, 0x79, 0x00, 0x04, 0x00, 0x03, 0x00,
        ];

        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let mut buffer = Vec::new();
        header.emit(&mut buffer).unwrap();
        msg.emit(&mut buffer).unwrap();
        assert_eq!(buffer, raw);

        assert_eq!(
            msg,
            EthtoolMessage::new(
                EthtoolCmd::FeatureSetReply,
                vec![
                    EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                        EthtoolHeaderAttr::DevIndex(2),
                        EthtoolHeaderAttr::DevName("dummy0".to_string()),
                    ])),
                    EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(
                        EthtoolBitset::new(
                            64,
                            EthtoolBitsetValue::Bits {
                                bits: Vec::new(),
                                no_mask: false,
                            },
                        )
                    )),
                    EthtoolAttr::Feature(EthtoolFeatureAttr::Active(
                        changeable_nocache_copy()
                    )),
                ],
            )
        );
        assert_eq!(feature_set_unapplied(msg).unwrap(), Vec::new());
    }

    #[test]
    fn test_feature_set_unapplied_reports_requested_values() {
        let reply = EthtoolMessage::new(
            EthtoolCmd::FeatureSetReply,
            vec![EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(
                EthtoolBitset::new(
                    64,
                    EthtoolBitsetValue::Bits {
                        bits: vec![
                            EthtoolBit::new(
                                41,
                                Some("tx-nocache-copy".to_string()),
                                true,
                            ),
                            EthtoolBit::new(
                                42,
                                Some("rx-gro".to_string()),
                                false,
                            ),
                        ],
                        no_mask: false,
                    },
                ),
            ))],
        );

        assert_eq!(
            feature_set_unapplied(reply).unwrap(),
            vec![
                EthtoolBit::new(41, Some("tx-nocache-copy".to_string()), true,),
                EthtoolBit::new(42, Some("rx-gro".to_string()), false),
            ]
        );
    }

    #[test]
    fn test_feature_set_unapplied_requires_verbose_bitset() {
        let reply = EthtoolMessage::new(
            EthtoolCmd::FeatureSetReply,
            vec![EthtoolAttr::Feature(EthtoolFeatureAttr::Wanted(
                EthtoolBitset::new(
                    64,
                    EthtoolBitsetValue::Compact {
                        value: vec![0, 0],
                        mask: Some(vec![0, 0]),
                    },
                ),
            ))],
        );

        assert!(matches!(
            feature_set_unapplied(reply),
            Err(EthtoolError::Bug(_))
        ));
    }
}
