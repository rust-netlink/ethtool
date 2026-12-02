// SPDX-License-Identifier: MIT

use netlink_packet_core::{
    append_u32, parse_u32, parse_u8, DecodeError, DefaultNla, Emitable,
    EncodeError, ErrorContext, Nla, NlaBuffer, NlasIterator, Parseable,
    NLA_F_NESTED,
};

use crate::{bitset::EthtoolBitset, EthtoolAttr, EthtoolHeader};

const ETHTOOL_A_LINKMODES_HEADER: u16 = 1;
const ETHTOOL_A_LINKMODES_AUTONEG: u16 = 2;
const ETHTOOL_A_LINKMODES_OURS: u16 = 3;
const ETHTOOL_A_LINKMODES_PEER: u16 = 4;
const ETHTOOL_A_LINKMODES_SPEED: u16 = 5;
const ETHTOOL_A_LINKMODES_DUPLEX: u16 = 6;
const ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_CFG: u16 = 7;
const ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_STATE: u16 = 8;
const ETHTOOL_A_LINKMODES_LANES: u16 = 9;
const ETHTOOL_A_LINKMODES_RATE_MATCHING: u16 = 10;

const DUPLEX_HALF: u8 = 0x00;
const DUPLEX_FULL: u8 = 0x01;
const DUPLEX_UNKNOWN: u8 = 0xff;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum EthtoolLinkModeDuplex {
    Half,
    Full,
    Unknown,
    Other(u8),
}

impl From<u8> for EthtoolLinkModeDuplex {
    fn from(d: u8) -> Self {
        match d {
            DUPLEX_HALF => Self::Half,
            DUPLEX_FULL => Self::Full,
            DUPLEX_UNKNOWN => Self::Unknown,
            _ => Self::Other(d),
        }
    }
}

