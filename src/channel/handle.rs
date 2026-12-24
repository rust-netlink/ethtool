// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolChannelGet, EthtoolChannelGetRequest, EthtoolChannelParsed,
    EthtoolChannelSetRequest, EthtoolError, EthtoolHandle, EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the channel configuration of `iface_name`.
    pub async fn get_channel(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolChannelParsed, EthtoolError> {
        let message = EthtoolChannelGet::new_with_name(iface_name).build();
        let stream =
            EthtoolChannelGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the channel configuration of all interfaces.
    pub async fn dump_channel(
        &self,
    ) -> Result<Vec<EthtoolChannelParsed>, EthtoolError> {
        let message = EthtoolChannelGet::new().build();
        let stream =
            EthtoolChannelGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a channel configuration.
    pub async fn apply_channel(
        &self,
        config: EthtoolChannelParsed,
    ) -> Result<(), EthtoolError> {
        self.channel().set(config.build()?).execute().await
    }
}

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

    /// Dump the ethtool channels of all interfaces.
    pub fn dump(&self) -> EthtoolChannelGetRequest {
        self.get(EthtoolChannelGet::new().build())
    }

    /// Set the ethtool channels of an interface (equivalent to `ethtool -L
    /// eth1`)
    pub fn set(&self, message: EthtoolMessage) -> EthtoolChannelSetRequest {
        EthtoolChannelSetRequest::new(self.0.clone(), message)
    }
}
