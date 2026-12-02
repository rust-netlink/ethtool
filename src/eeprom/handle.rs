// SPDX-License-Identifier: MIT

use crate::{EthtoolHandle, EthtoolMessage, EthtoolModuleEEPROMGetRequest};

#[derive(Clone, Debug)]
pub struct EthtoolModuleEEPROMHandle(EthtoolHandle);

impl EthtoolModuleEEPROMHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolModuleEEPROMHandle(handle)
    }

    /// Retrieve the module EEPROM data pages of an interface (used by `ethtool
    /// -m eth1`)
    pub fn get(
        &self,
        message: EthtoolMessage,
    ) -> EthtoolModuleEEPROMGetRequest {
        EthtoolModuleEEPROMGetRequest::new(self.0.clone(), message)
    }
}
