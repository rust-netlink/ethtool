// SPDX-License-Identifier: MIT

use crate::{
    handle::{collect_dump_parsed, collect_single_parsed},
    EthtoolError, EthtoolFeatureGet, EthtoolFeatureGetRequest,
    EthtoolFeatureParsed, EthtoolFeatureSetTarget, EthtoolHandle,
    EthtoolMessage,
};

impl EthtoolHandle {
    /// Retrieve the feature configuration of `iface_name`.
    pub async fn get_feature(
        &self,
        iface_name: &str,
    ) -> Result<EthtoolFeatureParsed, EthtoolError> {
        let message = EthtoolFeatureGet::new_with_name(iface_name).build();
        let stream =
            EthtoolFeatureGetRequest::new(self.clone(), message).execute();
        collect_single_parsed(stream, iface_name).await
    }

    /// Retrieve the feature configuration of all interfaces.
    pub async fn dump_feature(
        &self,
    ) -> Result<Vec<EthtoolFeatureParsed>, EthtoolError> {
        let message = EthtoolFeatureGet::new().build();
        let stream =
            EthtoolFeatureGetRequest::new(self.clone(), message).execute();
        collect_dump_parsed(stream).await
    }

    /// Apply a feature configuration.
    pub async fn apply_feature(
        &self,
        config: EthtoolFeatureParsed,
    ) -> Result<(), EthtoolError> {
        self.feature().set(config.build()?).execute().await
    }
}

#[derive(Clone, Debug)]
pub struct EthtoolFeatureHandle(EthtoolHandle);

impl EthtoolFeatureHandle {
    pub fn new(handle: EthtoolHandle) -> Self {
        EthtoolFeatureHandle(handle)
    }

    /// Retrieve the ethtool features of an interface (equivalent to `ethtool -k
    /// eth1`)
    pub fn get(&self, message: EthtoolMessage) -> EthtoolFeatureGetRequest {
        EthtoolFeatureGetRequest::new(self.0.clone(), message)
    }

    /// Dump the ethtool features of all interfaces.
    pub fn dump(&self) -> EthtoolFeatureGetRequest {
        self.get(EthtoolFeatureGet::new().build())
    }

    /// Set the ethtool features of an interface (equivalent to `ethtool -K
    /// eth1`)
    ///
    /// Passing an [`EthtoolMessage`] sends a prepared raw `FEATURES_SET`
    /// request. Passing an interface name (`&str` or `String`) starts an
    /// [`EthtoolFeatureSetByNameRequest`] builder that resolves feature
    /// names against the changeable features of the interface.
    ///
    /// [`EthtoolFeatureSetByNameRequest`]:
    ///     crate::EthtoolFeatureSetByNameRequest
    pub fn set<T: EthtoolFeatureSetTarget>(&self, target: T) -> T::Request {
        target.into_feature_set_request(self.0.clone())
    }
}
