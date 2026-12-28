// SPDX-License-Identifier: MIT

use std::{collections::BTreeMap, marker::PhantomData};

use netlink_packet_core::{Nla, NLA_TYPE_MASK};

use crate::{
    EthtoolAttr, EthtoolBitset, EthtoolChannelAttr, EthtoolCmd,
    EthtoolCoalesceAttr, EthtoolCoalesceProfileAttr, EthtoolFeatureAttr,
    EthtoolFecAttr, EthtoolHeaderAttr, EthtoolHeaderFlags, EthtoolLinkModeAttr,
    EthtoolLinkModeControllerSubordinateCfg, EthtoolLinkModeDuplex,
    EthtoolLinkStateAttr, EthtoolMessage, EthtoolModuleEepromAttr,
    EthtoolPauseAttr, EthtoolRingAttr, EthtoolTcpDataSplit, EthtoolTsInfoAttr,
};

const HEADER_KIND: u16 = 1;

/// Subsystem scope of top-level ethtool attributes.
///
/// Attribute kind values are only unique within one subsystem: for example,
/// `ETHTOOL_A_PAUSE_HEADER`, `ETHTOOL_A_FEATURES_HEADER` and
/// `ETHTOOL_A_CHANNELS_HEADER` all use kind 1. The scope keeps attributes
/// from different subsystems from replacing each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum AttrScope {
    Pause,
    Feature,
    LinkMode,
    LinkState,
    Ring,
    Coalesce,
    TsInfo,
    Fec,
    Channel,
    ModuleEeprom,
    Other,
}

impl AttrScope {
    fn from_attr(attr: &EthtoolAttr) -> Self {
        match attr {
            EthtoolAttr::Pause(_) => Self::Pause,
            EthtoolAttr::Feature(_) => Self::Feature,
            EthtoolAttr::LinkMode(_) => Self::LinkMode,
            EthtoolAttr::LinkState(_) => Self::LinkState,
            EthtoolAttr::Ring(_) => Self::Ring,
            EthtoolAttr::Coalesce(_) => Self::Coalesce,
            EthtoolAttr::TsInfo(_) => Self::TsInfo,
            EthtoolAttr::Fec(_) => Self::Fec,
            EthtoolAttr::Channel(_) => Self::Channel,
            EthtoolAttr::ModuleEeprom(_) => Self::ModuleEeprom,
            EthtoolAttr::Other(_) => Self::Other,
            _ => Self::Other,
        }
    }

    fn from_cmd(cmd: EthtoolCmd) -> Self {
        match cmd {
            EthtoolCmd::PauseGet | EthtoolCmd::PauseSet => Self::Pause,
            EthtoolCmd::FeatureGet | EthtoolCmd::FeatureSet => Self::Feature,
            EthtoolCmd::LinkModeGet | EthtoolCmd::LinkModeSet => Self::LinkMode,
            EthtoolCmd::LinkStateGet => Self::LinkState,
            EthtoolCmd::RingGet | EthtoolCmd::RingSet => Self::Ring,
            EthtoolCmd::CoalesceGet | EthtoolCmd::CoalesceSet => Self::Coalesce,
            EthtoolCmd::TsInfoGet => Self::TsInfo,
            EthtoolCmd::FecGet | EthtoolCmd::FecSet => Self::Fec,
            EthtoolCmd::ChannelGet | EthtoolCmd::ChannelSet => Self::Channel,
            EthtoolCmd::ModuleEepromGet => Self::ModuleEeprom,
            _ => Self::Other,
        }
    }
}

fn attr_key(attr: &EthtoolAttr) -> (AttrScope, u16) {
    (AttrScope::from_attr(attr), attr.kind_bare())
}

