// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolHandle, EthtoolLinkStateGet,
    EthtoolLinkStateGetRequest, EthtoolLinkStateParsed, EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the link state of `iface_name`.
    pub async fn get_link_state(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolLinkStateParsed, EthtoolError> {
        let message = EthtoolLinkStateGet::new_with_name(iface_name).build();
        let stream =
            EthtoolLinkStateGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the link state of all interfaces.
    pub async fn dump_link_state(
        &self,
    ) -> Result<Vec<EthtoolLinkStateParsed>, EthtoolError> {
        let message = EthtoolLinkStateGet::new().build();
        let stream =
            EthtoolLinkStateGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }
}

#[derive(Clone, Debug)]
pub struct EthtoolLinkStateHandle(EthtoolHandle);

impl EthtoolLinkStateHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolLinkStateHandle(handle)
    }

    /// Retrieve the ethtool link state of an interface
    pub fn get(&self, message: EthtoolMessage) -> EthtoolLinkStateGetRequest {
        EthtoolLinkStateGetRequest::new(self.0.clone(), message)
    }

    /// Dump the ethtool link state of all interfaces.
    pub fn dump(&self) -> EthtoolLinkStateGetRequest {
        self.get(EthtoolLinkStateGet::new().build())
    }
}
