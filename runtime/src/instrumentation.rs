use introspection_sdk::{
    messages::{InputMessage, OutputMessage},
    GenerationUpdate, IntrospectionSpanProcessor, Observation, ObservationConfig, SpanProcessorConfig,
};
use opentelemetry::{global, trace::Tracer, KeyValue};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};

use chartered_core::{CognitionRequest, CognitionResponse, MessageRole};

const SERVICE_NAME: &str = "chartered-runtime";

#[derive(Clone)]
pub struct RuntimeInstrumentation {
    conversation_id: String,
    tracer: global::BoxedTracer,
    _provider: std::sync::Arc<SdkTracerProvider>,
}

impl RuntimeInstrumentation {
    pub fn from_env(conversation_id: impl Into<String>) -> Option<Self> {
        let processor = IntrospectionSpanProcessor::new(
            SpanProcessorConfig::builder()
                .service_name(SERVICE_NAME)
                .build(),
        )
        .ok()?;

        let provider = SdkTracerProvider::builder()
            .with_resource(Resource::builder().with_service_name(SERVICE_NAME).build())
            .with_span_processor(processor)
            .build();
        let provider = std::sync::Arc::new(provider);
        global::set_tracer_provider(provider.clone());
        let tracer = global::tracer(SERVICE_NAME);

        Some(Self {
            conversation_id: conversation_id.into(),
            tracer,
            _provider: provider,
        })
    }

    pub async fn trace_generation<F, Fut, E>(
        &self,
        agent_name: &str,
        model: &str,
        request: &CognitionRequest,
        call: F,
    ) -> Result<CognitionResponse, E>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<CognitionResponse, E>>,
        E: std::fmt::Display,
    {
        let input = request
            .messages
            .iter()
            .map(|m| match m.role {
                MessageRole::System => InputMessage::system(m.content.clone()),
                MessageRole::User => InputMessage::user(m.content.clone()),
                MessageRole::Assistant => InputMessage::assistant(m.content.clone()),
            })
            .collect();

        let mut observation = Observation::start(
            &self.tracer,
            ObservationConfig::generation("chat", model)
                .with_system("openai")
                .with_input(input)
                .with_attribute(KeyValue::new(
                    "gen_ai.conversation.id",
                    self.conversation_id.clone(),
                ))
                .with_attribute(KeyValue::new("gen_ai.agent.name", agent_name.to_string())),
        );

        let result = call().await;
        match &result {
            Ok(response) => observation.update_generation(
                GenerationUpdate::new()
                    .with_response_model(model)
                    .with_output(vec![OutputMessage::assistant(response.text.clone())])
                    .with_full_usage(introspection_sdk::Usage {
                        input_tokens: Some(i64::from(response.input_tokens)),
                        output_tokens: Some(i64::from(response.output_tokens)),
                        total_tokens: Some(i64::from(
                            response.input_tokens + response.output_tokens,
                        )),
                    }),
            ),
            Err(e) => observation.update_generation(
                GenerationUpdate::new()
                    .with_status(opentelemetry::trace::Status::error(e.to_string())),
            ),
        }

        result
    }
}
