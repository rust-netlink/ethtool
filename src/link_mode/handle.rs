// SPDX-License-Identifier: MIT

use crate::{
    EthtoolHandle, EthtoolLinkModeGetRequest, EthtoolLinkModeSetRequest,
    EthtoolMessage,
};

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

    /// Set the ethtool link modes of an interface
    pub fn set(&self, message: EthtoolMessage) -> EthtoolLinkModeSetRequest {
        EthtoolLinkModeSetRequest::new(self.0.clone(), message)
    }
}
