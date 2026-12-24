// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolHandle, EthtoolLinkModeGet, EthtoolLinkModeGetRequest,
    EthtoolLinkModeParsed, EthtoolLinkModeSetRequest, EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the link mode configuration of `iface_name`.
    pub async fn get_link_mode(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolLinkModeParsed, EthtoolError> {
        let message = EthtoolLinkModeGet::new_with_name(iface_name).build();
        let stream =
            EthtoolLinkModeGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the link mode configuration of all interfaces.
    pub async fn dump_link_mode(
        &self,
    ) -> Result<Vec<EthtoolLinkModeParsed>, EthtoolError> {
        let message = EthtoolLinkModeGet::new().build();
        let stream =
            EthtoolLinkModeGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a link mode configuration.
    pub async fn apply_link_mode(
        &self,
        config: EthtoolLinkModeParsed,
    ) -> Result<(), EthtoolError> {
        self.link_mode().set(config.build()?).execute().await
    }
}

#[derive(Clone, Debug)]
pub struct EthtoolLinkModeHandle(EthtoolHandle);

impl EthtoolLinkModeHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolLinkModeHandle(handle)
    }

    /// Retrieve the ethtool link modes (duplex, speed, and so on) of an
    /// interface
    pub fn get(&self, message: EthtoolMessage) -> EthtoolLinkModeGetRequest {
        EthtoolLinkModeGetRequest::new(self.0.clone(), message)
    }

    /// Dump the ethtool link modes of all interfaces.
    pub fn dump(&self) -> EthtoolLinkModeGetRequest {
        self.get(EthtoolLinkModeGet::new().build())
    }

    /// Set the ethtool link modes of an interface
    pub fn set(&self, message: EthtoolMessage) -> EthtoolLinkModeSetRequest {
        EthtoolLinkModeSetRequest::new(self.0.clone(), message)
    }
}
