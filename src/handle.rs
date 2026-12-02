// SPDX-License-Identifier: MIT

use futures_util::{
    future::{ready, Either},
    stream, Stream, StreamExt,
};
use genetlink::GenetlinkHandle;
use netlink_packet_core::{
    NetlinkMessage, NetlinkPayload, NLM_F_ACK, NLM_F_DUMP, NLM_F_REQUEST,
};
use netlink_packet_generic::GenlMessage;

use crate::{
    EthtoolChannelHandle, EthtoolCmd, EthtoolCoalesceHandle, EthtoolError,
    EthtoolFeatureHandle, EthtoolFecHandle, EthtoolLinkModeHandle,
    EthtoolMessage, EthtoolModuleEEPROMHandle, EthtoolPauseHandle,
    EthtoolRingHandle, EthtoolTsInfoHandle,
};

#[derive(Clone, Debug)]
pub struct EthtoolHandle {
    handle: GenetlinkHandle,
}

impl EthtoolHandle {
    pub(crate) fn new(handle: GenetlinkHandle) -> Self {
        EthtoolHandle { handle }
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

    pub fn eeprom(&self) -> EthtoolModuleEEPROMHandle {
        EthtoolModuleEEPROMHandle::new(self.clone())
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

    let nl_header_flags = if ethtool_msg.is_dump() {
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

pub(crate) async fn ethtool_execute_set(
    handle: &EthtoolHandle,
    expected_cmd: EthtoolCmd,
    ethtool_msg: EthtoolMessage,
    flags: u16,
) -> Result<(), EthtoolError> {
    validate_request_command(expected_cmd, ethtool_msg.cmd)?;
    let mut nl_msg =
        NetlinkMessage::from(GenlMessage::from_payload(ethtool_msg));
    nl_msg.header.flags = flags;
    let mut response = handle.request(nl_msg).await?;
    while let Some(message) = response.next().await {
        parse_netlink_message(message)?;
    }
    Ok(())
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

fn parse_netlink_message(
    message: Result<NetlinkMessage<GenlMessage<EthtoolMessage>>, EthtoolError>,
) -> Result<Option<EthtoolMessage>, EthtoolError> {
    let message = message?;
    let (header, payload) = message.into_parts();
    match payload {
        NetlinkPayload::InnerMessage(message) => Ok(Some(message.payload)),
        NetlinkPayload::Error(error) if error.code.is_none() => Ok(None),
        NetlinkPayload::Error(error) => Err(EthtoolError::NetlinkError(error)),
        NetlinkPayload::Done(done) if done.code == 0 => Ok(None),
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
    fn failed_done_is_reported() {
        let mut done = DoneMessage::default();
        done.code = -22;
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
        let expected = EthtoolMessage {
            cmd: EthtoolCmd::PauseGetReply,
            nlas: Vec::new(),
        };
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
}
