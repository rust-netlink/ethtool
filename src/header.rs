// SPDX-License-Identifier: MIT

use crate::{
    EthtoolAttr, EthtoolChannelAttr, EthtoolCoalesceAttr, EthtoolError,
    EthtoolFeatureAttr, EthtoolFecAttr, EthtoolHeaderAttr, EthtoolHeaderFlags,
    EthtoolLinkModeAttr, EthtoolLinkStateAttr, EthtoolMessage,
    EthtoolModuleEepromAttr, EthtoolPauseAttr, EthtoolRingAttr,
    EthtoolTsInfoAttr,
};

const ALTIFNAMSIZ: usize = 128;

/// Interface identity and flags parsed from an ethtool message header.
///
/// Unknown header attributes are retained in
/// [`EthtoolInterfaceHeader::other_attrs`] so newer kernel attributes are
/// not silently discarded when parsing a reply.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthtoolInterfaceHeader {
    pub iface_name: Option<String>,
    pub iface_index: Option<u32>,
    pub flags: Option<EthtoolHeaderFlags>,
    /// Unknown header attributes kept in wire order.
    pub other_attrs: Vec<EthtoolHeaderAttr>,
}

impl EthtoolInterfaceHeader {
    /// Parse interface header attributes.
    pub fn from_attrs(
        attrs: impl IntoIterator<Item = EthtoolHeaderAttr>,
    ) -> Self {
        let mut header = Self::default();
        header.add_attrs(attrs);
        header
    }

    /// Parse the ethtool header attributes found in a raw message.
    ///
    /// Returns `None` when the message carries no subsystem header
    /// attribute.
    pub fn from_message(message: &EthtoolMessage) -> Option<Self> {
        let mut header = Self::default();
        let mut found = false;
        for attr in &message.attrs {
            if let Some(attrs) = header_attrs(attr) {
                found = true;
                header.add_attrs(attrs.iter().cloned());
            }
        }
        found.then_some(header)
    }

    /// Whether neither interface name nor index is set.
    pub fn is_empty(&self) -> bool {
        self.iface_name.is_none() && self.iface_index.is_none()
    }

    pub(crate) fn add_attrs(
        &mut self,
        attrs: impl IntoIterator<Item = EthtoolHeaderAttr>,
    ) {
        for attr in attrs {
            match attr {
                EthtoolHeaderAttr::DevIndex(index) => {
                    self.iface_index = Some(index);
                }
                EthtoolHeaderAttr::DevName(name) => {
                    self.iface_name = Some(name);
                }
                EthtoolHeaderAttr::Flags(flags) => {
                    self.flags = Some(flags);
                }
                other => self.other_attrs.push(other),
            }
        }
    }

    pub(crate) fn interface_target(
        &self,
    ) -> Result<InterfaceTarget<'_>, EthtoolError> {
        // The kernel resolves the interface from either the name or the
        // index, sending both makes no sense. The name wins, like
        // `ethtool -A` does.
        if let Some(iface_name) = self.iface_name.as_deref() {
            validate_iface_name(iface_name)?;
            Ok(InterfaceTarget::Name(iface_name))
        } else if let Some(index) = self.iface_index {
            Ok(InterfaceTarget::Index(index))
        } else {
            Err(EthtoolError::InvalidInput(
                "Neither `iface_name` nor `iface_index` is defined".to_string(),
            ))
        }
    }
}

pub(crate) enum InterfaceTarget<'a> {
    Name(&'a str),
    Index(u32),
}

pub(crate) fn validate_iface_name(name: &str) -> Result<(), EthtoolError> {
    if name.len() >= ALTIFNAMSIZ {
        return Err(EthtoolError::InvalidInput(format!(
            "`iface_name` can not be longer than {} bytes, but `{name}` holds \
             {} bytes",
            ALTIFNAMSIZ - 1,
            name.len()
        )));
    }
    if name.contains('\0') {
        return Err(EthtoolError::InvalidInput(
            "`iface_name` can not hold a NUL byte, the kernel would use the \
             name in front of it"
                .to_string(),
        ));
    }
    Ok(())
}

fn header_attrs(attr: &EthtoolAttr) -> Option<&[EthtoolHeaderAttr]> {
    match attr {
        EthtoolAttr::Pause(EthtoolPauseAttr::Header(attrs))
        | EthtoolAttr::Feature(EthtoolFeatureAttr::Header(attrs))
        | EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(attrs))
        | EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(attrs))
        | EthtoolAttr::Ring(EthtoolRingAttr::Header(attrs))
        | EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(attrs))
        | EthtoolAttr::TsInfo(EthtoolTsInfoAttr::Header(attrs))
        | EthtoolAttr::Fec(EthtoolFecAttr::Header(attrs))
        | EthtoolAttr::Channel(EthtoolChannelAttr::Header(attrs))
        | EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(attrs)) => {
            Some(attrs)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{EthtoolCmd, EthtoolMessage};

    use super::*;

    #[test]
    fn parses_name_index_flags_and_unknown() {
        let header = EthtoolInterfaceHeader::from_attrs(vec![
            EthtoolHeaderAttr::DevIndex(3),
            EthtoolHeaderAttr::DevName("eth0".to_string()),
            EthtoolHeaderAttr::Flags(EthtoolHeaderFlags::Stats),
            EthtoolHeaderAttr::Other(netlink_packet_core::DefaultNla::new(
                9,
                vec![1, 2, 3, 4],
            )),
        ]);

        assert_eq!(header.iface_index, Some(3));
        assert_eq!(header.iface_name.as_deref(), Some("eth0"));
        assert_eq!(header.flags, Some(EthtoolHeaderFlags::Stats));
        assert_eq!(header.other_attrs.len(), 1);
    }

    #[test]
    fn extracts_header_from_raw_message() {
        let message = EthtoolMessage::new(
            EthtoolCmd::PauseGetReply,
            vec![EthtoolAttr::Pause(EthtoolPauseAttr::Header(vec![
                EthtoolHeaderAttr::DevName("lo".to_string()),
            ]))],
        );

        let header = EthtoolInterfaceHeader::from_message(&message).unwrap();
        assert_eq!(header.iface_name.as_deref(), Some("lo"));
    }

    #[test]
    fn missing_header_returns_none() {
        let message =
            EthtoolMessage::new(EthtoolCmd::PauseGetReply, Vec::new());
        assert!(EthtoolInterfaceHeader::from_message(&message).is_none());
    }
}
