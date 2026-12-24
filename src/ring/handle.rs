// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolHandle, EthtoolMessage, EthtoolRingGet,
    EthtoolRingGetRequest, EthtoolRingParsed, EthtoolRingSetRequest,
};

impl EthtoolHandle {
    /// Retrieve the ring configuration of `iface_name`.
    pub async fn get_ring(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolRingParsed, EthtoolError> {
        let message = EthtoolRingGet::new_with_name(iface_name).build();
        let stream =
            EthtoolRingGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the ring configuration of all interfaces.
    pub async fn dump_ring(
        &self,
    ) -> Result<Vec<EthtoolRingParsed>, EthtoolError> {
        let message = EthtoolRingGet::new().build();
        let stream =
            EthtoolRingGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a ring configuration.
    pub async fn apply_ring(
        &self,
        config: EthtoolRingParsed,
    ) -> Result<(), EthtoolError> {
        self.ring().set(config.build()?).execute().await
    }
}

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

    /// Dump the ethtool rings of all interfaces.
    pub fn dump(&self) -> EthtoolRingGetRequest {
        self.get(EthtoolRingGet::new().build())
    }

    /// Set the ethtool rings of an interface (equivalent to `ethtool -G
    /// eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolRingSetRequest {
        EthtoolRingSetRequest::new(self.0.clone(), message)
    }
}