/// Extract the header attributes when `attr` is the header attribute of
/// `scope`, otherwise give `attr` back so it can be stored as a regular
/// attribute.
fn into_header_attrs(
    scope: AttrScope,
    attr: EthtoolAttr,
) -> Result<Vec<EthtoolHeaderAttr>, EthtoolAttr> {
    if AttrScope::from_attr(&attr) != scope {
        return Err(attr);
    }
    match attr {
        EthtoolAttr::Pause(EthtoolPauseAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::Feature(EthtoolFeatureAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(attrs)) => {
            Ok(attrs)
        }
        EthtoolAttr::Ring(EthtoolRingAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::TsInfo(EthtoolTsInfoAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::Fec(EthtoolFecAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::Channel(EthtoolChannelAttr::Header(attrs)) => Ok(attrs),
        EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(attrs)) => {
            Ok(attrs)
        }
        other => Err(other),
    }
}

/// Sort header attributes by kind, keeping the last value of each kind.
fn normalize_header(
    header: impl IntoIterator<Item = EthtoolHeaderAttr>,
) -> Vec<EthtoolHeaderAttr> {
    let mut by_kind = BTreeMap::new();
    for attr in header {
        by_kind.insert(attr.kind_bare(), attr);
    }
    by_kind.into_values().collect()
}

/// Helper struct for building [`EthtoolMessage`].
///
/// Commands are selected with a command-specific type such as
/// [`EthtoolPauseGet`]. The builder is independent from an
/// [`EthtoolHandle`](crate::EthtoolHandle), so messages can be prepared and
/// reused before they are sent.
///
/// Attributes are emitted sorted by attribute kind, independent of the order
/// in which the builder methods are called. Calling a typed setter more than
/// once keeps only the last value.
#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolMessageBuilder<T> {
    cmd: EthtoolCmd,
    header: Vec<EthtoolHeaderAttr>,
    attrs: BTreeMap<(AttrScope, u16), Vec<EthtoolAttr>>,
    marker: PhantomData<T>,
}

impl<T> EthtoolMessageBuilder<T> {
    fn new(cmd: EthtoolCmd) -> Self {
        Self {
            cmd,
            header: Vec::new(),
            attrs: BTreeMap::new(),
            marker: PhantomData,
        }
    }

    /// Set the target interface name in the ethtool request header.
    pub fn dev_name(mut self, name: impl Into<String>) -> Self {
        self.set_header_identity(EthtoolHeaderAttr::DevName(name.into()));
        self
    }

    /// Set the target interface index in the ethtool request header.
    pub fn dev_index(mut self, ifindex: u32) -> Self {
        self.set_header_identity(EthtoolHeaderAttr::DevIndex(ifindex));
        self
    }

    /// Set the `ETHTOOL_A_HEADER_FLAGS` request header value.
    pub fn header_flags(mut self, flags: EthtoolHeaderFlags) -> Self {
        self.header
            .retain(|header| !matches!(header, EthtoolHeaderAttr::Flags(_)));
        self.header.push(EthtoolHeaderAttr::Flags(flags));
        self
    }

    /// Append an arbitrary netlink attribute to the message.
    ///
    /// When `attribute` is the header attribute of this message's subsystem,
    /// its sub-attributes are appended to the builder-managed header. Other
    /// attributes are appended in insertion order for the same attribute
    /// kind; use [`EthtoolMessageBuilder::replace_attribute()`] to keep only
    /// one value for an attribute kind.
    pub fn append_attribute(mut self, attribute: EthtoolAttr) -> Self {
        match into_header_attrs(AttrScope::from_cmd(self.cmd), attribute) {
            Ok(header) => self.header.extend(header),
            Err(attribute) => {
                self.attrs
                    .entry(attr_key(&attribute))
                    .or_default()
                    .push(attribute);
            }
        }
        self
    }

    /// Add `attribute`, replacing any existing attributes of the same
    /// subsystem and kind.
    ///
    /// When `attribute` is the header attribute of this message's subsystem,
    /// its sub-attributes replace the builder-managed header.
    pub fn replace_attribute(mut self, attribute: EthtoolAttr) -> Self {
        match into_header_attrs(AttrScope::from_cmd(self.cmd), attribute) {
            Ok(header) => self.header = header,
            Err(attribute) => {
                self.attrs.insert(attr_key(&attribute), vec![attribute]);
            }
        }
        self
    }

    /// Remove all attributes of `kind` belonging to this message's subsystem.
    ///
    /// `kind` is masked with [`NLA_TYPE_MASK`], so flag-bearing kinds such as
    /// a nested attribute kind can be passed directly. Removing the header
    /// kind clears the header attributes.
    pub fn remove_attribute(mut self, kind: u16) -> Self {
        let kind = kind & NLA_TYPE_MASK;
        if kind == HEADER_KIND {
            self.header.clear();
        } else {
            self.attrs.remove(&(AttrScope::from_cmd(self.cmd), kind));
        }
        self
    }

    /// Build the ethtool message.
    pub fn build(self) -> EthtoolMessage {
        let capacity = 1 + self.attrs.values().map(Vec::len).sum::<usize>();
        let mut attrs = Vec::with_capacity(capacity);
        attrs.push(header_attr(self.cmd, normalize_header(self.header)));
        for (_, mut values) in self.attrs {
            attrs.append(&mut values);
        }
        EthtoolMessage::new(self.cmd, attrs)
    }

    fn set_header_identity(&mut self, identity: EthtoolHeaderAttr) {
        if let Some(index) = self.header.iter().position(|header| {
            matches!(
                header,
                EthtoolHeaderAttr::DevIndex(_) | EthtoolHeaderAttr::DevName(_)
            )
        }) {
            self.header[index] = identity;
        } else {
            self.header.push(identity);
        }
    }
}

fn header_attr(cmd: EthtoolCmd, header: Vec<EthtoolHeaderAttr>) -> EthtoolAttr {
    match cmd {
        EthtoolCmd::PauseGet | EthtoolCmd::PauseSet => {
            EthtoolAttr::Pause(EthtoolPauseAttr::Header(header))
        }
        EthtoolCmd::FeatureGet | EthtoolCmd::FeatureSet => {
            EthtoolAttr::Feature(EthtoolFeatureAttr::Header(header))
        }
        EthtoolCmd::LinkModeGet | EthtoolCmd::LinkModeSet => {
            EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(header))
        }
        EthtoolCmd::LinkStateGet => {
            EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(header))
        }
        EthtoolCmd::RingGet | EthtoolCmd::RingSet => {
            EthtoolAttr::Ring(EthtoolRingAttr::Header(header))
        }
        EthtoolCmd::CoalesceGet | EthtoolCmd::CoalesceSet => {
            EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(header))
        }
        EthtoolCmd::TsInfoGet => {
            EthtoolAttr::TsInfo(EthtoolTsInfoAttr::Header(header))
        }
        EthtoolCmd::FecGet | EthtoolCmd::FecSet => {
            EthtoolAttr::Fec(EthtoolFecAttr::Header(header))
        }
        EthtoolCmd::ChannelGet | EthtoolCmd::ChannelSet => {
            EthtoolAttr::Channel(EthtoolChannelAttr::Header(header))
        }
        EthtoolCmd::ModuleEepromGet => {
            EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(header))
        }
        _ => unreachable!(
            "reply or unknown commands are never built as requests"
        ),
    }
}

