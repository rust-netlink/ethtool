// SPDX-License-Identifier: MIT

use crate::{
    EthtoolFecGet, EthtoolFecGetRequest, EthtoolFecSetRequest, EthtoolHandle,
    EthtoolMessage,
};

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

    /// Dump the FEC configuration of all interfaces.
    pub fn dump(&self) -> EthtoolFecGetRequest {
        self.get(EthtoolFecGet::new().build())
    }

    /// Set the FEC configuration of an interface.
    pub fn set(&self, message: EthtoolMessage) -> EthtoolFecSetRequest {
        EthtoolFecSetRequest::new(self.0.clone(), message)
    }
}