impl From<EthtoolLinkModeDuplex> for u8 {
    fn from(v: EthtoolLinkModeDuplex) -> u8 {
        match v {
            EthtoolLinkModeDuplex::Half => DUPLEX_HALF,
            EthtoolLinkModeDuplex::Full => DUPLEX_FULL,
            EthtoolLinkModeDuplex::Unknown => DUPLEX_UNKNOWN,
            EthtoolLinkModeDuplex::Other(d) => d,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum EthtoolLinkModeAttr {
    Header(Vec<EthtoolHeader>),
    Autoneg(bool),
    Ours(EthtoolBitset),
    Peer(EthtoolBitset),
    Speed(u32),
    Duplex(EthtoolLinkModeDuplex),
    /// Controller/subordinate preference. The wire ID maps to the kernel's
    /// legacy `MASTER_SLAVE_CFG` UAPI name.
    ControllerSubordinateCfg(u8),
    /// Current controller/subordinate state. The wire ID maps to the
    /// kernel's legacy `MASTER_SLAVE_STATE` UAPI name.
    ControllerSubordinateState(u8),
    Lanes(u32),
    RateMatching(u8),
    Other(DefaultNla),
}

impl Nla for EthtoolLinkModeAttr {
    fn kind(&self) -> u16 {
        match self {
            Self::Header(_) => ETHTOOL_A_LINKMODES_HEADER | NLA_F_NESTED,
            Self::Autoneg(_) => ETHTOOL_A_LINKMODES_AUTONEG,
            Self::Ours(_) => ETHTOOL_A_LINKMODES_OURS | NLA_F_NESTED,
            Self::Peer(_) => ETHTOOL_A_LINKMODES_PEER | NLA_F_NESTED,
            Self::Speed(_) => ETHTOOL_A_LINKMODES_SPEED,
            Self::Duplex(_) => ETHTOOL_A_LINKMODES_DUPLEX,
            Self::ControllerSubordinateCfg(_) => {
                ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_CFG
            }
            Self::ControllerSubordinateState(_) => {
                ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_STATE
            }
            Self::Lanes(_) => ETHTOOL_A_LINKMODES_LANES,
            Self::RateMatching(_) => ETHTOOL_A_LINKMODES_RATE_MATCHING,
            Self::Other(attr) => attr.kind(),
        }
    }

    fn emit_value(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        match self {
            Self::Header(ref nlas) => nlas.as_slice().emit(out)?,
            Self::Other(ref attr) => attr.emit_value(out)?,
            Self::Autoneg(value) => out.push(*value as u8),
            Self::Duplex(value) => out.push(u8::from(*value)),
            Self::ControllerSubordinateCfg(value)
            | Self::ControllerSubordinateState(value)
            | Self::RateMatching(value) => out.push(*value),
            Self::Speed(value) | Self::Lanes(value) => append_u32(out, *value),
            Self::Ours(bitset) | Self::Peer(bitset) => bitset.emit(out)?,
        }
        Ok(())
    }
}

impl<'a> Parseable<NlaBuffer<'a>> for EthtoolLinkModeAttr {
    fn parse(buf: &NlaBuffer<'a>) -> Result<Self, DecodeError> {
        let payload = buf.value();
        Ok(match buf.kind() {
            ETHTOOL_A_LINKMODES_HEADER => {
                let mut nlas = Vec::new();
                let error_msg = "failed to parse link_mode header attributes";
                for nla in NlasIterator::new(payload).context(error_msg)? {
                    let parsed =
                        EthtoolHeader::parse(&nla).context(error_msg)?;
                    nlas.push(parsed);
                }
                Self::Header(nlas)
            }
            ETHTOOL_A_LINKMODES_AUTONEG => Self::Autoneg(
                parse_u8(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_AUTONEG value")?
                    != 0,
            ),

            ETHTOOL_A_LINKMODES_OURS => Self::Ours(
                EthtoolBitset::parse(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_OURS value")?,
            ),
            ETHTOOL_A_LINKMODES_PEER => Self::Peer(
                EthtoolBitset::parse(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_PEER value")?,
            ),
            ETHTOOL_A_LINKMODES_SPEED => Self::Speed(
                parse_u32(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_SPEED value")?,
            ),
            ETHTOOL_A_LINKMODES_DUPLEX => Self::Duplex(
                parse_u8(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_DUPLEX value")?
                    .into(),
            ),
            ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_CFG => {
                Self::ControllerSubordinateCfg(parse_u8(payload).context(
                    "Invalid ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_CFG \
                     value",
                )?)
            }
            ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_STATE => {
                Self::ControllerSubordinateState(parse_u8(payload).context(
                    "Invalid ETHTOOL_A_LINKMODES_CONTROLLER_SUBORDINATE_STATE \
                     value",
                )?)
            }
            ETHTOOL_A_LINKMODES_LANES => Self::Lanes(
                parse_u32(payload)
                    .context("Invalid ETHTOOL_A_LINKMODES_LANES value")?,
            ),
            ETHTOOL_A_LINKMODES_RATE_MATCHING => {
                Self::RateMatching(parse_u8(payload).context(
                    "Invalid ETHTOOL_A_LINKMODES_RATE_MATCHING value",
                )?)
            }
            _ => Self::Other(
                DefaultNla::parse(buf).context("invalid NLA (unknown kind)")?,
            ),
        })
    }
}

pub(crate) fn parse_link_mode_nlas(
    buffer: &[u8],
) -> Result<Vec<EthtoolAttr>, DecodeError> {
    let mut nlas = Vec::new();
    let error_msg = "Failed to parse ethtool link_mode message attributes";
    for nla in NlasIterator::new(buffer).context(error_msg)? {
        let parsed = EthtoolLinkModeAttr::parse(&nla).context(error_msg)?;
        nlas.push(EthtoolAttr::LinkMode(parsed));
    }
    Ok(nlas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_nonzero_boolean_value_is_true() {
        let raw = [5, 0, 2, 0, 2, 0, 0, 0];
        let nla = NlaBuffer::new(&raw).unwrap();

        assert_eq!(
            EthtoolLinkModeAttr::parse(&nla).unwrap(),
            EthtoolLinkModeAttr::Autoneg(true)
        );
    }
}