macro_rules! define_message_type {
    ($(#[$meta:meta])* $name:ident, $cmd:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default)]
        #[non_exhaustive]
        pub struct $name;

        impl $name {
            /// Start building the message. No target interface means a dump
            /// for query commands.
            pub fn new() -> EthtoolMessageBuilder<Self> {
                EthtoolMessageBuilder::new(EthtoolCmd::$cmd)
            }

            /// Start building a message for the named interface.
            pub fn new_with_name(
                name: impl Into<String>,
            ) -> EthtoolMessageBuilder<Self> {
                Self::new().dev_name(name)
            }

            /// Start building a message for the interface index.
            pub fn new_with_index(
                ifindex: u32,
            ) -> EthtoolMessageBuilder<Self> {
                Self::new().dev_index(ifindex)
            }
        }
    };
}

define_message_type!(
    /// Build an `ETHTOOL_MSG_PAUSE_GET` request.
    EthtoolPauseGet,
    PauseGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_PAUSE_SET` request.
    EthtoolPauseSet,
    PauseSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_FEATURES_GET` request.
    EthtoolFeatureGet,
    FeatureGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_FEATURES_SET` request.
    EthtoolFeatureSet,
    FeatureSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_LINKMODES_GET` request.
    EthtoolLinkModeGet,
    LinkModeGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_LINKMODES_SET` request.
    EthtoolLinkModeSet,
    LinkModeSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_LINKSTATE_GET` request.
    EthtoolLinkStateGet,
    LinkStateGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_RINGS_GET` request.
    EthtoolRingGet,
    RingGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_RINGS_SET` request.
    EthtoolRingSet,
    RingSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_COALESCE_GET` request.
    EthtoolCoalesceGet,
    CoalesceGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_COALESCE_SET` request.
    EthtoolCoalesceSet,
    CoalesceSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_TSINFO_GET` request.
    EthtoolTsInfoGet,
    TsInfoGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_FEC_GET` request.
    EthtoolFecGet,
    FecGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_FEC_SET` request.
    EthtoolFecSet,
    FecSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_CHANNELS_GET` request.
    EthtoolChannelGet,
    ChannelGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_CHANNELS_SET` request.
    EthtoolChannelSet,
    ChannelSet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_MODULE_EEPROM_GET` request.
    EthtoolModuleEepromGet,
    ModuleEepromGet
);

impl EthtoolMessageBuilder<EthtoolPauseSet> {
    /// Set pause auto-negotiation.
    pub fn autoneg(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(
            enabled,
        )))
    }

    /// Set RX pause frames.
    pub fn rx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Rx(
            enabled,
        )))
    }

    /// Set TX pause frames.
    pub fn tx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Tx(
            enabled,
        )))
    }
}

