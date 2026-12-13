// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::AppContractError;
use crate::app_contract as wire;

impl From<crate::AppPermission> for wire::AppPermission {
    fn from(value: crate::AppPermission) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppPermission> for crate::AppPermission {
    type Error = AppContractError;
    fn try_from(value: wire::AppPermission) -> Result<Self, Self::Error> {
        Ok(Self::new(crate::AppPermissionName::new(value.name)?))
    }
}

impl From<crate::AppCapability> for wire::AppCapability {
    fn from(value: crate::AppCapability) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppCapability> for crate::AppCapability {
    type Error = AppContractError;
    fn try_from(value: wire::AppCapability) -> Result<Self, Self::Error> {
        Ok(Self::new(crate::AppCapabilityName::new(value.name)?))
    }
}

impl From<crate::AppStartupCheckDescriptor> for wire::AppStartupCheckDescriptor {
    fn from(value: crate::AppStartupCheckDescriptor) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppStartupCheckDescriptor> for crate::AppStartupCheckDescriptor {
    type Error = AppContractError;
    fn try_from(value: wire::AppStartupCheckDescriptor) -> Result<Self, Self::Error> {
        Ok(Self::new(crate::AppLifecycleName::new(value.name)?))
    }
}

impl From<crate::AppBackgroundTaskDescriptor> for wire::AppBackgroundTaskDescriptor {
    fn from(value: crate::AppBackgroundTaskDescriptor) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppBackgroundTaskDescriptor> for crate::AppBackgroundTaskDescriptor {
    type Error = AppContractError;
    fn try_from(value: wire::AppBackgroundTaskDescriptor) -> Result<Self, Self::Error> {
        Ok(Self::new(crate::AppLifecycleName::new(value.name)?))
    }
}

impl From<crate::AppCleanupHookDescriptor> for wire::AppCleanupHookDescriptor {
    fn from(value: crate::AppCleanupHookDescriptor) -> Self {
        Self {
            name: value.name().as_str().to_owned(),
            ..Default::default()
        }
    }
}
impl TryFrom<wire::AppCleanupHookDescriptor> for crate::AppCleanupHookDescriptor {
    type Error = AppContractError;
    fn try_from(value: wire::AppCleanupHookDescriptor) -> Result<Self, Self::Error> {
        Ok(Self::new(crate::AppLifecycleName::new(value.name)?))
    }
}
