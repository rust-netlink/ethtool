// SPDX-License-Identifier: MIT

use futures_util::{
    future::{ready, Either},
    stream, Stream, StreamExt,
};
use genetlink::{GenetlinkHandle, RawGenlMessage};
use netlink_packet_core::{
    NetlinkMessage, NetlinkPayload, NLM_F_ACK, NLM_F_DUMP, NLM_F_REQUEST,
};
use netlink_packet_generic::GenlMessage;
use netlink_proto::ConnectionHandle;

use crate::{
    EthtoolAttr, EthtoolChannelAttr, EthtoolChannelHandle, EthtoolCmd,
    EthtoolCoalesceAttr, EthtoolCoalesceHandle, EthtoolError,
    EthtoolFeatureAttr, EthtoolFeatureHandle, EthtoolFecAttr, EthtoolFecHandle,
    EthtoolHeaderAttr, EthtoolLinkModeAttr, EthtoolLinkModeHandle,
    EthtoolLinkStateAttr, EthtoolLinkStateHandle, EthtoolMessage,
    EthtoolModuleEepromAttr, EthtoolModuleEepromHandle, EthtoolPauseAttr,
    EthtoolPauseHandle, EthtoolRingAttr, EthtoolRingHandle, EthtoolTsInfoAttr,
    EthtoolTsInfoHandle,
};

/// Entry point for ethtool generic netlink requests.
///
/// The subsystem accessors build typed requests and expose their raw
/// [`EthtoolMessage`] stream, whose attributes are inspected through
/// [`EthtoolAttr`]. Parsed `get_*()` and `dump_*()` helpers return typed
/// configurations, and writable subsystems provide `apply_*()` helpers.
///
/// A handle is normally obtained from `new_connection()` or
/// [`new_connection_with_socket()`](crate::new_connection_with_socket), or
/// by wrapping an existing [`GenetlinkHandle`] or [`ConnectionHandle`] with
/// [`From`].
#[derive(Clone, Debug)]
pub struct EthtoolHandle {
    handle: GenetlinkHandle,
}

impl From<GenetlinkHandle> for EthtoolHandle {
    fn from(handle: GenetlinkHandle) -> Self {
        EthtoolHandle { handle }
    }
}

impl From<ConnectionHandle<RawGenlMessage>> for EthtoolHandle {
    fn from(handle: ConnectionHandle<RawGenlMessage>) -> Self {
        Self::from(GenetlinkHandle::from(handle))
    }
}

impl EthtoolHandle {
    pub(crate) fn new(handle: GenetlinkHandle) -> Self {
        Self::from(handle)
    }

    pub fn pause(&self) -> EthtoolPauseHandle {
        EthtoolPauseHandle::new(self.clone())
    }

    pub fn feature(&self) -> EthtoolFeatureHandle {
        EthtoolFeatureHandle::new(self.clone())
    }

    pub fn link_mode(&self) -> EthtoolLinkModeHandle {
        EthtoolLinkModeHandle::new(self.clone())
    }

    pub fn link_state(&self) -> EthtoolLinkStateHandle {
        EthtoolLinkStateHandle::new(self.clone())
    }

    pub fn ring(&self) -> EthtoolRingHandle {
        EthtoolRingHandle::new(self.clone())
    }

    pub fn coalesce(&self) -> EthtoolCoalesceHandle {
        EthtoolCoalesceHandle::new(self.clone())
    }

    pub fn tsinfo(&self) -> EthtoolTsInfoHandle {
        EthtoolTsInfoHandle::new(self.clone())
    }

    pub fn fec(&self) -> EthtoolFecHandle {
        EthtoolFecHandle::new(self.clone())
    }

    pub fn channel(&self) -> EthtoolChannelHandle {
        EthtoolChannelHandle::new(self.clone())
    }

    pub fn eeprom(&self) -> EthtoolModuleEepromHandle {
        EthtoolModuleEepromHandle::new(self.clone())
    }

    /// Clear the cached ethtool generic-netlink family ID.
    ///
    /// Call this after observing that the family may have been unregistered
    /// or its ID may have been reassigned, for example after reloading a
    /// module.
    pub async fn clear_family_cache(&self) {
        self.handle.clear_family_cache().await;
    }

    /// Remove one generic-netlink family from the resolver cache.
    ///
    /// Returns `true` when the family was cached.
    pub async fn invalidate_family_cache(&self, family_name: &str) -> bool {
        self.handle.invalidate_family_cache(family_name).await
    }

    pub async fn request(
        &self,
        message: NetlinkMessage<GenlMessage<EthtoolMessage>>,
    ) -> Result<
        impl Stream<
            Item = Result<
                NetlinkMessage<GenlMessage<EthtoolMessage>>,
                EthtoolError,
            >,
        >,
        EthtoolError,
    > {
        let response = self
            .handle
            .request(message)
            .await
            .map_err(EthtoolError::from)?;
        Ok(response.map(|message| message.map_err(EthtoolError::from)))
    }
}

