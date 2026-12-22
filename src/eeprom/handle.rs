// SPDX-License-Identifier: MIT

use crate::{EthtoolHandle, EthtoolMessage, EthtoolModuleEepromGetRequest};

#[derive(Clone, Debug)]
pub struct EthtoolModuleEepromHandle(EthtoolHandle);

impl EthtoolModuleEepromHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolModuleEepromHandle(handle)
    }

    /// Retrieve the module EEPROM data pages of an interface (used by `ethtool
    /// -m eth1`)
    pub fn get(
        &self,
        message: EthtoolMessage,
    ) -> EthtoolModuleEepromGetRequest {
        EthtoolModuleEepromGetRequest::new(self.0.clone(), message)
    }
}
