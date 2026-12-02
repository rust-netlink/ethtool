// SPDX-License-Identifier: MIT

use thiserror::Error;

use genetlink::GenetlinkError;
use netlink_packet_core::{DoneMessage, ErrorMessage, NetlinkMessage};
use netlink_packet_generic::GenlMessage;

use crate::EthtoolMessage;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EthtoolError {
    #[error("Received an unexpected message {0:?}")]
    UnexpectedMessage(NetlinkMessage<GenlMessage<EthtoolMessage>>),

    #[error("Received a netlink error message {0}")]
    NetlinkError(ErrorMessage),

    #[error("Received a netlink dump error {0:?}")]
    NetlinkDoneError(DoneMessage),

    #[error("A netlink request failed: {0}")]
    RequestFailed(#[source] GenetlinkError),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("A bug in this crate")]
    Bug(String),
}

impl From<GenetlinkError> for EthtoolError {
    fn from(error: GenetlinkError) -> Self {
        match error {
            GenetlinkError::NetlinkError(error) => Self::NetlinkError(error),
            error => Self::RequestFailed(error),
        }
    }
}
