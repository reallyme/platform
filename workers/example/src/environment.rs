// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::error::ExampleWorkerHostError;
use js_sys::{JsString, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use zeroize::Zeroizing;

pub(crate) struct Env(JsValue);

impl Env {
    pub(crate) fn new(value: JsValue) -> Result<Self, ExampleWorkerHostError> {
        if !value.is_object() || value.is_null() || js_sys::Array::is_array(&value) {
            return Err(ExampleWorkerHostError::InvalidConfiguration);
        }
        Ok(Self(value))
    }

    pub(crate) fn var(&self, name: &str) -> Result<Zeroizing<String>, ExampleWorkerHostError> {
        self.binding(name, 65_536)
    }

    pub(crate) fn secret(&self, name: &str) -> Result<Zeroizing<String>, ExampleWorkerHostError> {
        self.binding(name, 256)
    }

    fn binding(
        &self,
        name: &str,
        maximum: u32,
    ) -> Result<Zeroizing<String>, ExampleWorkerHostError> {
        let value = Reflect::get(&self.0, &JsValue::from_str(name))
            .map_err(|_| ExampleWorkerHostError::InvalidConfiguration)?;
        let text = value
            .dyn_ref::<JsString>()
            .ok_or(ExampleWorkerHostError::InvalidConfiguration)?;
        // Bound UTF-16 before copying from the host, then enforce UTF-8 bytes.
        if text.length() > maximum {
            return Err(ExampleWorkerHostError::InvalidConfiguration);
        }
        let value = Zeroizing::new(
            value
                .as_string()
                .ok_or(ExampleWorkerHostError::InvalidConfiguration)?,
        );
        let limit =
            usize::try_from(maximum).map_err(|_| ExampleWorkerHostError::InvalidConfiguration)?;
        if value.len() > limit {
            return Err(ExampleWorkerHostError::InvalidConfiguration);
        }
        Ok(value)
    }
}
