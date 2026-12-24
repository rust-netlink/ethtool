// SPDX-License-Identifier: MIT

use crate::{
    header::InterfaceTarget, EthtoolAttr, EthtoolCmd, EthtoolCoalesceAttr,
    EthtoolCoalesceProfileAttr, EthtoolCoalesceSet, EthtoolError,
    EthtoolInterfaceHeader, EthtoolMessage,
};

/// Coalescing configuration of one interface, as `ethtool -c` reports it.
///
/// Unknown attributes are retained losslessly in
/// [EthtoolCoalesceParsed::other_attrs]. [EthtoolCoalesceParsed::build]
/// emits only fields holding `Some`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolCoalesceParsed {
    pub header: EthtoolInterfaceHeader,
    pub rx_usecs: Option<u32>,
    pub rx_max_frames: Option<u32>,
    pub rx_usecs_irq: Option<u32>,
    pub rx_max_frames_irq: Option<u32>,
    pub tx_usecs: Option<u32>,
    pub tx_max_frames: Option<u32>,
    pub tx_usecs_irq: Option<u32>,
    pub tx_max_frames_irq: Option<u32>,
    pub stats_block_usecs: Option<u32>,
    pub use_adaptive_rx: Option<bool>,
    pub use_adaptive_tx: Option<bool>,
    pub pkt_rate_low: Option<u32>,
    pub rx_usecs_low: Option<u32>,
    pub rx_max_frames_low: Option<u32>,
    pub tx_usecs_low: Option<u32>,
    pub tx_max_frames_low: Option<u32>,
    pub pkt_rate_high: Option<u32>,
    pub rx_usecs_high: Option<u32>,
    pub rx_max_frames_high: Option<u32>,
    pub tx_usecs_high: Option<u32>,
    pub tx_max_frames_high: Option<u32>,
    pub rate_sample_interval: Option<u32>,
    pub use_cqe_mode_tx: Option<bool>,
    pub use_cqe_mode_rx: Option<bool>,
    pub tx_aggr_max_bytes: Option<u32>,
    pub tx_aggr_max_frames: Option<u32>,
    pub tx_aggr_time_usecs: Option<u32>,
    pub rx_profile: Option<Vec<EthtoolCoalesceProfileAttr>>,
    pub tx_profile: Option<Vec<EthtoolCoalesceProfileAttr>>,
    pub rx_cqe_frames: Option<u32>,
    pub rx_cqe_nsecs: Option<u32>,
    pub other_attrs: Vec<EthtoolAttr>,
}

impl TryFrom<EthtoolMessage> for EthtoolCoalesceParsed {
    type Error = EthtoolError;