impl EthtoolMessageBuilder<EthtoolChannelSet> {
    /// Set the number of RX channels.
    pub fn rx_count(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Channel(
            EthtoolChannelAttr::RxCount(count),
        ))
    }

    /// Set the number of TX channels.
    pub fn tx_count(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Channel(
            EthtoolChannelAttr::TxCount(count),
        ))
    }

    /// Set the number of other channels.
    pub fn other_count(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Channel(
            EthtoolChannelAttr::OtherCount(count),
        ))
    }

    /// Set the number of combined channels.
    pub fn combined_count(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Channel(
            EthtoolChannelAttr::CombinedCount(count),
        ))
    }
}

impl EthtoolMessageBuilder<EthtoolFeatureSet> {
    /// Set the requested feature bitset (`ETHTOOL_A_FEATURES_WANTED`).
    pub fn wanted(self, wanted: EthtoolBitset) -> Self {
        self.replace_attribute(EthtoolAttr::Feature(
            EthtoolFeatureAttr::Wanted(wanted),
        ))
    }
}

impl EthtoolMessageBuilder<EthtoolRingSet> {
    /// Set the number of RX ring entries.
    pub fn rx(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::Rx(count)))
    }

    /// Set the number of mini RX ring entries.
    pub fn rx_mini(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::RxMini(
            count,
        )))
    }

    /// Set the number of jumbo RX ring entries.
    pub fn rx_jumbo(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::RxJumbo(
            count,
        )))
    }

    /// Set the number of TX ring entries.
    pub fn tx(self, count: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::Tx(count)))
    }

    /// Set the RX buffer length.
    pub fn rx_buf_len(self, len: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::RxBufLen(
            len,
        )))
    }

    /// Set the TCP header/data split mode.
    pub fn tcp_data_split(self, mode: EthtoolTcpDataSplit) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(
            EthtoolRingAttr::TcpDataSplit(mode),
        ))
    }

    /// Set the completion queue entry size.
    pub fn cqe_size(self, size: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::CqeSize(
            size,
        )))
    }

    /// Enable or disable TX push.
    pub fn tx_push(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Ring(EthtoolRingAttr::TxPush(
            enabled,
        )))
    }
}

