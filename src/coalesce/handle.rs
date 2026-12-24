// SPDX-License-Identifier: MIT

use crate::{
    EthtoolCoalesceGetRequest, EthtoolCoalesceSetRequest, EthtoolHandle,
    EthtoolMessage,
};

#[derive(Clone, Debug)]
pub struct EthtoolCoalesceHandle(EthtoolHandle);

impl EthtoolCoalesceHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolCoalesceHandle(handle)
    }

    /// Retrieve the ethtool coalescing settings of an interface (equivalent to
    /// `ethtool -c
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolCoalesceGetRequest {
        EthtoolCoalesceGetRequest::new(self.0.clone(), message)
    }

    /// Set the ethtool coalescing settings of an interface (equivalent to
    /// `ethtool -C eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolCoalesceSetRequest {
        EthtoolCoalesceSetRequest::new(self.0.clone(), message)
    }
}
