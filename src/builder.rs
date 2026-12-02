// SPDX-License-Identifier: MIT

use std::marker::PhantomData;

use crate::{
    EthtoolAttr, EthtoolChannelAttr, EthtoolCmd, EthtoolHeader, EthtoolMessage,
    EthtoolModuleEEPROMAttr, EthtoolPauseAttr,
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
    header: Vec<EthtoolHeader>,
    nlas: Vec<EthtoolAttr>,
    marker: PhantomData<T>,
}

impl<T> EthtoolMessageBuilder<T> {
    fn new(cmd: EthtoolCmd) -> Self {
        Self {
            cmd,
            header: Vec::new(),
            nlas: Vec::new(),
            marker: PhantomData,
        }
    }

    /// Set the target interface name in the ethtool request header.
    pub fn dev_name(mut self, name: impl Into<String>) -> Self {
        self.set_header_identity(EthtoolHeader::DevName(name.into()));
        self
    }

    /// Set the target interface index in the ethtool request header.
    pub fn dev_index(mut self, ifindex: u32) -> Self {
        self.set_header_identity(EthtoolHeader::DevIndex(ifindex));
        self
    }

    /// Set the `ETHTOOL_A_HEADER_FLAGS` request header value.
    pub fn header_flags(mut self, flags: u32) -> Self {
        self.header
            .retain(|header| !matches!(header, EthtoolHeader::Flags(_)));
        self.header.push(EthtoolHeader::Flags(flags));
        self
    }

    /// Append an arbitrary netlink attribute to the message.
    pub fn append_nla(mut self, nla: EthtoolAttr) -> Self {
        self.nlas.push(nla);
        self
    }

    /// Build the ethtool message.
    pub fn build(self) -> EthtoolMessage {
        let mut nlas = Vec::with_capacity(self.nlas.len() + 1);
        nlas.push(header_attr(self.cmd, self.header));
        nlas.extend(self.nlas);
        EthtoolMessage {
            cmd: self.cmd,
            nlas,
        }
    }

    fn set_header_identity(&mut self, identity: EthtoolHeader) {
        if let Some(index) = self.header.iter().position(|header| {
            matches!(
                header,
                EthtoolHeader::DevIndex(_) | EthtoolHeader::DevName(_)
            )
        }) {
            self.header[index] = identity;
        } else {
            self.header.push(identity);
        }
    }
}

fn header_attr(cmd: EthtoolCmd, header: Vec<EthtoolHeader>) -> EthtoolAttr {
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
        EthtoolCmd::ModuleEEPROMGet => {
            EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Header(header))
        }
        EthtoolCmd::PauseGetReply
        | EthtoolCmd::FeatureGetReply
        | EthtoolCmd::LinkModeGetReply
        | EthtoolCmd::RingGetReply
        | EthtoolCmd::CoalesceGetReply
        | EthtoolCmd::TsInfoGetReply
        | EthtoolCmd::FecGetReply
        | EthtoolCmd::ChannelGetReply
        | EthtoolCmd::ModuleEEPROMGetReply => {
            unreachable!("reply commands are never built as requests")
        }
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
    ModuleEEPROMGet
);

impl EthtoolMessageBuilder<EthtoolPauseSet> {
    /// Set pause auto-negotiation.
    pub fn autoneg(self, enabled: bool) -> Self {
        self.append_nla(EthtoolAttr::Pause(EthtoolPauseAttr::AutoNeg(enabled)))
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
        self.append_nla(EthtoolAttr::ModuleEEPROM(
            EthtoolModuleEEPROMAttr::Offset(offset),
        ))
    }

    /// Set the number of EEPROM bytes to read.
    pub fn length(self, length: u32) -> Self {
        self.append_nla(EthtoolAttr::ModuleEEPROM(
            EthtoolModuleEEPROMAttr::Length(length),
        ))
    }

    /// Set the EEPROM page.
    pub fn page(self, page: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEEPROM(
            EthtoolModuleEEPROMAttr::Page(page),
        ))
    }

    /// Set the EEPROM bank.
    pub fn bank(self, bank: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEEPROM(
            EthtoolModuleEEPROMAttr::Bank(bank),
        ))
    }

    /// Set the EEPROM I2C address.
    pub fn i2c_address(self, address: u8) -> Self {
        self.append_nla(EthtoolAttr::ModuleEEPROM(
            EthtoolModuleEEPROMAttr::I2CAddress(address),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EthtoolFeatureAttr, EthtoolModuleEEPROMAttr, EthtoolPauseAttr,
    };

    #[test]
    fn query_without_device_is_a_dump() {
        let message = EthtoolPauseGet::new().build();

        assert_eq!(message.cmd, EthtoolCmd::PauseGet);
        assert!(message.is_dump());
        assert_eq!(
            message.nlas,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(Vec::new()))]
        );
    }

    #[test]
    fn device_target_and_flags_are_added_to_the_header() {
        let message = EthtoolFeatureGet::new_with_name("eth0")
            .header_flags(1)
            .build();

        assert!(!message.is_dump());
        assert_eq!(
            message.nlas,
            vec![EthtoolAttr::Feature(EthtoolFeatureAttr::Header(vec![
                EthtoolHeader::DevName("eth0".to_string()),
                EthtoolHeader::Flags(1),
            ]))]
        );
    }

    #[test]
    fn the_last_device_target_wins() {
        let message =
            EthtoolRingGet::new_with_name("eth0").dev_index(7).build();

        assert_eq!(
            message.nlas,
            vec![EthtoolAttr::Ring(crate::EthtoolRingAttr::Header(vec![
                EthtoolHeader::DevIndex(7),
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
            message.nlas,
            vec![
                EthtoolAttr::Channel(EthtoolChannelAttr::Header(vec![
                    EthtoolHeader::DevName("eth0".to_string()),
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
            message.nlas,
            vec![
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Header(
                    vec![EthtoolHeader::DevIndex(2)],
                )),
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Offset(10)),
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Length(20)),
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Page(1)),
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::Bank(2)),
                EthtoolAttr::ModuleEEPROM(EthtoolModuleEEPROMAttr::I2CAddress(
                    0x50
                ),),
            ]
        );
    }
}