impl EthtoolMessageBuilder<EthtoolLinkModeSet> {
    /// Set auto-negotiation.
    pub fn autoneg(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::Autoneg(enabled),
        ))
    }

    /// Set advertised link modes (`ETHTOOL_A_LINKMODES_OURS`).
    pub fn ours(self, modes: EthtoolBitset) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::Ours(modes),
        ))
    }

    /// Set the link speed.
    pub fn speed(self, speed: u32) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::Speed(speed),
        ))
    }

    /// Set the link duplex mode.
    pub fn duplex(self, duplex: EthtoolLinkModeDuplex) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::Duplex(duplex),
        ))
    }

    /// Set the controller/subordinate preference.
    pub fn controller_subordinate_cfg(
        self,
        cfg: EthtoolLinkModeControllerSubordinateCfg,
    ) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::ControllerSubordinateCfg(cfg),
        ))
    }

    /// Set the number of lanes.
    pub fn lanes(self, lanes: u32) -> Self {
        self.replace_attribute(EthtoolAttr::LinkMode(
            EthtoolLinkModeAttr::Lanes(lanes),
        ))
    }
}

impl EthtoolMessageBuilder<EthtoolCoalesceSet> {
    pub fn rx_usecs(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxUsecs(value),
        ))
    }

    pub fn rx_max_frames(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxMaxFrames(value),
        ))
    }

    pub fn rx_usecs_irq(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxUsecsIrq(value),
        ))
    }

    pub fn rx_max_frames_irq(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxMaxFramesIrq(value),
        ))
    }

    pub fn tx_usecs(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxUsecs(value),
        ))
    }

    pub fn tx_max_frames(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxMaxFrames(value),
        ))
    }

    pub fn tx_usecs_irq(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxUsecsIrq(value),
        ))
    }

    pub fn tx_max_frames_irq(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxMaxFramesIrq(value),
        ))
    }

    pub fn stats_block_usecs(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::StatsBlockUsecs(value),
        ))
    }

    pub fn use_adaptive_rx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::UseAdaptiveRx(enabled),
        ))
    }

    pub fn use_adaptive_tx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::UseAdaptiveTx(enabled),
        ))
    }

    pub fn pkt_rate_low(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::PktRateLow(value),
        ))
    }

    pub fn rx_usecs_low(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxUsecsLow(value),
        ))
    }

    pub fn rx_max_frames_low(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxMaxFramesLow(value),
        ))
    }

    pub fn tx_usecs_low(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxUsecsLow(value),
        ))
    }

    pub fn tx_max_frames_low(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxMaxFramesLow(value),
        ))
    }

    pub fn pkt_rate_high(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::PktRateHigh(value),
        ))
    }

    pub fn rx_usecs_high(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxUsecsHigh(value),
        ))
    }

    pub fn rx_max_frames_high(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxMaxFramesHigh(value),
        ))
    }

    pub fn tx_usecs_high(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxUsecsHigh(value),
        ))
    }

    pub fn tx_max_frames_high(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxMaxFramesHigh(value),
        ))
    }

    pub fn rate_sample_interval(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RateSampleInterval(value),
        ))
    }

    pub fn use_cqe_mode_tx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::UseCqeModeTx(enabled),
        ))
    }

    pub fn use_cqe_mode_rx(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::UseCqeModeRx(enabled),
        ))
    }

    pub fn tx_aggr_max_bytes(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxAggrMaxBytes(value),
        ))
    }

    pub fn tx_aggr_max_frames(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxAggrMaxFrames(value),
        ))
    }

    pub fn tx_aggr_time_usecs(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxAggrTimeUsecs(value),
        ))
    }

    pub fn rx_profile(self, profile: Vec<EthtoolCoalesceProfileAttr>) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxProfile(profile),
        ))
    }

    pub fn tx_profile(self, profile: Vec<EthtoolCoalesceProfileAttr>) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::TxProfile(profile),
        ))
    }

    pub fn rx_cqe_frames(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxCqeFrames(value),
        ))
    }

    pub fn rx_cqe_nsecs(self, value: u32) -> Self {
        self.replace_attribute(EthtoolAttr::Coalesce(
            EthtoolCoalesceAttr::RxCqeNsecs(value),
        ))
    }
}

