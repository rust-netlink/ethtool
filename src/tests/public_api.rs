// SPDX-License-Identifier: MIT

use std::any::type_name;

use futures_util::{stream::FusedStream, Stream};

use crate::{
    genl, packet_core, packet_ethtool, packet_generic, proto, sys, EthtoolAttr,
    EthtoolBit, EthtoolBitset, EthtoolBitsetValue, EthtoolChannelAttr,
    EthtoolChannelGet, EthtoolChannelGetRequest, EthtoolChannelHandle,
    EthtoolChannelParsed, EthtoolChannelSet, EthtoolChannelSetRequest,
    EthtoolCmd, EthtoolCoalesceAttr, EthtoolCoalesceGet,
    EthtoolCoalesceGetRequest, EthtoolCoalesceHandle,
    EthtoolCoalesceIrqModerationAttr, EthtoolCoalesceParsed,
    EthtoolCoalesceProfileAttr, EthtoolCoalesceSet, EthtoolCoalesceSetRequest,
    EthtoolError, EthtoolFeatureAttr, EthtoolFeatureGet,
    EthtoolFeatureGetRequest, EthtoolFeatureHandle, EthtoolFeatureParsed,
    EthtoolFeatureSet, EthtoolFeatureSetByNameRequest,
    EthtoolFeatureSetRequest, EthtoolFeatureSetTarget, EthtoolFecAttr,
    EthtoolFecGet, EthtoolFecGetRequest, EthtoolFecHandle, EthtoolFecMode,
    EthtoolFecParsed, EthtoolFecSet, EthtoolFecSetRequest, EthtoolFecStatAttr,
    EthtoolHandle, EthtoolHeaderAttr, EthtoolHeaderFlags,
    EthtoolInterfaceHeader, EthtoolLinkModeAttr,
    EthtoolLinkModeControllerSubordinateCfg,
    EthtoolLinkModeControllerSubordinateState, EthtoolLinkModeDuplex,
    EthtoolLinkModeGet, EthtoolLinkModeGetRequest, EthtoolLinkModeHandle,
    EthtoolLinkModeParsed, EthtoolLinkModeRateMatching, EthtoolLinkModeSet,
    EthtoolLinkModeSetRequest, EthtoolLinkStateAttr, EthtoolLinkStateGet,
    EthtoolLinkStateGetRequest, EthtoolLinkStateHandle, EthtoolLinkStateParsed,
    EthtoolMacStatsSrc, EthtoolMessage, EthtoolMessageBuilder,
    EthtoolModuleEepromAttr, EthtoolModuleEepromGet,
    EthtoolModuleEepromGetRequest, EthtoolModuleEepromHandle,
    EthtoolModuleEepromParsed, EthtoolPauseAttr, EthtoolPauseGet,
    EthtoolPauseGetRequest, EthtoolPauseHandle, EthtoolPauseParsed,
    EthtoolPauseSet, EthtoolPauseSetRequest, EthtoolPauseStatAttr,
    EthtoolRingAttr, EthtoolRingGet, EthtoolRingGetRequest, EthtoolRingHandle,
    EthtoolRingParsed, EthtoolRingSet, EthtoolRingSetRequest,
    EthtoolTcpDataSplit, EthtoolTsInfoAttr, EthtoolTsInfoGet,
    EthtoolTsInfoGetRequest, EthtoolTsInfoHandle, EthtoolTsInfoParsed,
    NetlinkMessageStream,
};

#[test]
fn public_dependency_paths_are_reexported() {
    let _ = type_name::<genl::RawGenlMessage>();
    let _ = type_name::<packet_core::DefaultNla>();
    let _ = type_name::<packet_ethtool::EthtoolMessage>();
    let _ = type_name::<packet_generic::GenlMessage<EthtoolMessage>>();
    let _ = type_name::<proto::Connection<genl::RawGenlMessage>>();
    let _ = type_name::<sys::SocketAddr>();
}

#[cfg(feature = "tokio_socket")]
#[test]
fn new_connection_uses_ethtool_error() {
    let _: fn() -> Result<_, EthtoolError> = crate::new_connection;
}

#[test]
fn connection_with_socket_uses_ethtool_error() {
    #[allow(dead_code)]
    fn check<S: sys::AsyncSocket>() {
        let _: fn() -> Result<_, EthtoolError> =
            crate::new_connection_with_socket::<S>;
    }

    #[cfg(feature = "tokio_socket")]
    check::<sys::TokioSocket>();
}

