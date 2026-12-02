// SPDX-License-Identifier: MIT

use netlink_packet_core::{
    DecodeError, Emitable, EncodeError, Nla, ParseableParametrized,
};
use netlink_packet_generic::{GenlFamily, GenlHeader};

use crate::{
    channel::{parse_channel_nlas, EthtoolChannelAttr},
    coalesce::{parse_coalesce_nlas, EthtoolCoalesceAttr},
    eeprom::{parse_module_eeprom_nlas, EthtoolModuleEEPROMAttr},
    feature::{parse_feature_nlas, EthtoolFeatureAttr},
    fec::{parse_fec_nlas, EthtoolFecAttr},
    link_mode::{parse_link_mode_nlas, EthtoolLinkModeAttr},
    pause::{parse_pause_nlas, EthtoolPauseAttr},
    ring::{parse_ring_nlas, EthtoolRingAttr},
    tsinfo::{parse_tsinfo_nlas, EthtoolTsInfoAttr},
    EthtoolHeader,
};

const ETHTOOL_MSG_PAUSE_GET: u8 = 21;
/// The kernel uses the same numeric value for the `GET_REPLY` (kernel
/// namespace) and the `SET` (user namespace) command.
const ETHTOOL_MSG_PAUSE_SET: u8 = 22;
const ETHTOOL_MSG_PAUSE_GET_REPLY: u8 = 22;
const ETHTOOL_MSG_FEATURES_GET: u8 = 11;
const ETHTOOL_MSG_FEATURES_GET_REPLY: u8 = 11;
const ETHTOOL_MSG_LINKMODES_GET: u8 = 4;
const ETHTOOL_MSG_LINKMODES_GET_REPLY: u8 = 4;
const ETHTOOL_MSG_RINGS_GET: u8 = 15;
const ETHTOOL_MSG_RINGS_GET_REPLY: u8 = 16;
const ETHTOOL_MSG_COALESCE_GET: u8 = 19;
const ETHTOOL_MSG_COALESCE_GET_REPLY: u8 = 20;
const ETHTOOL_MSG_TSINFO_GET: u8 = 25;
const ETHTOOL_MSG_TSINFO_GET_REPLY: u8 = 26;
const ETHTOOL_MSG_FEC_GET: u8 = 29;
const ETHTOOL_MSG_FEC_GET_REPLY: u8 = 30;
const ETHTOOL_MSG_CHANNELS_GET: u8 = 17;
const ETHTOOL_MSG_CHANNELS_GET_REPLY: u8 = 18;
const ETHTOOL_MSG_CHANNELS_SET: u8 = 18;
const ETHTOOL_MSG_MODULE_EEPROM_GET: u8 = 31;
const ETHTOOL_MSG_MODULE_EEPROM_GET_REPLY: u8 = 32;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum EthtoolCmd {
    PauseGet,
    PauseGetReply,
    PauseSet,
    FeatureGet,
    FeatureGetReply,
    LinkModeGet,
    LinkModeGetReply,
    RingGet,
    RingGetReply,
    CoalesceGet,
    CoalesceGetReply,
    TsInfoGet,
    TsInfoGetReply,
    FecGet,
    FecGetReply,
    ChannelGet,
    ChannelGetReply,
    ChannelSet,
    ModuleEEPROMGet,
    ModuleEEPROMGetReply,
}