impl EthtoolMessageBuilder<EthtoolFecSet> {
    /// Set the requested FEC modes bitset.
    pub fn modes(self, modes: EthtoolBitset) -> Self {
        self.replace_attribute(EthtoolAttr::Fec(EthtoolFecAttr::Modes(modes)))
    }

    /// Set FEC auto selection.
    pub fn auto(self, enabled: bool) -> Self {
        self.replace_attribute(EthtoolAttr::Fec(EthtoolFecAttr::Auto(enabled)))
    }
}

impl EthtoolMessageBuilder<EthtoolModuleEepromGet> {
    /// Set the EEPROM read offset.
    pub fn offset(self, offset: u32) -> Self {
        self.replace_attribute(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Offset(offset),
        ))
    }

    /// Set the number of EEPROM bytes to read.
    pub fn length(self, length: u32) -> Self {
        self.replace_attribute(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Length(length),
        ))
    }

    /// Set the EEPROM page.
    pub fn page(self, page: u8) -> Self {
        self.replace_attribute(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Page(page),
        ))
    }

    /// Set the EEPROM bank.
    pub fn bank(self, bank: u8) -> Self {
        self.replace_attribute(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Bank(bank),
        ))
    }

    /// Set the EEPROM I2C address.
    pub fn i2c_address(self, address: u8) -> Self {
        self.replace_attribute(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::I2cAddress(address),
        ))
    }
}

#[cfg(test)]
mod tests {
    use netlink_packet_core::Nla;

    use super::*;
    use crate::{
        handle::is_dump, EthtoolChannelAttr, EthtoolFeatureAttr,
        EthtoolHeaderAttr, EthtoolModuleEepromAttr, EthtoolPauseAttr,
        EthtoolRingAttr,
    };