#[test]
fn low_level_connection_api_keeps_raw_generic_netlink_types() {
    type SocketConnection<S> = proto::Connection<genl::RawGenlMessage, S>;
    type ConnectionResult<C> =
        Result<(C, EthtoolHandle, NetlinkMessageStream), EthtoolError>;

    fn assert_stream<T>()
    where
        T: Stream<
                Item = (
                    packet_core::NetlinkMessage<genl::RawGenlMessage>,
                    sys::SocketAddr,
                ),
            > + FusedStream,
    {
    }

    assert_stream::<NetlinkMessageStream>();

    #[allow(dead_code)]
    fn check_socket<S: sys::AsyncSocket>() {
        let _: fn() -> ConnectionResult<SocketConnection<S>> =
            crate::new_connection_with_socket::<S>;
    }

    #[cfg(feature = "tokio_socket")]
    {
        type DefaultConnection = proto::Connection<genl::RawGenlMessage>;
        let _: fn() -> ConnectionResult<DefaultConnection> =
            crate::new_connection;

        check_socket::<sys::TokioSocket>();
    }
}

#[test]
fn ethtool_handle_wraps_existing_genetlink_handles() {
    let _: fn(genl::GenetlinkHandle) -> EthtoolHandle = EthtoolHandle::from;
    let _: fn(proto::ConnectionHandle<genl::RawGenlMessage>) -> EthtoolHandle =
        EthtoolHandle::from;
}

#[test]
fn public_request_and_builder_types_are_nameable() {
    let _ = type_name::<Option<EthtoolHandle>>();
    let _ = type_name::<Option<EthtoolError>>();
    let _ = type_name::<Option<NetlinkMessageStream>>();

    let _ = type_name::<Option<EthtoolPauseGet>>();
    let _ = type_name::<Option<EthtoolPauseSet>>();
    let _ = type_name::<Option<EthtoolFeatureGet>>();
    let _ = type_name::<Option<EthtoolFeatureSet>>();
    let _ = type_name::<Option<EthtoolLinkModeGet>>();
    let _ = type_name::<Option<EthtoolLinkModeSet>>();
    let _ = type_name::<Option<EthtoolLinkStateGet>>();
    let _ = type_name::<Option<EthtoolRingGet>>();
    let _ = type_name::<Option<EthtoolRingSet>>();
    let _ = type_name::<Option<EthtoolCoalesceGet>>();
    let _ = type_name::<Option<EthtoolCoalesceSet>>();
    let _ = type_name::<Option<EthtoolTsInfoGet>>();
    let _ = type_name::<Option<EthtoolFecGet>>();
    let _ = type_name::<Option<EthtoolFecSet>>();
    let _ = type_name::<Option<EthtoolChannelGet>>();
    let _ = type_name::<Option<EthtoolChannelSet>>();
    let _ = type_name::<Option<EthtoolModuleEepromGet>>();

    let _ = type_name::<Option<EthtoolMessageBuilder<EthtoolPauseGet>>>();
    let _ = type_name::<Option<EthtoolMessageBuilder<EthtoolPauseSet>>>();
    let _ = type_name::<Option<EthtoolPauseGetRequest>>();
    let _ = type_name::<Option<EthtoolPauseSetRequest>>();
    let _ = type_name::<Option<EthtoolFeatureGetRequest>>();
    let _ = type_name::<Option<EthtoolFeatureSetRequest>>();
    let _ = type_name::<Option<EthtoolFeatureSetByNameRequest>>();
    fn assert_feature_set_target<T: EthtoolFeatureSetTarget>() {}
    assert_feature_set_target::<EthtoolMessage>();
    assert_feature_set_target::<&str>();
    assert_feature_set_target::<String>();
    assert_feature_set_target::<&String>();
    let _ = type_name::<Option<EthtoolLinkModeGetRequest>>();
    let _ = type_name::<Option<EthtoolLinkModeSetRequest>>();
    let _ = type_name::<Option<EthtoolLinkStateGetRequest>>();
    let _ = type_name::<Option<EthtoolRingGetRequest>>();
    let _ = type_name::<Option<EthtoolRingSetRequest>>();
    let _ = type_name::<Option<EthtoolCoalesceGetRequest>>();
    let _ = type_name::<Option<EthtoolCoalesceSetRequest>>();
    let _ = type_name::<Option<EthtoolTsInfoGetRequest>>();
    let _ = type_name::<Option<EthtoolFecGetRequest>>();
    let _ = type_name::<Option<EthtoolFecSetRequest>>();
    let _ = type_name::<Option<EthtoolChannelGetRequest>>();
    let _ = type_name::<Option<EthtoolChannelSetRequest>>();
    let _ = type_name::<Option<EthtoolModuleEepromGetRequest>>();

    let _ = type_name::<Option<EthtoolPauseHandle>>();
    let _ = type_name::<Option<EthtoolFeatureHandle>>();
    let _ = type_name::<Option<EthtoolLinkModeHandle>>();
    let _ = type_name::<Option<EthtoolLinkStateHandle>>();
    let _ = type_name::<Option<EthtoolRingHandle>>();
    let _ = type_name::<Option<EthtoolCoalesceHandle>>();
    let _ = type_name::<Option<EthtoolTsInfoHandle>>();
    let _ = type_name::<Option<EthtoolFecHandle>>();
    let _ = type_name::<Option<EthtoolChannelHandle>>();
    let _ = type_name::<Option<EthtoolModuleEepromHandle>>();
    let _ = type_name::<Option<EthtoolPauseParsed>>();
    let _ = type_name::<Option<EthtoolInterfaceHeader>>();
    let _ = type_name::<Option<EthtoolChannelParsed>>();
    let _ = type_name::<Option<EthtoolRingParsed>>();
    let _ = type_name::<Option<EthtoolFecParsed>>();
    let _ = type_name::<Option<EthtoolLinkModeParsed>>();
    let _ = type_name::<Option<EthtoolLinkStateParsed>>();
    let _ = type_name::<Option<EthtoolCoalesceParsed>>();
    let _ = type_name::<Option<EthtoolFeatureParsed>>();
    let _ = type_name::<Option<EthtoolTsInfoParsed>>();
    let _ = type_name::<Option<EthtoolModuleEepromParsed>>();
}

