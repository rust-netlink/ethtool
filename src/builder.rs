// SPDX-License-Identifier: MIT

use std::marker::PhantomData;

use crate::{
    EthtoolAttr, EthtoolChannelAttr, EthtoolCmd, EthtoolHeaderAttr,
    EthtoolHeaderFlags, EthtoolMessage, EthtoolModuleEepromAttr,
    EthtoolPauseAttr,
};

/// Helper struct for building [`EthtoolMessage`].
///
/// Commands are selected with a command-specific type such as
/// [`EthtoolPauseGet`]. The builder is independent from an
/// [`EthtoolHandle`](crate::EthtoolHandle), so messages can be prepared and
/// reused before they are sent.
#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolMessageBuilder<T> {
    cmd: EthtoolCmd,
    header: Vec<EthtoolHeaderAttr>,
    attrs: Vec<EthtoolAttr>,
    marker: PhantomData<T>,
}

impl<T> EthtoolMessageBuilder<T> {
    fn new(cmd: EthtoolCmd) -> Self {
        Self {
            cmd,
            header: Vec::new(),
            attrs: Vec::new(),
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
    pub fn append_nla(mut self, nla: EthtoolAttr) -> Self {
        self.attrs.push(nla);
        self
    }

    /// Build the ethtool message.
    pub fn build(self) -> EthtoolMessage {
        let mut attrs = Vec::with_capacity(self.attrs.len() + 1);
        attrs.push(header_attr(self.cmd, self.header));
        attrs.extend(self.attrs);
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
        EthtoolCmd::FeatureGet => {
            EthtoolAttr::Feature(crate::EthtoolFeatureAttr::Header(header))
        }
        EthtoolCmd::LinkModeGet => {
            EthtoolAttr::LinkMode(crate::EthtoolLinkModeAttr::Header(header))
        }
        EthtoolCmd::RingGet => {
            EthtoolAttr::Ring(crate::EthtoolRingAttr::Header(header))
        }
        EthtoolCmd::CoalesceGet => {
            EthtoolAttr::Coalesce(crate::EthtoolCoalesceAttr::Header(header))
        }
        EthtoolCmd::TsInfoGet => {
            EthtoolAttr::TsInfo(crate::EthtoolTsInfoAttr::Header(header))
        }
        EthtoolCmd::FecGet => {
            EthtoolAttr::Fec(crate::EthtoolFecAttr::Header(header))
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
    /// Build an `ETHTOOL_MSG_LINKMODES_GET` request.
    EthtoolLinkModeGet,
    LinkModeGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_RINGS_GET` request.
    EthtoolRingGet,
    RingGet
);
define_message_type!(
    /// Build an `ETHTOOL_MSG_COALESCE_GET` request.
    EthtoolCoalesceGet,
    CoalesceGet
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
    EthtoolModuleEEPROMGet,
    ModuleEepromGet
);

impl EthtoolMessageBuilder<EthtoolPauseSet> {
    /// Set pause auto-negotiation.
    pub fn autoneg(self, enabled: bool) -> Self {
        self.append_nla(EthtoolAttr::Pause(EthtoolPauseAttr::Autoneg(enabled)))
    }

    /// Set RX pause frames.
    pub fn rx(self, enabled: bool) -> Self {
        self.append_nla(EthtoolAttr::Pause(EthtoolPauseAttr::Rx(enabled)))
    }

    /// Set TX pause frames.
    pub fn tx(self, enabled: bool) -> Self {
        self.append_nla(EthtoolAttr::Pause(EthtoolPauseAttr::Tx(enabled)))
    }
}

impl EthtoolMessageBuilder<EthtoolChannelSet> {
    /// Set the number of RX channels.
    pub fn rx_count(self, count: u32) -> Self {
        self.append_nla(EthtoolAttr::Channel(EthtoolChannelAttr::RxCount(
            count,
        )))
    }

    /// Set the number of TX channels.
    pub fn tx_count(self, count: u32) -> Self {
        self.append_nla(EthtoolAttr::Channel(EthtoolChannelAttr::TxCount(
            count,
        )))
    }

    /// Set the number of other channels.
    pub fn other_count(self, count: u32) -> Self {
        self.append_nla(EthtoolAttr::Channel(EthtoolChannelAttr::OtherCount(
            count,
        )))
    }

    /// Set the number of combined channels.
    pub fn combined_count(self, count: u32) -> Self {
        self.append_nla(EthtoolAttr::Channel(
            EthtoolChannelAttr::CombinedCount(count),
        ))
    }
}

impl EthtoolMessageBuilder<EthtoolModuleEEPROMGet> {
    /// Set the EEPROM read offset.
    pub fn offset(self, offset: u32) -> Self {
        self.append_nla(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Offset(offset),
        ))
    }

    /// Set the number of EEPROM bytes to read.
    pub fn length(self, length: u32) -> Self {
        self.append_nla(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Length(length),
        ))
    }

    /// Set the EEPROM page.
    pub fn page(self, page: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Page(page),
        ))
    }

    /// Set the EEPROM bank.
    pub fn bank(self, bank: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::Bank(bank),
        ))
    }

    /// Set the EEPROM I2C address.
    pub fn i2c_address(self, address: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEeprom(
            EthtoolModuleEepromAttr::I2cAddress(address),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        handle::is_dump, EthtoolChannelAttr, EthtoolFeatureAttr,
        EthtoolModuleEepromAttr, EthtoolPauseAttr, EthtoolRingAttr,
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
        let message = EthtoolModuleEEPROMGet::new_with_index(2)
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
}
