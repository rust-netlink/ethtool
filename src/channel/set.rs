// SPDX-License-Identifier: MIT

use netlink_packet_core::{NLM_F_ACK, NLM_F_REQUEST};

use crate::{
    ethtool_execute_set, EthtoolCmd, EthtoolError, EthtoolHandle,
    EthtoolMessage,
};

/// A request to apply an `ETHTOOL_MSG_CHANNELS_SET` message.
#[derive(Clone, Debug)]
#[must_use]
pub struct EthtoolChannelSetRequest {
    handle: EthtoolHandle,
    message: EthtoolMessage,
    flags: u16,
}

impl EthtoolChannelSetRequest {
    pub(crate) fn new(handle: EthtoolHandle, message: EthtoolMessage) -> Self {
        Self {
            handle,
            message,
            flags: NLM_F_REQUEST | NLM_F_ACK,
        }
    }

    /// Return a mutable reference to the request message.
    pub fn message_mut(&mut self) -> &mut EthtoolMessage {
        &mut self.message
    }

    /// Override the netlink header flags.
    pub fn set_flags(mut self, flags: u16) -> Self {
        self.flags = flags;
        self
    }

    /// Execute the request.
    ///
    /// Any optional kernel reply is discarded; use
    /// [`EthtoolChannelSetRequest::execute_with_reply()`] to inspect it.
    pub async fn execute(self) -> Result<(), EthtoolError> {
        let Self {
            handle,
            message,
            flags,
        } = self;
        ethtool_execute_set(&handle, EthtoolCmd::ChannelSet, message, flags)
            .await
            .map(|_| ())
    }

    /// Execute the request and return the optional kernel reply.
    ///
    /// Most `_SET` commands only send a netlink acknowledgement, so this
    /// returns `Ok(None)`. Commands with an optional `_SET_REPLY`, such as
    /// `ETHTOOL_MSG_FEATURES_SET` unless
    /// [`EthtoolHeaderFlags::OmitReply`](crate::EthtoolHeaderFlags::OmitReply)
    /// is set, return `Ok(Some(message))`.
    pub async fn execute_with_reply(
        self,
    ) -> Result<Option<EthtoolMessage>, EthtoolError> {
        let Self {
            handle,
            message,
            flags,
        } = self;
        ethtool_execute_set(&handle, EthtoolCmd::ChannelSet, message, flags)
            .await
    }
}
