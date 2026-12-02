// SPDX-License-Identifier: MIT

use crate::{EthtoolHandle, EthtoolMessage, EthtoolTsInfoGetRequest};

#[derive(Clone, Debug)]
pub struct EthtoolTsInfoHandle(EthtoolHandle);

impl EthtoolTsInfoHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolTsInfoHandle(handle)
    }

    /// Retrieve the ethtool timestamping capabilities of an interface
    pub fn get(&self, message: EthtoolMessage) -> EthtoolTsInfoGetRequest {
        EthtoolTsInfoGetRequest::new(self.0.clone(), message)
    }
}
