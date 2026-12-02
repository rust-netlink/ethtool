// SPDX-License-Identifier: MIT

use crate::{EthtoolHandle, EthtoolMessage, EthtoolRingGetRequest};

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
}
