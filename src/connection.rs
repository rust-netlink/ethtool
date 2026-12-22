// SPDX-License-Identifier: MIT

use std::{
    pin::Pin,
    task::{Context, Poll},
};

use futures_util::stream::{FusedStream, Stream};
use genetlink::RawGenlMessage;
use netlink_packet_core::NetlinkMessage;
use netlink_proto::{Connection, NetlinkUnsolicitedStream};
use netlink_sys::{AsyncSocket, SocketAddr};

use crate::{EthtoolError, EthtoolHandle};

/// A stream of unsolicited messages received from a netlink connection.
///
/// This stream is part of the crate's low-level escape hatch: it yields raw
/// `NetlinkMessage<RawGenlMessage>` items, where `RawGenlMessage` comes from
/// the re-exported [`genl`](crate::genl) crate. Call
/// [`RawGenlMessage::parse_into_genlmsg()`](crate::genl::RawGenlMessage::parse_into_genlmsg)
/// with [`EthtoolMessage`](crate::EthtoolMessage) to parse an ethtool
/// notification, or inspect the raw generic-netlink header and payload
/// directly.
///
/// This type hides the underlying stream implementation so that the crate
/// can change it without breaking the public API.
#[derive(Debug)]
pub struct NetlinkMessageStream {
    inner: NetlinkUnsolicitedStream<RawGenlMessage>,
}

impl NetlinkMessageStream {
    fn new(inner: NetlinkUnsolicitedStream<RawGenlMessage>) -> Self {
        Self { inner }
    }

    /// Close the receiving half of the stream.
    pub fn close(&mut self) {
        self.inner.close();
    }
}

impl Stream for NetlinkMessageStream {
    type Item = (NetlinkMessage<RawGenlMessage>, SocketAddr);

    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        match Pin::new(&mut self.inner).poll_next(cx) {
            Poll::Ready(Some(Ok(item))) => Poll::Ready(Some(item)),
            // The terminal connection error ends the unsolicited stream.
            Poll::Ready(Some(Err(err))) => {
                log::debug!("unsolicited netlink stream terminated: {err}");
                Poll::Ready(None)
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl FusedStream for NetlinkMessageStream {
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

/// Create a new ethtool generic-netlink connection using the default Tokio
/// socket.
///
/// Returns the connection event loop, an [`EthtoolHandle`] for sending
/// ethtool requests, and a [`NetlinkMessageStream`] for unsolicited
/// messages. Spawn or await the connection event loop for requests to be
/// processed.
///
/// The returned [`Connection`] and [`NetlinkMessageStream`] expose raw
/// generic-netlink types from the re-exported [`genl`](crate::genl) and
/// [`proto`](crate::proto) crates. They are the low-level escape hatch for
/// socket configuration and unparsed messages; typed ethtool operations go
/// through [`EthtoolHandle`].
#[cfg(feature = "tokio_socket")]
#[allow(clippy::type_complexity)]
pub fn new_connection() -> Result<
    (
        Connection<RawGenlMessage>,
        EthtoolHandle,
        NetlinkMessageStream,
    ),
    EthtoolError,
> {
    new_connection_with_socket()
}

/// Create a new ethtool generic-netlink connection using the specified
/// async socket type.
///
/// Returns the connection event loop, an [`EthtoolHandle`] for sending
/// ethtool requests, and a [`NetlinkMessageStream`] for unsolicited
/// messages. Spawn or await the connection event loop for requests to be
/// processed.
///
/// The returned [`Connection`] and [`NetlinkMessageStream`] expose raw
/// generic-netlink types from the re-exported [`genl`](crate::genl) and
/// [`proto`](crate::proto) crates. They are the low-level escape hatch for
/// socket configuration and unparsed messages; typed ethtool operations go
/// through [`EthtoolHandle`].
#[allow(clippy::type_complexity)]
pub fn new_connection_with_socket<S>() -> Result<
    (
        Connection<RawGenlMessage, S>,
        EthtoolHandle,
        NetlinkMessageStream,
    ),
    EthtoolError,
>
where
    S: AsyncSocket,
{
    let (mut conn, handle, messages) = genetlink::new_connection_with_socket()?;
    // Dumps report a late failure in NLMSG_DONE. Forward it so the request
    // stream can distinguish a complete dump from a truncated one.
    conn.set_forward_done(true);
    Ok((
        conn,
        EthtoolHandle::new(handle),
        NetlinkMessageStream::new(messages),
    ))
}
