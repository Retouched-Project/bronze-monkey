// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use std::collections::HashMap;

use crate::codec::externals::bm_registry_info::BMRegistryInfo;
use crate::devices::device_core::DeviceCore;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize, schemars::JsonSchema))]
#[cfg_attr(target_arch = "wasm32", serde(rename_all = "camelCase"))]
pub struct DeviceRecord {
    pub core: DeviceCore,
    pub info: Option<BMRegistryInfo>,
}

impl DeviceRecord {
    pub fn new(core: DeviceCore, info: Option<BMRegistryInfo>) -> Self {
        Self { core, info }
    }

    pub fn device_id(&self) -> &str {
        &self.core.device_id
    }
}

#[derive(Debug, Default, Clone)]
pub struct DeviceRegistry {
    devices: HashMap<String, DeviceRecord>,
}

impl DeviceRegistry {
    pub fn upsert(&mut self, record: DeviceRecord) -> Option<DeviceRecord> {
        self.devices.insert(record.device_id().to_owned(), record)
    }

    pub fn remove(&mut self, device_id: &str) -> Option<DeviceRecord> {
        self.devices.remove(device_id)
    }

    pub fn get(&self, device_id: &str) -> Option<&DeviceRecord> {
        self.devices.get(device_id)
    }

    pub fn get_mut(&mut self, device_id: &str) -> Option<&mut DeviceRecord> {
        self.devices.get_mut(device_id)
    }

    pub fn snapshot(&self) -> Vec<DeviceRecord> {
        self.devices.values().cloned().collect()
    }
}
