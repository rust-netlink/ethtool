// SPDX-License-Identifier: MIT

use std::fmt;

use genetlink::GenetlinkError;
use netlink_packet_core::{DoneMessage, ErrorMessage, NetlinkMessage};
use netlink_packet_generic::GenlMessage;

use crate::EthtoolMessage;

#[derive(Debug)]
#[non_exhaustive]
pub enum EthtoolError {
    UnexpectedMessage(NetlinkMessage<GenlMessage<EthtoolMessage>>),

    NetlinkError(ErrorMessage),

    NetlinkDoneError(DoneMessage),

    RequestFailed(GenetlinkError),

    InvalidInput(String),

    Bug(String),
}

impl fmt::Display for EthtoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedMessage(msg) => {
                write!(f, "Received an unexpected message {msg:?}")
            }
            Self::NetlinkError(err) => {
                write!(f, "Received a netlink error message {err}")
            }
            Self::NetlinkDoneError(done) => {
                write!(f, "Received a netlink dump error {done:?}")
            }
            Self::RequestFailed(err) => {
                write!(f, "A netlink request failed: {err}")
            }
            Self::InvalidInput(err) => write!(f, "Invalid input: {err}"),
            Self::Bug(_) => write!(f, "A bug in this crate"),
        }
    }
}

impl std::error::Error for EthtoolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NetlinkError(err) => Some(err),
            Self::RequestFailed(err) => Some(err),
            _ => None,
        }
    }
}

impl From<GenetlinkError> for EthtoolError {
    fn from(error: GenetlinkError) -> Self {
        match error {
            GenetlinkError::NetlinkError(error) => Self::NetlinkError(error),
            error => Self::RequestFailed(error),
        }
    }
}
