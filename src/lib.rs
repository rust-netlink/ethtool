// SPDX-License-Identifier: MIT

mod bitset;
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
mod message;
mod pause;
mod ring;
// test data are using hard coded little endian byte order, not for big-endian
#[cfg(not(target_endian = "big"))]
#[cfg(test)]
mod tests;
mod tsinfo;

pub use self::fec::{
    EthtoolFecAttr, EthtoolFecGetRequest, EthtoolFecHandle, EthtoolFecMode,
    EthtoolFecStat,
};
pub use bitset::{EthtoolBit, EthtoolBitset, EthtoolBitsetValue};
pub use builder::{
    EthtoolChannelGet, EthtoolChannelSet, EthtoolCoalesceGet,
    EthtoolFeatureGet, EthtoolFecGet, EthtoolLinkModeGet,
    EthtoolMessageBuilder, EthtoolModuleEEPROMGet, EthtoolPauseGet,
    EthtoolPauseSet, EthtoolRingGet, EthtoolTsInfoGet,
};
pub use channel::{
    EthtoolChannelAttr, EthtoolChannelGetRequest, EthtoolChannelHandle,
    EthtoolChannelSetRequest,
};
pub use coalesce::{
    EthtoolCoalesceAttr, EthtoolCoalesceGetRequest, EthtoolCoalesceHandle,
    EthtoolCoalesceIrqModerationAttr, EthtoolCoalesceProfileAttr,
};
#[cfg(feature = "tokio_socket")]
pub use connection::new_connection;
pub use connection::{new_connection_with_socket, NetlinkMessageStream};
pub use eeprom::{
    EthtoolModuleEEPROMAttr, EthtoolModuleEEPROMGetRequest,
    EthtoolModuleEEPROMHandle,
};
pub use error::EthtoolError;
pub use feature::{
    EthtoolFeatureAttr, EthtoolFeatureGetRequest, EthtoolFeatureHandle,
};
pub use handle::EthtoolHandle;
pub use header::EthtoolHeader;
pub use link_mode::{
    EthtoolLinkModeAttr, EthtoolLinkModeDuplex, EthtoolLinkModeGetRequest,
    EthtoolLinkModeHandle,
};
pub use message::{EthtoolAttr, EthtoolCmd, EthtoolMessage};
pub use pause::{
    EthtoolPauseAttr, EthtoolPauseGetRequest, EthtoolPauseHandle,
    EthtoolPauseParsed, EthtoolPauseSetRequest, EthtoolPauseStatAttr,
};
pub use ring::{EthtoolRingAttr, EthtoolRingGetRequest, EthtoolRingHandle};
pub use tsinfo::{
    EthtoolTsInfoAttr, EthtoolTsInfoGetRequest, EthtoolTsInfoHandle,
};

pub(crate) use handle::{ethtool_execute_get, ethtool_execute_set};

pub use genetlink;
pub use netlink_packet_core as packet_core;
pub use netlink_packet_generic as packet_generic;
pub use netlink_proto as proto;
pub use netlink_proto::sys;

// Compile the examples of the README as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
