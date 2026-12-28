// SPDX-License-Identifier: MIT

use futures_util::Stream;

use crate::{
    ethtool_execute_get, EthtoolCmd, EthtoolError, EthtoolHandle,
    EthtoolMessage,
};

#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolLinkStateGetRequest {
    handle: EthtoolHandle,
    message: EthtoolMessage,
}

impl EthtoolLinkStateGetRequest {
    pub(crate) fn new(handle: EthtoolHandle, message: EthtoolMessage) -> Self {
        EthtoolLinkStateGetRequest { handle, message }
    }

    /// Return a mutable reference to the request message.
    pub fn message_mut(&mut self) -> &mut EthtoolMessage {
        &mut self.message
    }

    /// Execute the request and return all matching replies.
    pub fn execute(
        self,
    ) -> impl Stream<Item = Result<EthtoolMessage, EthtoolError>> + Send + Unpin
    {
        let EthtoolLinkStateGetRequest { handle, message } = self;
        ethtool_execute_get(handle, EthtoolCmd::LinkStateGet, message)
    }
}