pub(crate) fn ethtool_execute_get(
    handle: EthtoolHandle,
    expected_cmd: EthtoolCmd,
    ethtool_msg: EthtoolMessage,
) -> impl Stream<Item = Result<EthtoolMessage, EthtoolError>> + Send + Unpin {
    if let Err(error) = validate_request_command(expected_cmd, ethtool_msg.cmd)
    {
        return Box::pin(Either::Right(stream::once(
            async move { Err(error) },
        )));
    }

    let nl_header_flags = if is_dump(&ethtool_msg) {
        // The NLM_F_ACK is required due to bug of kernel:
        //  https://bugzilla.redhat.com/show_bug.cgi?id=1953847
        // without `NLM_F_MULTI`, rust-netlink will not parse
        // multiple netlink message in single socket reply.
        // Using NLM_F_ACK will force rust-netlink to parse all till
        // acked at the end.
        NLM_F_DUMP | NLM_F_REQUEST | NLM_F_ACK
    } else {
        NLM_F_REQUEST
    };

    let mut nl_msg =
        NetlinkMessage::from(GenlMessage::from_payload(ethtool_msg));

    nl_msg.header.flags = nl_header_flags;
    Box::pin(Either::Left(
        stream::once(async move { handle.request(nl_msg).await }).flat_map(
            |response| match response {
                Ok(response) => Either::Left(response.filter_map(|message| {
                    ready(match parse_netlink_message(message) {
                        Ok(Some(message)) => Some(Ok(message)),
                        Ok(None) => None,
                        Err(error) => Some(Err(error)),
                    })
                })),
                Err(err) => Either::Right(stream::once(async move {
                    Err::<EthtoolMessage, EthtoolError>(err)
                })),
            },
        ),
    ))
}

pub(crate) async fn collect_single_parsed<T>(
    mut stream: impl Stream<Item = Result<EthtoolMessage, EthtoolError>> + Unpin,
    iface_name: &str,
) -> Result<T, EthtoolError>
where
    T: TryFrom<EthtoolMessage, Error = EthtoolError>,
{
    let mut parsed = Vec::new();
    while let Some(reply) = stream.next().await {
        parsed.push(T::try_from(reply?)?);
    }
    match parsed.len() {
        1 => Ok(parsed.remove(0)),
        0 => Err(EthtoolError::Bug(format!(
            "Got no reply from kernel for interface `{iface_name}`"
        ))),
        count => Err(EthtoolError::Bug(format!(
            "Got {count} replies from kernel for interface `{iface_name}`"
        ))),
    }
}

pub(crate) async fn collect_dump_parsed<T>(
    mut stream: impl Stream<Item = Result<EthtoolMessage, EthtoolError>> + Unpin,
) -> Result<Vec<T>, EthtoolError>
where
    T: TryFrom<EthtoolMessage, Error = EthtoolError>,
{
    let mut parsed = Vec::new();
    while let Some(reply) = stream.next().await {
        parsed.push(T::try_from(reply?)?);
    }
    Ok(parsed)
}

pub(crate) async fn ethtool_execute_set(
    handle: &EthtoolHandle,
    expected_cmd: EthtoolCmd,
    ethtool_msg: EthtoolMessage,
    flags: u16,
) -> Result<Option<EthtoolMessage>, EthtoolError> {
    validate_request_command(expected_cmd, ethtool_msg.cmd)?;
    let mut nl_msg =
        NetlinkMessage::from(GenlMessage::from_payload(ethtool_msg));
    nl_msg.header.flags = flags;
    let response = handle.request(nl_msg).await?;
    collect_set_replies(response).await
}

async fn collect_set_replies(
    mut response: impl Stream<
            Item = Result<
                NetlinkMessage<GenlMessage<EthtoolMessage>>,
                EthtoolError,
            >,
        > + Unpin,
) -> Result<Option<EthtoolMessage>, EthtoolError> {
    let mut replies = Vec::new();
    while let Some(message) = response.next().await {
        if let Some(reply) = parse_netlink_message(message)? {
            replies.push(reply);
        }
    }
    match replies.len() {
        0 => Ok(None),
        1 => Ok(Some(replies.remove(0))),
        count => Err(EthtoolError::Bug(format!(
            "Got {count} replies from kernel for a set request"
        ))),
    }
}

fn validate_request_command(
    expected: EthtoolCmd,
    actual: EthtoolCmd,
) -> Result<(), EthtoolError> {
    if actual == expected {
        Ok(())
    } else {
        Err(EthtoolError::InvalidInput(format!(
            "Expected {expected:?} request, got {actual:?}"
        )))
    }
}

/// Whether `ethtool_msg` has no target interface and should be sent as a dump.
pub(crate) fn is_dump(ethtool_msg: &EthtoolMessage) -> bool {
    !ethtool_msg.attrs.iter().any(attr_has_device)
}

