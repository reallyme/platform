// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_app_bindings.proto. Do not edit.

/// Bind an example application operation to its typed contract.
#[macro_export]
macro_rules! bind_example_api {
    (example_app_config_document) => {
        /// Loads the checked-in example app config document for a host-selected profile.
        pub fn example_app_config_document(
            profile: AppConfigProfile,
        ) -> Result<ExampleAppConfigDocument, AppConfigDocumentError> {
            example_app_config_document_impl(profile)
        }
    };
    (for_tests_only_local_context) => {
        /// Constructs a local test context with no downstream dependencies.
        pub fn for_tests_only_local_context() -> ExampleAppContext {
            for_tests_only_local_context_impl()
        }
    };
    (hello) => {
        /// Runs the example hello use-case through the shared app context.
        pub fn hello(
            context: &ExampleAppContext,
            request: HelloRequest,
            deadline: Option<std::time::Duration>,
        ) -> Result<HelloResponse, ExampleAppError> {
            hello_impl(context, request, deadline)
        }
    };
    (app_health) => {
        /// Returns this app's own health contribution.
        pub fn app_health(_context: &ExampleAppContext) -> AppHealthContribution {
            app_health_impl(_context)
        }
    };
    (in_process_port) => {
        /// In-memory adapter used when the server hosts this app and a caller in the
        /// same process binds to the example contract.
        #[derive(Debug, Clone)]
        pub struct InProcessExamplePort {
            context: ExampleAppContext,
        }
        impl InProcessExamplePort {
            /// Constructs an in-process example port adapter.

            pub const fn new(context: ExampleAppContext) -> Self {
                Self { context }
            }
        }
    };
    (runtime_app_from_config_document) => {
        /// Builds the server-runtime adapter from a validated app JSONC config document.
        ///
        /// Every lifecycle item declared by the
        /// [`reallyme_app_kit::AppDescriptor`] is wired here: a startup readiness gate,
        /// a long-running background task, and a shutdown cleanup hook. Each runtime
        /// hook is constructed from the descriptor that carries its stable name, so the
        /// contract advertised by the app stays in sync with what the runtime actually
        /// executes.
        pub fn runtime_app_from_config_document(
            document: &ExampleAppConfigDocument,
            ports: ExamplePorts,
        ) -> Result<RuntimeApp, RuntimeAppAdapterError> {
            runtime_app_from_config_document_impl(document, ports)
        }
    };
    (http) => {
        /// Axum adapter that exposes example app behavior through HTTP.
        /// Builds the example app HTTP router without WebSocket support.
        pub fn router(context: ExampleAppContext) -> Router {
            router_impl(context)
        }
    };
    (http_with_websocket) => {
        /// Builds the example app HTTP router with an explicit WebSocket shutdown token.
        pub fn router(context: ExampleAppContext, shutdown: ShutdownToken) -> Router {
            router_impl(context, shutdown)
        }
    };
    (connect_service) => {
        /// Connect RPC service adapter for the example app.
        ///
        /// This type translates generated transport request/response types into the
        /// host-neutral app use-case. It deliberately does not own listeners,
        /// middleware, readiness, shutdown, or process lifecycle.
        #[derive(Debug)]
        pub struct ExampleConnectService {
            context: ExampleAppContext,
        }
        impl ExampleConnectService {
            /// Constructs the Connect service adapter.

            pub const fn new(context: ExampleAppContext) -> Self {
                Self { context }
            }
        }
    };
    (connect_router) => {
        /// Builds the app-owned Connect router.
        ///
        /// The example app carries a real Buf/protobuf contract, but generated Connect
        /// handlers remain transport adapters only. The app core stays host-neutral and
        /// the native server host owns the process lifecycle.
        pub fn connect_router(context: ExampleAppContext) -> Router {
            connect_router_impl(context)
        }
    };
}
