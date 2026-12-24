// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolCmd, EthtoolError,
    EthtoolInterfaceHeader, EthtoolMacStatsSrc, EthtoolMessage,
    EthtoolPauseAttr, EthtoolPauseSet, EthtoolPauseStatAttr,
};

/// Pause configuration of one interface, as `ethtool -a` reports it.
///
/// A field holding `None` is not emitted by [EthtoolPauseParsed::build], so
/// a configuration parsed from a reply can be modified and applied without
/// changing what was not touched.
///
/// The statistics fields ([EthtoolPauseParsed::rx_frames],
/// [EthtoolPauseParsed::tx_frames],
/// [EthtoolPauseParsed::tx_pause_storm_events] and
/// [EthtoolPauseParsed::stats_src]) are read-only, the kernel rejects them
/// in a set request, therefore [EthtoolPauseParsed::build] ignores them.
/// Unknown attributes are retained in [EthtoolPauseParsed::other_attrs]
/// and are not emitted by `build()`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolPauseParsed {
    pub header: EthtoolInterfaceHeader,
    pub autoneg: Option<bool>,
    pub rx: Option<bool>,
    pub tx: Option<bool>,
    /// Number of received pause frames.
    pub rx_frames: Option<u64>,
    /// Number of transmitted pause frames.
    pub tx_frames: Option<u64>,
    /// Read-only, ignored by [EthtoolPauseParsed::build].
    pub tx_pause_storm_events: Option<u64>,
    /// Source of the statistics.
    pub stats_src: Option<EthtoolMacStatsSrc>,
    /// Unrecognized attributes retained losslessly.
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolPauseParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::PauseGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected PauseGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Pause(pause_attr) => match pause_attr {
                    EthtoolPauseAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolPauseAttr::Autoneg(value) => {
                        parsed.autoneg = Some(value)
                    }
                    EthtoolPauseAttr::Rx(value) => parsed.rx = Some(value),
                    EthtoolPauseAttr::Tx(value) => parsed.tx = Some(value),
                    EthtoolPauseAttr::Stats(stats) => {
                        let mut other_stats = Vec::new();
                        for stat in stats {
                            match stat {
                                EthtoolPauseStatAttr::RxFrames(value) => {
                                    parsed.rx_frames = Some(value)
                                }
                                EthtoolPauseStatAttr::TxFrames(value) => {
                                    parsed.tx_frames = Some(value)
                                }
                                EthtoolPauseStatAttr::TxPauseStormEvents(
                                    value,
                                ) => parsed.tx_pause_storm_events = Some(value),
                                other => other_stats.push(other),
                            }
                        }
                        if !other_stats.is_empty() {
                            parsed.other_attrs.push(EthtoolAttr::Pause(
                                EthtoolPauseAttr::Stats(other_stats),
                            ));
                        }
                    }
                    EthtoolPauseAttr::StatsSrc(value) => {
                        parsed.stats_src = Some(value)
                    }
                    other => parsed.other_attrs.push(EthtoolAttr::Pause(other)),
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolPauseParsed {
    /// Build the `PAUSE_SET` [EthtoolMessage].
    ///
    /// Only fields holding `Some` are emitted, the kernel keeps the current
    /// value of the other pause properties. The read-only statistics fields
    /// and the statistics source are ignored.
    ///
    /// This fails with [EthtoolError::InvalidInput] when neither
    /// [EthtoolInterfaceHeader::iface_name] nor
    /// [EthtoolInterfaceHeader::iface_index] is set or when the interface
    /// name is invalid.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => EthtoolPauseSet::new_with_name(name),
            InterfaceTarget::Index(index) => {
                EthtoolPauseSet::new_with_index(index)
            }
        };
        if let Some(autoneg) = self.autoneg {
            builder = builder.autoneg(autoneg);
        }
        if let Some(rx) = self.rx {
            builder = builder.rx(rx);
        }
        if let Some(tx) = self.tx {
            builder = builder.tx(tx);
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
    fn test_parsing_pause_netdevsim() {
        let raw: Vec<u8> = vec![
            0x16, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x05, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00,
            0x05, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00,
        ];

        // ethtool -a sim0 after ethtool -A sim0 autoneg off rx on tx on
        let msg = parse_and_round_trip(&raw);

        assert_eq!(
            msg,
            EthtoolMessage::new(
                EthtoolCmd::PauseGetReply,
                vec![
                    EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                        EthtoolHeaderAttr::DevIndex(163),
                        EthtoolHeaderAttr::DevName("sim0".to_string()),
                    ])),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(false)),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Rx(true)),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Tx(true)),
                ],
            )
        );

        let parsed = EthtoolPauseParsed::try_from(msg).unwrap();

        assert_eq!(
            parsed,
            EthtoolPauseParsed {
                header: EthtoolInterfaceHeader {
                    iface_name: Some("sim0".to_string()),
                    iface_index: Some(163),
                    ..Default::default()
                },
                autoneg: Some(false),
                rx: Some(true),
                tx: Some(true),
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_parsing_pause_stats_netdevsim() {
        let raw: Vec<u8> = vec![
            0x16, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x05, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00,
            0x05, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00, 0x08, 0x00, 0x06,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x1c, 0x00, 0x05, 0x80, 0x0c, 0x00,
            0x02, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0c,
            0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];

        // ethtool -a --include-statistics sim0
        let msg = parse_and_round_trip(&raw);

        assert_eq!(
            msg,
            EthtoolMessage::new(
                EthtoolCmd::PauseGetReply,
                vec![
                    EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                        EthtoolHeaderAttr::DevIndex(163),
                        EthtoolHeaderAttr::DevName("sim0".to_string()),
                    ])),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(false)),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Rx(true)),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Tx(true)),
                    EthtoolAttr::Pause(EthtoolPauseAttr::StatsSrc(
                        EthtoolMacStatsSrc::Aggregate
                    )),
                    EthtoolAttr::Pause(EthtoolPauseAttr::Stats(vec![
                        EthtoolPauseStatAttr::TxFrames(2),
                        EthtoolPauseStatAttr::RxFrames(1),
                    ])),
                ],
            )
        );

        let parsed = EthtoolPauseParsed::try_from(msg).unwrap();

        assert_eq!(
            parsed,
            EthtoolPauseParsed {
                header: EthtoolInterfaceHeader {
                    iface_name: Some("sim0".to_string()),
                    iface_index: Some(163),
                    ..Default::default()
                },
                autoneg: Some(false),
                rx: Some(true),
                tx: Some(true),
                rx_frames: Some(1),
                tx_frames: Some(2),
                stats_src: Some(EthtoolMacStatsSrc::Aggregate),
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_building_pause_set_netdevsim() {
        // Kernel reply to `ethtool -a sim0` with the configuration below
        // applied, captured with an nlmon device on Linux 7.3.
        let raw_reply: Vec<u8> = vec![
            0x16, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0xa3, 0x00, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x73, 0x69,
            0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x02, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x05, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00,
            0x05, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00,
        ];

        let parsed =
            EthtoolPauseParsed::try_from(parse_and_round_trip(&raw_reply))
                .unwrap();

        // Request of `ethtool -A sim0 autoneg off rx on tx on`, captured with
        // an nlmon device on Linux 7.3. The kernel resolves the interface
        // from the name, the device index of the reply is not part of the
        // request.
        let raw_request: Vec<u8> = vec![
            0x16, 0x01, 0x00, 0x00, 0x10, 0x00, 0x01, 0x80, 0x09, 0x00, 0x02,
            0x00, 0x73, 0x69, 0x6d, 0x30, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00,
            0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x03, 0x00, 0x01,
            0x00, 0x00, 0x00, 0x05, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00,
        ];

        let msg = parsed.build().unwrap();
        let header = GenlHeader {
            cmd: EthtoolCmd::PauseSet.into(),
            version: 1,
        };
        let mut buffer = Vec::new();
        header.emit(&mut buffer).unwrap();
        msg.emit(&mut buffer).unwrap();

        assert_eq!(buffer, raw_request);
    }

    #[test]
    fn parsing_rejects_wrong_command() {
        let msg = EthtoolMessage::new(EthtoolCmd::FeatureGetReply, Vec::new());
        assert!(matches!(
            EthtoolPauseParsed::try_from(msg),
            Err(EthtoolError::InvalidInput(_))
        ));
    }

    #[test]
    fn parsing_retains_unknown_attributes() {
        let msg = EthtoolMessage::new(
            EthtoolCmd::PauseGetReply,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    crate::EthtoolHeaderAttr::DevIndex(163),
                    crate::EthtoolHeaderAttr::Other(
                        netlink_packet_core::DefaultNla::new(
                            3,
                            vec![8, 0, 1, 0, 1, 0, 0, 0],
                        ),
                    ),
                ])),
                EthtoolAttr::Other(netlink_packet_core::DefaultNla::new(
                    8,
                    vec![1, 0, 0, 0],
                )),
            ],
        );

        let parsed = EthtoolPauseParsed::try_from(msg).unwrap();
        assert_eq!(parsed.header.other_attrs.len(), 1);
        assert_eq!(parsed.other_attrs.len(), 1);
    }

    #[test]
    fn build_uses_iface_name_when_both_are_defined() {
        // A parsed reply holds both, the kernel only needs one.
        let parsed = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth1".to_string()),
                iface_index: Some(3),
                ..Default::default()
            },
            ..Default::default()
        };

        let msg = parsed.build().unwrap();

        assert_eq!(
            msg.attrs,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                EthtoolHeaderAttr::DevName("eth1".to_string())
            ]))]
        );
    }

    #[test]
    fn build_accepts_iface_index_only() {
        let parsed = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_index: Some(3),
                ..Default::default()
            },
            ..Default::default()
        };

        let msg = parsed.build().unwrap();

        assert_eq!(
            msg.attrs,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                EthtoolHeaderAttr::DevIndex(3)
            ]))]
        );
    }

    #[test]
    fn build_requires_an_interface() {
        let err = EthtoolPauseParsed::default().build().unwrap_err();

        assert!(matches!(err, EthtoolError::InvalidInput(_)));
    }

    #[test]
    fn iface_name_is_limited_to_altifnamsiz() {
        let longest = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("a".repeat(127)),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(longest.build().is_ok());

        let too_long = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("a".repeat(128)),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(matches!(
            too_long.build().unwrap_err(),
            EthtoolError::InvalidInput(_)
        ));

        // The kernel would use the name in front of an embedded NUL.
        let with_nul = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0\0eth1".to_string()),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(matches!(
            with_nul.build().unwrap_err(),
            EthtoolError::InvalidInput(_)
        ));
    }

    #[test]
    fn build_ignores_read_only_fields() {
        let parsed = EthtoolPauseParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth1".to_string()),
                ..Default::default()
            },
            autoneg: Some(true),
            rx_frames: Some(1),
            tx_frames: Some(2),
            tx_pause_storm_events: Some(3),
            stats_src: Some(EthtoolMacStatsSrc::Emac),
            ..Default::default()
        };

        let msg = parsed.build().unwrap();

        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth1".to_string())
                ])),
                EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(true)),
            ]
        );
    }
}
