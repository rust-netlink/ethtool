// SPDX-License-Identifier: MIT

use crate::{EthtoolFecGetRequest, EthtoolHandle, EthtoolMessage};

#[derive(Clone, Debug)]
pub struct EthtoolFecHandle(EthtoolHandle);

impl EthtoolFecHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolFecHandle(handle)
    }

    /// Retrieve the FEC configuration of an interface.
    pub fn get(&self, message: EthtoolMessage) -> EthtoolFecGetRequest {
        EthtoolFecGetRequest::new(self.0.clone(), message)
    }
}
