// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolHandle, EthtoolMessage, EthtoolTsInfoGet,
    EthtoolTsInfoGetRequest, EthtoolTsInfoParsed,
};

impl EthtoolHandle {
    /// Retrieve the timestamping capabilities of `iface_name`.
    pub async fn get_tsinfo(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolTsInfoParsed, EthtoolError> {
        let message = EthtoolTsInfoGet::new_with_name(iface_name).build();
        let stream =
            EthtoolTsInfoGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the timestamping capabilities of all interfaces.
    pub async fn dump_tsinfo(
        &self,
    ) -> Result<Vec<EthtoolTsInfoParsed>, EthtoolError> {
        let message = EthtoolTsInfoGet::new().build();
        let stream =
            EthtoolTsInfoGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }
}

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

    /// Dump the ethtool timestamping capabilities of all interfaces.
    pub fn dump(&self) -> EthtoolTsInfoGetRequest {
        self.get(EthtoolTsInfoGet::new().build())
    }
}
