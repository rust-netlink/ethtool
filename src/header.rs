// SPDX-License-Identifier: MIT

use netlink_packet_core::{
    append_u32, parse_string, parse_u32, DecodeError, DefaultNla, EncodeError,
    EncodeErrorKind, ErrorContext, Nla, NlaBuffer, Parseable,
};

pub(crate) const ALTIFNAMSIZ: usize = 128;
const ETHTOOL_A_HEADER_DEV_INDEX: u16 = 1;
const ETHTOOL_A_HEADER_DEV_NAME: u16 = 2;
const ETHTOOL_A_HEADER_FLAGS: u16 = 3;

#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum EthtoolHeader {
    DevIndex(u32),
    DevName(String),
    Flags(u32),
    Other(DefaultNla),
}

impl Nla for EthtoolHeader {
    fn kind(&self) -> u16 {
        match self {
            Self::DevIndex(_) => ETHTOOL_A_HEADER_DEV_INDEX,
            Self::DevName(_) => ETHTOOL_A_HEADER_DEV_NAME,
            Self::Flags(_) => ETHTOOL_A_HEADER_FLAGS,
            Self::Other(attr) => attr.kind(),
        }
    }

    fn emit_value(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        match self {
            Self::DevIndex(value) | Self::Flags(value) => {
                append_u32(out, *value);
            }
            Self::DevName(s) => {
                append_zero_ended_string(out, s, ALTIFNAMSIZ)?;
            }
            Self::Other(ref attr) => attr.emit_value(out)?,
        }
        Ok(())
    }
}

impl<'a> Parseable<NlaBuffer<'a>> for EthtoolHeader {
    fn parse(buf: &NlaBuffer<'a>) -> Result<Self, DecodeError> {
        let payload = buf.value();
        Ok(match buf.kind() {
            ETHTOOL_A_HEADER_DEV_INDEX => Self::DevIndex(
                parse_u32(payload)
                    .context("invalid ETHTOOL_A_HEADER_DEV_INDEX value")?,
            ),
            ETHTOOL_A_HEADER_FLAGS => Self::Flags(
                parse_u32(payload)
                    .context("invalid ETHTOOL_A_HEADER_FLAGS value")?,
            ),
            ETHTOOL_A_HEADER_DEV_NAME => Self::DevName(
                parse_string(payload)
                    .context("invalid ETHTOOL_A_HEADER_DEV_NAME value")?,
            ),
            _ => Self::Other(
                DefaultNla::parse(buf).context("invalid NLA (unknown kind)")?,
            ),
        })
    }
}

fn append_zero_ended_string(
    out: &mut Vec<u8>,
    src: &str,
    max_size: usize,
) -> Result<(), EncodeError> {
    let bytes = src.as_bytes();
    if bytes.contains(&0) {
        return Err(EncodeError::new(
            EncodeErrorKind::InvalidValue,
            "interface name contains a NUL byte",
        ));
    }
    if bytes.len() + 1 > max_size {
        return Err(EncodeError::too_large(format!(
            "interface name is {} bytes, the maximum is {} bytes",
            bytes.len(),
            max_size - 1
        )));
    }
    out.extend_from_slice(bytes);
    out.push(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_name_rejects_nul_byte() {
        let header = EthtoolHeader::DevName("eth0\0eth1".to_string());
        let mut out = Vec::new();

        assert!(header.emit(&mut out).is_err());
        assert!(out.is_empty());
    }

    #[test]
    fn dev_name_rejects_name_that_does_not_fit() {
        let header = EthtoolHeader::DevName("a".repeat(ALTIFNAMSIZ));
        let mut out = Vec::new();

        assert!(header.emit(&mut out).is_err());
        assert!(out.is_empty());
    }
}
