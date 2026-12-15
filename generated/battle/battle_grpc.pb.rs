/// Generated client implementations.
pub mod battle_stream_client {
    #![allow(unused_imports, dead_code, missing_docs, clippy::wildcard_imports)]
    use grpc::client::*;
    use grpc_protobuf::*;
    use grpc_protobuf::client::*;
    #[derive(Debug, Clone)]
    pub struct BattleStreamClient<T> {
        channel: T,
    }
    impl<T> BattleStreamClient<T>
    where
        T: grpc::client::Invoke,
    {
        pub fn new(channel: T) -> Self {
            Self { channel }
        }
        pub fn stream_elements(
            &self,
        ) -> BidiCallBuilder<'_, &T, super::BattleElement, super::BattleElementAck> {
            BidiCallBuilder::new(&self.channel, "/battle.BattleStream/StreamElements")
        }
    }
}
/// Generated server implementations.
pub mod battle_stream_server {
    #![allow(unused_variables, dead_code, missing_docs, clippy::wildcard_imports)]
    mod method_wrappers {
        pub(super) struct StreamElements<T> {
            pub(super) service: std::sync::Arc<T>,
        }
        impl<T: super::BattleStream> grpc_protobuf::server::BidiStreamingMethod
        for StreamElements<T> {
            type Request = super::super::BattleElement;
            type Response = super::super::BattleElementAck;
            async fn call(
                &self,
                requests: grpc_protobuf::server::GrpcStreamingRequest<
                    super::super::BattleElement,
                >,
                responses: grpc_protobuf::server::GrpcStreamingResponse<
                    '_,
                    super::super::BattleElementAck,
                >,
            ) -> grpc_protobuf::ServerStatus {
                self.service.stream_elements(requests, responses).await
            }
        }
    }
    /// Generated trait containing gRPC methods that should be implemented for use with BattleStreamServer.
    #[grpc::async_trait]
    pub trait BattleStream: std::marker::Send + std::marker::Sync + 'static {
        async fn stream_elements(
            &self,
            request: grpc_protobuf::server::GrpcStreamingRequest<super::BattleElement>,
            responses: grpc_protobuf::server::GrpcStreamingResponse<
                '_,
                super::BattleElementAck,
            >,
        ) -> grpc_protobuf::ServerStatus {
            Err(
                grpc_protobuf::ServerStatusError::new(
                    grpc_protobuf::StatusCodeError::Unimplemented,
                    "Not yet implemented",
                ),
            )
        }
    }
    #[derive(Debug)]
    pub struct BattleStreamServer<T> {
        inner: std::sync::Arc<T>,
    }
    impl<T> BattleStreamServer<T> {
        pub fn new(inner: T) -> Self {
            Self::from_arc(std::sync::Arc::new(inner))
        }
        pub fn from_arc(inner: std::sync::Arc<T>) -> Self {
            Self { inner }
        }
    }
    impl<T: BattleStream> grpc::server::service::Service for BattleStreamServer<T> {
        fn descriptor(&self) -> grpc::server::descriptor::ServiceDescriptor {
            grpc::server::descriptor::ServiceDescriptor::new(
                "battle.BattleStream",
                vec![
                    grpc::server::descriptor::MethodDescriptor::new("/battle.BattleStream/StreamElements"),
                ],
            )
        }
        fn register_methods(
            self,
        ) -> std::vec::Vec<
            (std::string::String, std::sync::Arc<dyn grpc::server::DynHandle>),
        > {
            vec![
                ("/battle.BattleStream/StreamElements".to_string(),
                std::sync::Arc::new(grpc_protobuf::server::BidiStreamingAdapter::new(method_wrappers::StreamElements
                { service : self.inner.clone(), })),),
            ]
        }
    }
}
