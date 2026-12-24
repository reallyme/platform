// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/typesense/v1/typesense.proto. Do not edit.

impl DocumentBuffer {
    pub(super) fn append<T: serde::Serialize + ?Sized>(
        &mut self,
        document: &T,
    ) -> TypesenseResult<()> {
        serde_json::to_writer(self, document).map_err(|_| serialization_failed())
    }
}

pub(super) fn encode<T: serde::Serialize + ?Sized>(document: &T) -> TypesenseResult<Bytes> {
    let mut writer = DocumentBuffer::default();
    writer.append(document)?;
    Ok(writer.finish())
}
