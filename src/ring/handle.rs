// SPDX-License-Identifier: MIT

use crate::{
    EthtoolHandle, EthtoolMessage, EthtoolRingGetRequest, EthtoolRingSetRequest,
};

#[derive(Clone, Debug)]
pub struct EthtoolRingHandle(EthtoolHandle);

impl EthtoolRingHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolRingHandle(handle)
    }

    /// Retrieve the ethtool rings of an interface (equivalent to `ethtool -g
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolRingGetRequest {
        EthtoolRingGetRequest::new(self.0.clone(), message)
    }

    /// Set the ethtool rings of an interface (equivalent to `ethtool -G
    /// eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolRingSetRequest {
        EthtoolRingSetRequest::new(self.0.clone(), message)
    }
}
