//! Data frames for subscriptions requesting `x-codeagent-trace-context: 1`.
//! A legacy peer or an event without context can omit `metadata`. The SSE cursor
//! and control frames are transport state and never carry a business context.
use super::event::Event;
use crate::openapi_support::{nullable, present};
use schemars::JsonSchema;
use serde::de::{
    DeserializeSeed, IgnoredAny, IntoDeserializer, MapAccess, Visitor, value::MapAccessDeserializer,
};
use serde::{Deserialize, Deserializer, Serialize};

/// Context captured when the event was published, including on replay.
/// Receivers validate W3C values at the trust boundary before adopting them.
#[derive(JsonSchema, Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SseTraceMetadata {
    pub traceparent: String,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub tracestate: Option<String>,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub session_id: Option<String>,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub turn_id: Option<String>,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub operation_id: Option<String>,
    #[schemars(with = "String")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub agent_id: Option<String>,
}

/// `/event` data. Decode the original typed event after extracting its transport metadata.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct SseDataFrame {
    #[serde(flatten)]
    pub event: Event,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_metadata"
    )]
    pub metadata: Option<SseTraceMetadata>,
}

fn present_metadata<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<SseTraceMetadata>, D::Error> {
    struct MetadataVisitor;

    impl<'de> Visitor<'de> for MetadataVisitor {
        type Value = Option<SseTraceMetadata>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("an SSE trace metadata object")
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            SseTraceMetadata::deserialize(MapAccessDeserializer::new(map)).map(Some)
        }
    }

    deserializer.deserialize_map(MetadataVisitor)
}

/// `/global/event` places the same data frame inside the directory envelope.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalSseDataFrame {
    #[serde(rename = "directory", deserialize_with = "nullable")]
    pub workspace: Option<String>,
    pub payload: SseDataFrame,
}

impl SseDataFrame {
    /// Decode a received business data frame while tolerating malformed or extended
    /// trace metadata. The typed event still undergoes its original validation.
    pub fn decode_received(data: &str) -> serde_json::Result<Self> {
        let mut deserializer = serde_json::Deserializer::from_str(data);
        let frame = deserialize_received_data(&mut deserializer)?;
        deserializer.end()?;
        Ok(frame)
    }

    /// Extract optional transport metadata when the caller decodes the event
    /// separately, for example with a generated SDK of a different version.
    /// Call this only for business data frames and validate W3C values before use.
    pub fn decode_received_metadata(data: &str) -> Option<SseTraceMetadata> {
        serde_json::from_str::<MetadataOnly>(data).ok()?.0
    }
}

impl GlobalSseDataFrame {
    /// Decode a received global business data frame with the same metadata policy.
    pub fn decode_received(data: &str) -> serde_json::Result<Self> {
        struct GlobalFrameVisitor;

        impl<'de> Visitor<'de> for GlobalFrameVisitor {
            type Value = GlobalSseDataFrame;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a global SSE business data frame")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                ReceivedGlobalSseDataFrame::deserialize(MapAccessDeserializer::new(map))
            }
        }

        let mut deserializer = serde_json::Deserializer::from_str(data);
        let frame = deserializer.deserialize_map(GlobalFrameVisitor)?;
        deserializer.end()?;
        Ok(frame)
    }

    /// Extract metadata from the global payload when the caller decodes the
    /// business event separately.
    pub fn decode_received_metadata(data: &str) -> Option<SseTraceMetadata> {
        if !data.trim_start().starts_with('{') {
            return None;
        }
        serde_json::from_str::<ReceivedGlobalMetadata>(data)
            .ok()?
            .payload
            .0
    }
}

// Keep the serialized protocol shape closed while accepting extensions at the
// receiving boundary. Known fields retain the sender's type and presence rules.
#[derive(Deserialize)]
#[serde(remote = "SseTraceMetadata")]
struct ReceivedTraceMetadata {
    traceparent: String,
    #[serde(default, deserialize_with = "present")]
    tracestate: Option<String>,
    #[serde(default, deserialize_with = "present")]
    session_id: Option<String>,
    #[serde(default, deserialize_with = "present")]
    turn_id: Option<String>,
    #[serde(default, deserialize_with = "present")]
    operation_id: Option<String>,
    #[serde(default, deserialize_with = "present")]
    agent_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ReceivedMetadata {
    Known {
        #[serde(flatten, with = "ReceivedTraceMetadata")]
        metadata: SseTraceMetadata,
    },
    Invalid(IgnoredAny),
}

#[derive(Deserialize)]
#[serde(remote = "GlobalSseDataFrame", deny_unknown_fields)]
struct ReceivedGlobalSseDataFrame {
    #[serde(rename = "directory", deserialize_with = "nullable")]
    workspace: Option<String>,
    #[serde(deserialize_with = "deserialize_received_data")]
    payload: SseDataFrame,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReceivedGlobalMetadata {
    #[serde(rename = "directory", deserialize_with = "nullable")]
    _workspace: Option<String>,
    payload: MetadataOnly,
}

struct MetadataOnly(Option<SseTraceMetadata>);

impl<'de> Deserialize<'de> for MetadataOnly {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MetadataVisitor;

        impl<'de> Visitor<'de> for MetadataVisitor {
            type Value = MetadataOnly;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("an SSE business data frame")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let mut business = BusinessEventMap {
                    map,
                    saw_metadata: false,
                    metadata: None,
                };
                while business.next_key::<IgnoredAny>()?.is_some() {
                    business.next_value::<IgnoredAny>()?;
                }
                Ok(MetadataOnly(business.metadata))
            }
        }

        deserializer.deserialize_map(MetadataVisitor)
    }
}

fn deserialize_received_data<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<SseDataFrame, D::Error> {
    struct FrameVisitor;

    impl<'de> Visitor<'de> for FrameVisitor {
        type Value = SseDataFrame;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("an SSE business data frame")
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            let mut business = BusinessEventMap {
                map,
                saw_metadata: false,
                metadata: None,
            };
            let event = Event::deserialize(MapAccessDeserializer::new(&mut business))?;
            Ok(SseDataFrame {
                event,
                metadata: business.metadata,
            })
        }
    }

    deserializer.deserialize_map(FrameVisitor)
}

/// Pass the business fields to `Event` directly, retaining duplicate keys and
/// nested structure so the legacy event deserializer applies its validation.
struct BusinessEventMap<A> {
    map: A,
    saw_metadata: bool,
    metadata: Option<SseTraceMetadata>,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for BusinessEventMap<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        while let Some(key) = self.map.next_key::<String>()? {
            if key != "metadata" {
                return seed.deserialize(key.into_deserializer()).map(Some);
            }
            if self.saw_metadata {
                self.map.next_value::<IgnoredAny>()?;
                self.metadata = None;
            } else {
                self.saw_metadata = true;
                if let ReceivedMetadata::Known { metadata } = self.map.next_value()? {
                    self.metadata = Some(metadata);
                }
            }
        }
        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        self.map.next_value_seed(seed)
    }
}
