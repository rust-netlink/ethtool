// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolFecGet, EthtoolFecGetRequest, EthtoolFecParsed,
    EthtoolFecSetRequest, EthtoolHandle, EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the FEC configuration of `iface_name`.
    pub async fn get_fec(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolFecParsed, EthtoolError> {
        let message = EthtoolFecGet::new_with_name(iface_name).build();
        let stream = EthtoolFecGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the FEC configuration of all interfaces.
    pub async fn dump_fec(
        &self,
    ) -> Result<Vec<EthtoolFecParsed>, EthtoolError> {
        let message = EthtoolFecGet::new().build();
        let stream = EthtoolFecGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a FEC configuration.
    pub async fn apply_fec(
        &self,
        config: EthtoolFecParsed,
    ) -> Result<(), EthtoolError> {
        self.fec().set(config.build()?).execute().await
    }
}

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
