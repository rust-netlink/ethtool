// SPDX-License-Identifier: MIT

use crate::{
    EthtoolFeatureGetRequest, EthtoolFeatureSetRequest, EthtoolHandle,
    EthtoolMessage,
};

#[derive(Clone, Debug)]
pub struct EthtoolFeatureHandle(EthtoolHandle);

impl EthtoolFeatureHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolFeatureHandle(handle)
    }

    /// Retrieve the ethtool features of an interface (equivalent to `ethtool -k
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolFeatureGetRequest {
        EthtoolFeatureGetRequest::new(self.0.clone(), message)
    }

    /// Set the ethtool features of an interface (equivalent to `ethtool -K
    /// eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolFeatureSetRequest {
        EthtoolFeatureSetRequest::new(self.0.clone(), message)
    }
}