fn attr_has_device(attr: &EthtoolAttr) -> bool {
    let headers = match attr {
        EthtoolAttr::Pause(EthtoolPauseAttr::Header(headers))
        | EthtoolAttr::Feature(EthtoolFeatureAttr::Header(headers))
        | EthtoolAttr::LinkMode(EthtoolLinkModeAttr::Header(headers))
        | EthtoolAttr::LinkState(EthtoolLinkStateAttr::Header(headers))
        | EthtoolAttr::Ring(EthtoolRingAttr::Header(headers))
        | EthtoolAttr::Coalesce(EthtoolCoalesceAttr::Header(headers))
        | EthtoolAttr::TsInfo(EthtoolTsInfoAttr::Header(headers))
        | EthtoolAttr::Fec(EthtoolFecAttr::Header(headers))
        | EthtoolAttr::Channel(EthtoolChannelAttr::Header(headers))
        | EthtoolAttr::ModuleEeprom(EthtoolModuleEepromAttr::Header(headers)) => {
            headers
        }
        _ => return false,
    };
    headers.iter().any(|header| {
        matches!(
            header,
            EthtoolHeaderAttr::DevIndex(_) | EthtoolHeaderAttr::DevName(_)
        )
    })
}

fn parse_netlink_message(
    message: Result<NetlinkMessage<GenlMessage<EthtoolMessage>>, EthtoolError>,
) -> Result<Option<EthtoolMessage>, EthtoolError> {
    let message = message?;
    let (header, payload) = message.into_parts();
    match payload {
        NetlinkPayload::InnerMessage(message) => Ok(Some(message.payload)),
        NetlinkPayload::Error(error) if error.code == 0 => Ok(None),
        NetlinkPayload::Error(error) => Err(EthtoolError::NetlinkError(error)),
        NetlinkPayload::Done(done) if matches!(done.code, None | Some(0)) => {
            Ok(None)
        }
        NetlinkPayload::Done(done) => Err(EthtoolError::NetlinkDoneError(done)),
        payload => Err(EthtoolError::UnexpectedMessage(NetlinkMessage::new(
            header, payload,
        ))),
    }
}

#[cfg(test)]
mod tests {
    use netlink_packet_core::DoneMessage;

    use super::*;

    #[test]
    fn successful_done_is_not_a_reply_item() {
        let message = NetlinkMessage::new(
            Default::default(),
            NetlinkPayload::Done(DoneMessage::default()),
        );

        assert_eq!(parse_netlink_message(Ok(message)).unwrap(), None);
    }

    #[test]
    fn successful_ack_is_not_a_reply_item() {
        let message = NetlinkMessage::new(
            Default::default(),
            NetlinkPayload::Error(Default::default()),
        );

        assert_eq!(parse_netlink_message(Ok(message)).unwrap(), None);
    }

    #[test]
    fn failed_done_is_reported() {
        let mut done = DoneMessage::default();
        done.code = Some(-22);
        let message = NetlinkMessage::new(
            Default::default(),
            NetlinkPayload::Done(done.clone()),
        );

        assert!(matches!(
            parse_netlink_message(Ok(message)).unwrap_err(),
            EthtoolError::NetlinkDoneError(_)
        ));
    }

    #[test]
    fn inner_message_is_unwrapped() {
        let expected =
            EthtoolMessage::new(EthtoolCmd::PauseGetReply, Vec::new());
        let message =
            NetlinkMessage::from(GenlMessage::from_payload(expected.clone()));

        assert_eq!(parse_netlink_message(Ok(message)).unwrap(), Some(expected));
    }

    #[test]
    fn mismatched_request_command_is_rejected() {
        assert!(matches!(
            validate_request_command(
                EthtoolCmd::PauseGet,
                EthtoolCmd::FeatureGet,
            ),
            Err(EthtoolError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn set_without_reply_returns_none() {
        let messages = vec![
            Ok(NetlinkMessage::new(
                Default::default(),
                NetlinkPayload::Error(Default::default()),
            )),
            Ok(NetlinkMessage::new(
                Default::default(),
                NetlinkPayload::Done(Default::default()),
            )),
        ];

        let reply = collect_set_replies(stream::iter(messages)).await.unwrap();

        assert_eq!(reply, None);
    }

    #[tokio::test]
    async fn set_reply_is_returned() {
        let expected =
            EthtoolMessage::new(EthtoolCmd::FeatureGetReply, Vec::new());
        let messages = vec![Ok(NetlinkMessage::from(
            GenlMessage::from_payload(expected.clone()),
        ))];

        let reply = collect_set_replies(stream::iter(messages)).await.unwrap();

        assert_eq!(reply, Some(expected));
    }

    #[tokio::test]
    async fn multiple_set_replies_are_reported() {
        let message = NetlinkMessage::from(GenlMessage::from_payload(
            EthtoolMessage::new(EthtoolCmd::FeatureGetReply, Vec::new()),
        ));
        let messages = vec![Ok(message.clone()), Ok(message)];

        let err = collect_set_replies(stream::iter(messages))
            .await
            .unwrap_err();

        assert!(matches!(err, EthtoolError::Bug(_)));
    }
}
