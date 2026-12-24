// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolCoalesceGet, EthtoolCoalesceGetRequest, EthtoolCoalesceParsed,
    EthtoolCoalesceSetRequest, EthtoolError, EthtoolHandle, EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the coalescing configuration of `iface_name`.
    pub async fn get_coalesce(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolCoalesceParsed, EthtoolError> {
        let message = EthtoolCoalesceGet::new_with_name(iface_name).build();
        let stream =
            EthtoolCoalesceGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the coalescing configuration of all interfaces.
    pub async fn dump_coalesce(
        &self,
    ) -> Result<Vec<EthtoolCoalesceParsed>, EthtoolError> {
        let message = EthtoolCoalesceGet::new().build();
        let stream =
            EthtoolCoalesceGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a coalescing configuration.
    pub async fn apply_coalesce(
        &self,
        config: EthtoolCoalesceParsed,
    ) -> Result<(), EthtoolError> {
        self.coalesce().set(config.build()?).execute().await
    }
}

#[derive(Clone, Debug)]
pub struct EthtoolCoalesceHandle(EthtoolHandle);

impl EthtoolCoalesceHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolCoalesceHandle(handle)
    }

    /// Retrieve the ethtool coalescing settings of an interface (equivalent to
    /// `ethtool -c
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolCoalesceGetRequest {
        EthtoolCoalesceGetRequest::new(self.0.clone(), message)
    }

    /// Dump the ethtool coalescing settings of all interfaces.
    pub fn dump(&self) -> EthtoolCoalesceGetRequest {
        self.get(EthtoolCoalesceGet::new().build())
    }

    /// Set the ethtool coalescing settings of an interface (equivalent to
    /// `ethtool -C eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolCoalesceSetRequest {
        EthtoolCoalesceSetRequest::new(self.0.clone(), message)
    }
}