    fn try_from(msg: EthtoolMessage) -> Result<Self, Self::Error> {
        if msg.cmd != EthtoolCmd::CoalesceGetReply {
            return Err(EthtoolError::InvalidInput(format!(
                "Expected CoalesceGetReply message, got {:?}",
                msg.cmd
            )));
        }
        let mut parsed = Self::default();
        for attr in msg.attrs {
            match attr {
                EthtoolAttr::Coalesce(coalesce_attr) => match coalesce_attr {
                    EthtoolCoalesceAttr::Header(headers) => {
                        parsed.header.add_attrs(headers);
                    }
                    EthtoolCoalesceAttr::RxUsecs(value) => {
                        parsed.rx_usecs = Some(value)
                    }
                    EthtoolCoalesceAttr::RxMaxFrames(value) => {
                        parsed.rx_max_frames = Some(value)
                    }
                    EthtoolCoalesceAttr::RxUsecsIrq(value) => {
                        parsed.rx_usecs_irq = Some(value)
                    }
                    EthtoolCoalesceAttr::RxMaxFramesIrq(value) => {
                        parsed.rx_max_frames_irq = Some(value)
                    }
                    EthtoolCoalesceAttr::TxUsecs(value) => {
                        parsed.tx_usecs = Some(value)
                    }
                    EthtoolCoalesceAttr::TxMaxFrames(value) => {
                        parsed.tx_max_frames = Some(value)
                    }
                    EthtoolCoalesceAttr::TxUsecsIrq(value) => {
                        parsed.tx_usecs_irq = Some(value)
                    }
                    EthtoolCoalesceAttr::TxMaxFramesIrq(value) => {
                        parsed.tx_max_frames_irq = Some(value)
                    }
                    EthtoolCoalesceAttr::StatsBlockUsecs(value) => {
                        parsed.stats_block_usecs = Some(value)
                    }
                    EthtoolCoalesceAttr::UseAdaptiveRx(value) => {
                        parsed.use_adaptive_rx = Some(value)
                    }
                    EthtoolCoalesceAttr::UseAdaptiveTx(value) => {
                        parsed.use_adaptive_tx = Some(value)
                    }
                    EthtoolCoalesceAttr::PktRateLow(value) => {
                        parsed.pkt_rate_low = Some(value)
                    }
                    EthtoolCoalesceAttr::RxUsecsLow(value) => {
                        parsed.rx_usecs_low = Some(value)
                    }
                    EthtoolCoalesceAttr::RxMaxFramesLow(value) => {
                        parsed.rx_max_frames_low = Some(value)
                    }
                    EthtoolCoalesceAttr::TxUsecsLow(value) => {
                        parsed.tx_usecs_low = Some(value)
                    }
                    EthtoolCoalesceAttr::TxMaxFramesLow(value) => {
                        parsed.tx_max_frames_low = Some(value)
                    }
                    EthtoolCoalesceAttr::PktRateHigh(value) => {
                        parsed.pkt_rate_high = Some(value)
                    }
                    EthtoolCoalesceAttr::RxUsecsHigh(value) => {
                        parsed.rx_usecs_high = Some(value)
                    }
                    EthtoolCoalesceAttr::RxMaxFramesHigh(value) => {
                        parsed.rx_max_frames_high = Some(value)
                    }
                    EthtoolCoalesceAttr::TxUsecsHigh(value) => {
                        parsed.tx_usecs_high = Some(value)
                    }
                    EthtoolCoalesceAttr::TxMaxFramesHigh(value) => {
                        parsed.tx_max_frames_high = Some(value)
                    }
                    EthtoolCoalesceAttr::RateSampleInterval(value) => {
                        parsed.rate_sample_interval = Some(value)
                    }
                    EthtoolCoalesceAttr::UseCqeModeTx(value) => {
                        parsed.use_cqe_mode_tx = Some(value)
                    }
                    EthtoolCoalesceAttr::UseCqeModeRx(value) => {
                        parsed.use_cqe_mode_rx = Some(value)
                    }
                    EthtoolCoalesceAttr::TxAggrMaxBytes(value) => {
                        parsed.tx_aggr_max_bytes = Some(value)
                    }
                    EthtoolCoalesceAttr::TxAggrMaxFrames(value) => {
                        parsed.tx_aggr_max_frames = Some(value)
                    }
                    EthtoolCoalesceAttr::TxAggrTimeUsecs(value) => {
                        parsed.tx_aggr_time_usecs = Some(value)
                    }
                    EthtoolCoalesceAttr::RxProfile(value) => {
                        parsed.rx_profile = Some(value)
                    }
                    EthtoolCoalesceAttr::TxProfile(value) => {
                        parsed.tx_profile = Some(value)
                    }
                    EthtoolCoalesceAttr::RxCqeFrames(value) => {
                        parsed.rx_cqe_frames = Some(value)
                    }
                    EthtoolCoalesceAttr::RxCqeNsecs(value) => {
                        parsed.rx_cqe_nsecs = Some(value)
                    }
                    other => {
                        parsed.other_attrs.push(EthtoolAttr::Coalesce(other))
                    }
                },
                other => parsed.other_attrs.push(other),
            }
        }
        Ok(parsed)
    }
}

