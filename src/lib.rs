// SPDX-License-Identifier: MIT

mod builder;
mod channel;
mod coalesce;
mod connection;
mod eeprom;
mod error;
mod feature;
mod fec;
mod handle;
mod header;
mod link_mode;
mod link_state;
mod pause;
mod ring;
mod tsinfo;

pub use builder::{
    EthtoolChannelGet, EthtoolChannelSet, EthtoolCoalesceGet,
    EthtoolCoalesceSet, EthtoolFeatureGet, EthtoolFeatureSet, EthtoolFecGet,
    EthtoolFecSet, EthtoolLinkModeGet, EthtoolLinkModeSet, EthtoolLinkStateGet,
    EthtoolMessageBuilder, EthtoolModuleEepromGet, EthtoolPauseGet,
    EthtoolPauseSet, EthtoolRingGet, EthtoolRingSet, EthtoolTsInfoGet,
};
pub use channel::{
    EthtoolChannelGetRequest, EthtoolChannelHandle, EthtoolChannelParsed,
    EthtoolChannelSetRequest,
};
pub use coalesce::{
    EthtoolCoalesceGetRequest, EthtoolCoalesceHandle, EthtoolCoalesceParsed,
    EthtoolCoalesceSetRequest,
};
#[cfg(feature = "tokio_socket")]
pub use connection::new_connection;
pub use connection::{new_connection_with_socket, NetlinkMessageStream};
pub use eeprom::{
    EthtoolModuleEepromGetRequest, EthtoolModuleEepromHandle,
    EthtoolModuleEepromParsed,
};
pub use error::EthtoolError;
pub use feature::{
    EthtoolFeatureGetRequest, EthtoolFeatureHandle, EthtoolFeatureParsed,
    EthtoolFeatureSetByNameRequest, EthtoolFeatureSetRequest,
    EthtoolFeatureSetTarget,
};
pub use fec::{
    EthtoolFecGetRequest, EthtoolFecHandle, EthtoolFecParsed,
    EthtoolFecSetRequest,
};
pub use handle::EthtoolHandle;
pub use header::EthtoolInterfaceHeader;
pub use link_mode::{
    EthtoolLinkModeGetRequest, EthtoolLinkModeHandle, EthtoolLinkModeParsed,
    EthtoolLinkModeSetRequest,
};
pub use link_state::{
    EthtoolLinkStateGetRequest, EthtoolLinkStateHandle, EthtoolLinkStateParsed,
};
pub use netlink_packet_ethtool::{
    EthtoolAttr, EthtoolBit, EthtoolBitset, EthtoolBitsetValue,
    EthtoolChannelAttr, EthtoolCmd, EthtoolCoalesceAttr,
    EthtoolCoalesceIrqModerationAttr, EthtoolCoalesceProfileAttr,
    EthtoolFeatureAttr, EthtoolFecAttr, EthtoolFecMode, EthtoolFecStatAttr,
    EthtoolHeaderAttr, EthtoolHeaderFlags, EthtoolLinkModeAttr,
    EthtoolLinkModeControllerSubordinateCfg,
    EthtoolLinkModeControllerSubordinateState, EthtoolLinkModeDuplex,
    EthtoolLinkModeRateMatching, EthtoolLinkStateAttr, EthtoolMacStatsSrc,
    EthtoolMessage, EthtoolModuleEepromAttr, EthtoolPauseAttr,
    EthtoolPauseStatAttr, EthtoolRingAttr, EthtoolTcpDataSplit,
    EthtoolTsInfoAttr,
};
pub use pause::{
    EthtoolPauseGetRequest, EthtoolPauseHandle, EthtoolPauseParsed,
    EthtoolPauseSetRequest,
};
pub use ring::{
    EthtoolRingGetRequest, EthtoolRingHandle, EthtoolRingParsed,
    EthtoolRingSetRequest,
};
pub use tsinfo::{
    EthtoolTsInfoGetRequest, EthtoolTsInfoHandle, EthtoolTsInfoParsed,
};

pub(crate) use handle::{ethtool_execute_get, ethtool_execute_set};

#[cfg(test)]
mod tests;

pub use genetlink as genl;
pub use netlink_packet_core as packet_core;
pub use netlink_packet_ethtool as packet_ethtool;
pub use netlink_packet_generic as packet_generic;
pub use netlink_proto as proto;
pub use netlink_proto::sys;

// Compile the examples of the README as doc tests.
#[cfg(all(doctest, feature = "tokio_socket"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
