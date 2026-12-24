// SPDX-License-Identifier: MIT

use futures_util::StreamExt;

use crate::{
    EthtoolError, EthtoolHandle, EthtoolMessage, EthtoolPauseGet,
    EthtoolPauseGetRequest, EthtoolPauseParsed, EthtoolPauseSetRequest,
};

impl EthtoolHandle {
    /// Retrieve the pause configuration of `iface_name` (equivalent to
    /// `ethtool -a eth1`).
    ///
    /// The `iface_name` is mandatory, use [EthtoolHandle::dump_pause] to
    /// query all interfaces.
    pub async fn get_pause(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolPauseParsed, EthtoolError> {
        let message = EthtoolPauseGet::new_with_name(iface_name).build();
        let mut stream =
            EthtoolPauseGetRequest::new(self.clone(), message).execute();

        let mut configs = Vec::new();
        while let Some(config) = stream.next().await {
            configs.push(EthtoolPauseParsed::try_from(config?)?);
        }

        match configs.len() {
            1 => Ok(configs.remove(0)),
            0 => Err(EthtoolError::Bug(format!(
                "Got no pause reply from kernel for interface `{iface_name}`"
            ))),
            count => Err(EthtoolError::Bug(format!(
                "Got {count} pause replies from kernel for interface \
                 `{iface_name}`"
            ))),
        }
    }

    /// Retrieve the pause configuration of all interfaces (equivalent to
    /// `ethtool -a`).
    pub async fn dump_pause(
        &self,
    ) -> Result<Vec<EthtoolPauseParsed>, EthtoolError> {
        let message = EthtoolPauseGet::new().build();
        let mut stream =
            EthtoolPauseGetRequest::new(self.clone(), message).execute();

        let mut configs = Vec::new();
        while let Some(config) = stream.next().await {
            configs.push(EthtoolPauseParsed::try_from(config?)?);
        }

        Ok(configs)
    }

    /// Apply a pause configuration (equivalent to `ethtool -A eth1 ...`).
    ///
    /// Only fields holding `Some` in `config` are sent, the kernel keeps the
    /// current value of the other pause properties. The interface is taken
    /// from [EthtoolInterfaceHeader::iface_name] or, when it is not set,
    /// from [EthtoolInterfaceHeader::iface_index].
    pub async fn apply_pause(
        &self,
        config: EthtoolPauseParsed,
    ) -> Result<(), EthtoolError> {
        self.pause().set(config.build()?).execute().await
    }
}

#[derive(Clone, Debug)]
pub struct EthtoolPauseHandle(EthtoolHandle);

impl EthtoolPauseHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolPauseHandle(handle)
    }

    /// Retrieve the pause setting of an interface (equivalent to `ethtool -a
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolPauseGetRequest {
        EthtoolPauseGetRequest::new(self.0.clone(), message)
    }

    /// Dump the pause configuration of all interfaces.
    pub fn dump(&self) -> EthtoolPauseGetRequest {
        self.get(EthtoolPauseGet::new().build())
    }

    /// Apply a pause configuration (equivalent to `ethtool -A eth1 ...`).
    ///
    /// Only fields holding `Some` in `config` are sent, the kernel keeps
    /// the current value of the other pause properties.
    pub fn set(&self, message: EthtoolMessage) -> EthtoolPauseSetRequest {
        EthtoolPauseSetRequest::new(self.0.clone(), message)
    }
}
