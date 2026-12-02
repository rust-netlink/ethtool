// SPDX-License-Identifier: MIT

use crate::{
    EthtoolChannelGetRequest, EthtoolChannelSetRequest, EthtoolHandle,
    EthtoolMessage,
};

#[derive(Clone, Debug)]
pub struct EthtoolChannelHandle(EthtoolHandle);

impl EthtoolChannelHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolChannelHandle(handle)
    }

    /// Retrieve the ethtool channels of an interface (equivalent to `ethtool -l
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolChannelGetRequest {
        EthtoolChannelGetRequest::new(self.0.clone(), message)
    }

    /// Set the ethtool channels of an interface (equivalent to `ethtool -L
    /// eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolChannelSetRequest {
        EthtoolChannelSetRequest::new(self.0.clone(), message)
    }
}