impl EthtoolCoalesceParsed {
    /// Build the `COALESCE_SET` [EthtoolMessage].
    ///
    /// Only fields holding `Some` are emitted. Unknown attributes are
    /// ignored.
    pub fn build(&self) -> Result<EthtoolMessage, EthtoolError> {
        let mut builder = match self.header.interface_target()? {
            InterfaceTarget::Name(name) => {
                EthtoolCoalesceSet::new_with_name(name)
            }
            InterfaceTarget::Index(index) => {
                EthtoolCoalesceSet::new_with_index(index)
            }
        };
        if let Some(value) = self.rx_usecs {
            builder = builder.rx_usecs(value);
        }
        if let Some(value) = self.rx_max_frames {
            builder = builder.rx_max_frames(value);
        }
        if let Some(value) = self.rx_usecs_irq {
            builder = builder.rx_usecs_irq(value);
        }
        if let Some(value) = self.rx_max_frames_irq {
            builder = builder.rx_max_frames_irq(value);
        }
        if let Some(value) = self.tx_usecs {
            builder = builder.tx_usecs(value);
        }
        if let Some(value) = self.tx_max_frames {
            builder = builder.tx_max_frames(value);
        }
        if let Some(value) = self.tx_usecs_irq {
            builder = builder.tx_usecs_irq(value);
        }
        if let Some(value) = self.tx_max_frames_irq {
            builder = builder.tx_max_frames_irq(value);
        }
        if let Some(value) = self.stats_block_usecs {
            builder = builder.stats_block_usecs(value);
        }
        if let Some(value) = self.use_adaptive_rx {
            builder = builder.use_adaptive_rx(value);
        }
        if let Some(value) = self.use_adaptive_tx {
            builder = builder.use_adaptive_tx(value);
        }
        if let Some(value) = self.pkt_rate_low {
            builder = builder.pkt_rate_low(value);
        }
        if let Some(value) = self.rx_usecs_low {
            builder = builder.rx_usecs_low(value);
        }
        if let Some(value) = self.rx_max_frames_low {
            builder = builder.rx_max_frames_low(value);
        }
        if let Some(value) = self.tx_usecs_low {
            builder = builder.tx_usecs_low(value);
        }
        if let Some(value) = self.tx_max_frames_low {
            builder = builder.tx_max_frames_low(value);
        }
        if let Some(value) = self.pkt_rate_high {
            builder = builder.pkt_rate_high(value);
        }
        if let Some(value) = self.rx_usecs_high {
            builder = builder.rx_usecs_high(value);
        }
        if let Some(value) = self.rx_max_frames_high {
            builder = builder.rx_max_frames_high(value);
        }
        if let Some(value) = self.tx_usecs_high {
            builder = builder.tx_usecs_high(value);
        }
        if let Some(value) = self.tx_max_frames_high {
            builder = builder.tx_max_frames_high(value);
        }
        if let Some(value) = self.rate_sample_interval {
            builder = builder.rate_sample_interval(value);
        }
        if let Some(value) = self.use_cqe_mode_tx {
            builder = builder.use_cqe_mode_tx(value);
        }
        if let Some(value) = self.use_cqe_mode_rx {
            builder = builder.use_cqe_mode_rx(value);
        }
        if let Some(value) = self.tx_aggr_max_bytes {
            builder = builder.tx_aggr_max_bytes(value);
        }
        if let Some(value) = self.tx_aggr_max_frames {
            builder = builder.tx_aggr_max_frames(value);
        }
        if let Some(value) = self.tx_aggr_time_usecs {
            builder = builder.tx_aggr_time_usecs(value);
        }
        if let Some(value) = self.rx_profile.clone() {
            builder = builder.rx_profile(value);
        }
        if let Some(value) = self.tx_profile.clone() {
            builder = builder.tx_profile(value);
        }
        if let Some(value) = self.rx_cqe_frames {
            builder = builder.rx_cqe_frames(value);
        }
        if let Some(value) = self.rx_cqe_nsecs {
            builder = builder.rx_cqe_nsecs(value);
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
    fn parses_coalesce_reply() {
        let raw: Vec<u8> = vec![
            0x14, 0x01, 0x00, 0x00, 0x18, 0x00, 0x01, 0x80, 0x08, 0x00, 0x01,
            0x00, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x02, 0x00, 0x65, 0x6e,
            0x70, 0x32, 0x73, 0x30, 0x00, 0x00, 0x08, 0x00, 0x02, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x08, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00,
            0x08, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x07,
            0x00, 0x01, 0x00, 0x00, 0x00, 0x05, 0x00, 0x0b, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        let header = GenlHeader::parse(&raw).unwrap();
        let msg = EthtoolMessage::parse_with_param(&raw[4..], header).unwrap();
        let parsed = EthtoolCoalesceParsed::try_from(msg).unwrap();

        assert_eq!(parsed.header.iface_name.as_deref(), Some("enp2s0"));
        assert_eq!(parsed.rx_usecs, Some(0));
        assert_eq!(parsed.rx_max_frames, Some(1));
        assert_eq!(parsed.use_adaptive_rx, Some(false));
    }

    #[test]
    fn build_emits_fields_holding_some() {
        let parsed = EthtoolCoalesceParsed {
            header: EthtoolInterfaceHeader {
                iface_name: Some("eth0".to_string()),
                ..Default::default()
            },
            rx_usecs: Some(10),
            use_adaptive_tx: Some(true),
            rx_cqe_nsecs: Some(30),
            ..Default::default()
        };
        let msg = parsed.build().unwrap();

        assert_eq!(msg.cmd, EthtoolCmd::CoalesceSet);
        assert_eq!(
            msg.attrs,
            vec![
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::RxUsecs(10)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::UseAdaptiveTx(true)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::RxCqeNsecs(30)),
            ]
        );
        let mut buffer = Vec::new();
        msg.emit(&mut buffer).unwrap();
        assert!(!buffer.is_empty());
    }
}