#[test]
fn public_packet_types_are_nameable() {
    let _ = type_name::<Option<EthtoolAttr>>();
    let _ = type_name::<Option<EthtoolBit>>();
    let _ = type_name::<Option<EthtoolBitset>>();
    let _ = type_name::<Option<EthtoolBitsetValue>>();
    let _ = type_name::<Option<EthtoolCmd>>();
    let _ = type_name::<Option<EthtoolMessage>>();
    let _ = type_name::<Option<EthtoolHeaderAttr>>();
    let _ = type_name::<Option<EthtoolHeaderFlags>>();
    let _ = type_name::<Option<EthtoolChannelAttr>>();
    let _ = type_name::<Option<EthtoolCoalesceAttr>>();
    let _ = type_name::<Option<EthtoolCoalesceIrqModerationAttr>>();
    let _ = type_name::<Option<EthtoolCoalesceProfileAttr>>();
    let _ = type_name::<Option<EthtoolFeatureAttr>>();
    let _ = type_name::<Option<EthtoolFecAttr>>();
    let _ = type_name::<Option<EthtoolFecMode>>();
    let _ = type_name::<Option<EthtoolFecStatAttr>>();
    let _ = type_name::<Option<EthtoolLinkModeAttr>>();
    let _ = type_name::<Option<EthtoolLinkModeControllerSubordinateCfg>>();
    let _ = type_name::<Option<EthtoolLinkModeControllerSubordinateState>>();
    let _ = type_name::<Option<EthtoolLinkModeDuplex>>();
    let _ = type_name::<Option<EthtoolLinkModeRateMatching>>();
    let _ = type_name::<Option<EthtoolLinkStateAttr>>();
    let _ = type_name::<Option<EthtoolMacStatsSrc>>();
    let _ = type_name::<Option<EthtoolModuleEepromAttr>>();
    let _ = type_name::<Option<EthtoolPauseAttr>>();
    let _ = type_name::<Option<EthtoolPauseStatAttr>>();
    let _ = type_name::<Option<EthtoolRingAttr>>();
    let _ = type_name::<Option<EthtoolTcpDataSplit>>();
    let _ = type_name::<Option<EthtoolTsInfoAttr>>();
}
