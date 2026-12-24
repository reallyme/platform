// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_contract_descriptor.proto. Do not edit.

const _: fn(AppContractName, &'static str, &'static [AppContractService]) -> AppContractDescriptor =
    AppContractDescriptor::new;

const _: fn(&AppContractDescriptor) -> &AppContractName = AppContractDescriptor::name;

const _: fn(&AppContractDescriptor) -> &'static str = AppContractDescriptor::proto_package;

const _: fn(&AppContractDescriptor) -> &'static [AppContractService] =
    AppContractDescriptor::services;

const _: fn(&'static str) -> AppContractService = AppContractService::new;

const _: fn(AppContractService) -> &'static str = AppContractService::service_name;