    #[test]
    fn query_without_device_is_a_dump() {
        let message = EthtoolPauseGet::new().build();

        assert_eq!(message.cmd, EthtoolCmd::PauseGet);
        assert!(is_dump(&message));
        assert_eq!(
            message.attrs,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(Vec::new()))]
        );
    }

    #[test]
    fn device_target_and_flags_are_added_to_the_header() {
        let message = EthtoolFeatureGet::new_with_name("eth0")
            .header_flags(EthtoolHeaderFlags::CompactBitsets)
            .build();

        assert!(!is_dump(&message));
        assert_eq!(
            message.attrs,
            vec![EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                EthtoolHeaderAttr::DevName("eth0".to_string()),
                EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::CompactBitsets),
            ]))]
        );
    }

    #[test]
    fn header_attribute_order_is_independent_of_call_order() {
        let name_first = EthtoolFeatureGet::new()
            .dev_name("eth0")
            .header_flags(EthtoolHeaderFlags::CompactBitsets)
            .build();
        let flags_first = EthtoolFeatureGet::new()
            .header_flags(EthtoolHeaderFlags::CompactBitsets)
            .dev_name("eth0")
            .build();

        assert_eq!(name_first, flags_first);
        assert_eq!(
            name_first.attrs,
            vec![EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                EthtoolHeaderAttr::DevName("eth0".to_string()),
                EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::CompactBitsets),
            ]))]
        );
    }

    #[test]
    fn the_last_device_target_wins() {
        let message =
            EthtoolRingGet::new_with_name("eth0").dev_index(7).build();

        assert_eq!(
            message.attrs,
            vec![EthtoolAttr::Ring(EthtoolRingAttr::Header(vec![
                EthtoolHeaderAttr::DevIndex(7),
            ]))]
        );
    }

    #[test]
    fn repeated_typed_setters_replace_previous_value() {
        let message = EthtoolPauseSet::new_with_name("eth0")
            .tx(true)
            .rx(true)
            .autoneg(true)
            .rx(false)
            .autoneg(false)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(false)),
                EthtoolAttr::Pause(EthtoolPauseAttr::Rx(false)),
                EthtoolAttr::Pause(EthtoolPauseAttr::Tx(true)),
            ]
        );
    }

    #[test]
    fn attribute_order_is_independent_of_call_order() {
        let forward = EthtoolChannelSet::new_with_name("eth0")
            .rx_count(1)
            .tx_count(2)
            .other_count(3)
            .combined_count(4)
            .build();
        let reverse = EthtoolChannelSet::new_with_name("eth0")
            .combined_count(4)
            .other_count(3)
            .tx_count(2)
            .rx_count(1)
            .build();

        assert_eq!(forward, reverse);
        assert_eq!(
            forward.attrs,
            vec![
                EthtoolAttr::Channel(EthtoolChannelAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Channel(EthtoolChannelAttr::RxCount(1)),
                EthtoolAttr::Channel(EthtoolChannelAttr::TxCount(2)),
                EthtoolAttr::Channel(EthtoolChannelAttr::OtherCount(3)),
                EthtoolAttr::Channel(EthtoolChannelAttr::CombinedCount(4)),
            ]
        );
    }

    #[test]
    fn channel_counts_are_part_of_the_message() {
        let message = EthtoolChannelSet::new_with_name("eth0")
            .rx_count(1)
            .tx_count(2)
            .other_count(3)
            .combined_count(4)
            .build();

        assert_eq!(message.cmd, EthtoolCmd::ChannelSet);
        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Channel(EthtoolChannelAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Channel(EthtoolChannelAttr::RxCount(1)),
                EthtoolAttr::Channel(EthtoolChannelAttr::TxCount(2)),
                EthtoolAttr::Channel(EthtoolChannelAttr::OtherCount(3)),
                EthtoolAttr::Channel(EthtoolChannelAttr::CombinedCount(4)),
            ]
        );
    }

    #[test]
    fn module_eeprom_fields_are_part_of_the_message() {
        let message = EthtoolModuleEepromGet::new_with_index(2)
            .offset(10)
            .length(20)
            .page(1)
            .bank(2)
            .i2c_address(0x50)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(
                    vec![EthtoolHeaderAttr::DevIndex(2)],
                )),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Offset(10)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Length(20)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Page(1)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Bank(2)),
                EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::I2cAddress(
                    0x50
                ),),
            ]
        );
    }

    #[test]
    fn replace_attribute_replaces_only_same_subsystem_and_kind() {
        let message = EthtoolPauseSet::new_with_name("eth0")
            .append_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(
                true,
            )))
            .append_attribute(EthtoolAttr::Channel(EthtoolChannelAttr::RxMax(
                4,
            )))
            .replace_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(
                false,
            )))
            .replace_attribute(EthtoolAttr::Channel(EthtoolChannelAttr::RxMax(
                8,
            )))
            .build();

        // `Pause::Autoneg` and `Channel::RxMax` share bare attribute kind 2
        // but belong to different subsystems, so both must be kept.
        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(false)),
                EthtoolAttr::Channel(EthtoolChannelAttr::RxMax(8)),
            ]
        );
    }

    #[test]
    fn append_attribute_preserves_order_of_same_kind_attributes() {
        let message = EthtoolPauseSet::new_with_name("eth0")
            .append_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Rx(true)))
            .append_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Rx(false)))
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Pause(EthtoolPauseAttr::Rx(true)),
                EthtoolAttr::Pause(EthtoolPauseAttr::Rx(false)),
            ]
        );
    }

    #[test]
    fn remove_attribute_removes_matching_attribute() {
        let rx_kind = EthtoolPauseAttr::Rx(true).kind();
        let message = EthtoolPauseSet::new_with_name("eth0")
            .autoneg(true)
            .rx(true)
            .remove_attribute(rx_kind)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(true)),
            ]
        );
    }

    #[test]
    fn raw_header_attributes_merge_with_builder_header() {
        let message = EthtoolPauseSet::new_with_name("eth0")
            .append_attribute(EthtoolAttr::Pause(EthtoolPauseAttr::Header(
                vec![EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::Stats)],
            )))
            .build();

        assert_eq!(
            message.attrs,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                EthtoolHeaderAttr::DevName("eth0".to_string()),
                EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::Stats),
            ]))]
        );
    }

    #[test]
    fn set_builders_emit_set_commands() {
        assert_eq!(
            EthtoolFeatureSet::new_with_name("eth0").build().cmd,
            EthtoolCmd::FeatureSet
        );
        assert_eq!(
            EthtoolRingSet::new_with_name("eth0").build().cmd,
            EthtoolCmd::RingSet
        );
        assert_eq!(
            EthtoolCoalesceSet::new_with_name("eth0").build().cmd,
            EthtoolCmd::CoalesceSet
        );
        assert_eq!(
            EthtoolLinkModeSet::new_with_name("eth0").build().cmd,
            EthtoolCmd::LinkModeSet
        );
        assert_eq!(
            EthtoolFecSet::new_with_name("eth0").build().cmd,
            EthtoolCmd::FecSet
        );
    }

    #[test]
    fn ring_set_attributes_are_part_of_the_message() {
        let message = EthtoolRingSet::new_with_name("eth0")
            .tx(512)
            .rx(256)
            .tx_push(true)
            .tcp_data_split(EthtoolTcpDataSplit::Enabled)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Ring(EthtoolRingAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Ring(EthtoolRingAttr::Rx(256)),
                EthtoolAttr::Ring(EthtoolRingAttr::Tx(512)),
                EthtoolAttr::Ring(EthtoolRingAttr::TcpDataSplit(
                    EthtoolTcpDataSplit::Enabled
                )),
                EthtoolAttr::Ring(EthtoolRingAttr::TxPush(true)),
            ]
        );
    }

    #[test]
    fn fec_set_attributes_are_part_of_the_message() {
        let modes = EthtoolBitset::new(
            1,
            crate::EthtoolBitsetValue::Bits {
                bits: vec![crate::EthtoolBit::named("RS", true)],
                no_mask: true,
            },
        );
        let message = EthtoolFecSet::new_with_name("eth0")
            .auto(false)
            .modes(modes.clone())
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Fec(EthtoolFecAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Fec(EthtoolFecAttr::Modes(modes)),
                EthtoolAttr::Fec(EthtoolFecAttr::Auto(false)),
            ]
        );
    }

    #[test]
    fn link_mode_set_attributes_are_part_of_the_message() {
        let message = EthtoolLinkModeSet::new_with_name("eth0")
            .lanes(4)
            .duplex(EthtoolLinkModeDuplex::Full)
            .speed(1000)
            .autoneg(false)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Autoneg(false)),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Speed(1000)),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Duplex(
                    EthtoolLinkModeDuplex::Full
                )),
                EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Lanes(4)),
            ]
        );
    }

    #[test]
    fn coalesce_set_attributes_are_part_of_the_message() {
        let message = EthtoolCoalesceSet::new_with_name("eth0")
            .rx_usecs(10)
            .rx_max_frames(20)
            .use_adaptive_rx(true)
            .use_cqe_mode_tx(false)
            .rx_cqe_nsecs(30)
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::RxUsecs(10)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::RxMaxFrames(20)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::UseAdaptiveRx(true)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::UseCqeModeTx(false)),
                EthtoolAttr::Coalesce(EthtoolCoalesceAttr::RxCqeNsecs(30)),
            ]
        );
    }

    #[test]
    fn wrong_subsystem_header_is_not_merged_into_builder_header() {
        let message = EthtoolPauseSet::new_with_name("eth0")
            .append_attribute(EthtoolAttr::Feature(EthtoolFeatureAttr::Header(
                vec![EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::Stats)],
            )))
            .build();

        assert_eq!(
            message.attrs,
            vec![
                EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                    EthtoolHeaderAttr::DevName("eth0".to_string()),
                ])),
                EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                    EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::Stats),
                ])),
            ]
        );
    }
}