impl From<EthtoolCmd> for u8 {
    fn from(cmd: EthtoolCmd) -> Self {
        match cmd {
            EthtoolCmd::PauseGet => ETHTOOL_MSG_PAUSE_GET,
            EthtoolCmd::PauseGetReply => ETHTOOL_MSG_PAUSE_GET_REPLY,
            EthtoolCmd::PauseSet => ETHTOOL_MSG_PAUSE_SET,
            EthtoolCmd::FeatureGet => ETHTOOL_MSG_FEATURES_GET,
            EthtoolCmd::FeatureGetReply => ETHTOOL_MSG_FEATURES_GET_REPLY,
            EthtoolCmd::LinkModeGet => ETHTOOL_MSG_LINKMODES_GET,
            EthtoolCmd::LinkModeGetReply => ETHTOOL_MSG_LINKMODES_GET_REPLY,
            EthtoolCmd::RingGet => ETHTOOL_MSG_RINGS_GET,
            EthtoolCmd::RingGetReply => ETHTOOL_MSG_RINGS_GET_REPLY,
            EthtoolCmd::CoalesceGet => ETHTOOL_MSG_COALESCE_GET,
            EthtoolCmd::CoalesceGetReply => ETHTOOL_MSG_COALESCE_GET_REPLY,
            EthtoolCmd::TsInfoGet => ETHTOOL_MSG_TSINFO_GET,
            EthtoolCmd::TsInfoGetReply => ETHTOOL_MSG_TSINFO_GET_REPLY,
            EthtoolCmd::FecGet => ETHTOOL_MSG_FEC_GET,
            EthtoolCmd::FecGetReply => ETHTOOL_MSG_FEC_GET_REPLY,
            EthtoolCmd::ChannelGet => ETHTOOL_MSG_CHANNELS_GET,
            EthtoolCmd::ChannelGetReply => ETHTOOL_MSG_CHANNELS_GET_REPLY,
            EthtoolCmd::ChannelSet => ETHTOOL_MSG_CHANNELS_SET,
            EthtoolCmd::ModuleEEPROMGet => ETHTOOL_MSG_MODULE_EEPROM_GET,
            EthtoolCmd::ModuleEEPROMGetReply => {
                ETHTOOL_MSG_MODULE_EEPROM_GET_REPLY
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum EthtoolAttr {
    Pause(EthtoolPauseAttr),
    Feature(EthtoolFeatureAttr),
    LinkMode(EthtoolLinkModeAttr),
    Ring(EthtoolRingAttr),
    Coalesce(EthtoolCoalesceAttr),
    TsInfo(EthtoolTsInfoAttr),
    Fec(EthtoolFecAttr),
    Channel(EthtoolChannelAttr),
    ModuleEEPROM(EthtoolModuleEEPROMAttr),
}

impl Nla for EthtoolAttr {
    fn kind(&self) -> u16 {
        match self {
            Self::Pause(attr) => attr.kind(),
            Self::Feature(attr) => attr.kind(),
            Self::LinkMode(attr) => attr.kind(),
            Self::Ring(attr) => attr.kind(),
            Self::Coalesce(attr) => attr.kind(),
            Self::TsInfo(attr) => attr.kind(),
            Self::Fec(attr) => attr.kind(),
            Self::Channel(attr) => attr.kind(),
            Self::ModuleEEPROM(attr) => attr.kind(),
        }
    }

    fn emit_value(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        match self {
            Self::Pause(attr) => attr.emit_value(out),
            Self::Feature(attr) => attr.emit_value(out),
            Self::LinkMode(attr) => attr.emit_value(out),
            Self::Ring(attr) => attr.emit_value(out),
            Self::Coalesce(attr) => attr.emit_value(out),
            Self::TsInfo(attr) => attr.emit_value(out),
            Self::Fec(attr) => attr.emit_value(out),
            Self::Channel(attr) => attr.emit_value(out),
            Self::ModuleEEPROM(attr) => attr.emit_value(out),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub struct EthtoolMessage {
    pub cmd: EthtoolCmd,
    pub nlas: Vec<EthtoolAttr>,
}

impl GenlFamily for EthtoolMessage {
    fn family_name() -> &'static str {
        "ethtool"
    }

    fn version(&self) -> u8 {
        1
    }

    fn command(&self) -> u8 {
        self.cmd.into()
    }
}

impl EthtoolMessage {
    /// Whether this query has no target interface and should be sent as a
    /// dump.
    pub(crate) fn is_dump(&self) -> bool {
        !self.nlas.iter().any(EthtoolAttr::has_device)
    }
}

impl EthtoolAttr {
    fn has_device(&self) -> bool {
        let header = match self {
            Self::Pause(attr) => match attr {
                EthtoolPauseAttr::Header(header) => header,
                _ => return false,
            },
            Self::Feature(attr) => match attr {
                EthtoolFeatureAttr::Header(header) => header,
                _ => return false,
            },
            Self::LinkMode(attr) => match attr {
                EthtoolLinkModeAttr::Header(header) => header,
                _ => return false,
            },
            Self::Ring(attr) => match attr {
                EthtoolRingAttr::Header(header) => header,
                _ => return false,
            },
            Self::Coalesce(attr) => match attr {
                EthtoolCoalesceAttr::Header(header) => header,
                _ => return false,
            },
            Self::TsInfo(attr) => match attr {
                EthtoolTsInfoAttr::Header(header) => header,
                _ => return false,
            },
            Self::Fec(attr) => match attr {
                EthtoolFecAttr::Header(header) => header,
                _ => return false,
            },
            Self::Channel(attr) => match attr {
                EthtoolChannelAttr::Header(header) => header,
                _ => return false,
            },
            Self::ModuleEEPROM(attr) => match attr {
                EthtoolModuleEEPROMAttr::Header(header) => header,
                _ => return false,
            },
        };
        header.iter().any(|header| {
            matches!(
                header,
                EthtoolHeader::DevIndex(_) | EthtoolHeader::DevName(_)
            )
        })
    }
}

impl Emitable for EthtoolMessage {
    fn emit_value(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        self.nlas.as_slice().emit(out)
    }
}

impl ParseableParametrized<[u8], GenlHeader> for EthtoolMessage {
    fn parse_with_param(
        buffer: &[u8],
        header: GenlHeader,
    ) -> Result<Self, DecodeError> {
        Ok(match header.cmd {
            ETHTOOL_MSG_PAUSE_GET_REPLY => Self {
                cmd: EthtoolCmd::PauseGetReply,
                nlas: parse_pause_nlas(buffer)?,
            },
            ETHTOOL_MSG_FEATURES_GET_REPLY => Self {
                cmd: EthtoolCmd::FeatureGetReply,
                nlas: parse_feature_nlas(buffer)?,
            },
            ETHTOOL_MSG_LINKMODES_GET_REPLY => Self {
                cmd: EthtoolCmd::LinkModeGetReply,
                nlas: parse_link_mode_nlas(buffer)?,
            },
            ETHTOOL_MSG_RINGS_GET_REPLY => Self {
                cmd: EthtoolCmd::RingGetReply,
                nlas: parse_ring_nlas(buffer)?,
            },
            ETHTOOL_MSG_COALESCE_GET_REPLY => Self {
                cmd: EthtoolCmd::CoalesceGetReply,
                nlas: parse_coalesce_nlas(buffer)?,
            },
            ETHTOOL_MSG_TSINFO_GET_REPLY => Self {
                cmd: EthtoolCmd::TsInfoGetReply,
                nlas: parse_tsinfo_nlas(buffer)?,
            },
            ETHTOOL_MSG_FEC_GET_REPLY => Self {
                cmd: EthtoolCmd::FecGetReply,
                nlas: parse_fec_nlas(buffer)?,
            },
            ETHTOOL_MSG_CHANNELS_GET_REPLY => Self {
                cmd: EthtoolCmd::ChannelGetReply,
                nlas: parse_channel_nlas(buffer)?,
            },
            ETHTOOL_MSG_MODULE_EEPROM_GET_REPLY => Self {
                cmd: EthtoolCmd::ModuleEEPROMGetReply,
                nlas: parse_module_eeprom_nlas(buffer)?,
            },
            cmd => {
                return Err(DecodeError::from(format!(
                    "Unsupported ethtool reply command: {cmd}"
                )))
            }
        })
    }
}
