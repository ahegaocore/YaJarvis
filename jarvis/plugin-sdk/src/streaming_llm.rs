//! Versioned Classic streaming LLM text over the existing process RPC.
//!
//! A provider that declares [`CAPABILITY`] may receive a [`StreamOffer`] in
//! the `llm.chat` request (`"stream": {"version": 1, "id": "..."}`) when the
//! host is ready to speak partial text. While handling that request the
//! provider sends text chunks back with the `llm.delta` host callback
//! ([`crate::process::HostLink::llm_delta`]); the final `llm.chat` reply is
//! unchanged (a string or `{text, tool_calls}` with the complete text).
use serde::{Deserialize, Serialize};

/// Manifest capability for API 2 providers that also support `llm.chat`.
pub const CAPABILITY: &str = "llm_stream";
/// Streaming protocol version, independent of the process API version.
pub const VERSION: u16 = 1;
/// Host callback that carries one [`Delta`]. The reply is JSON null.
pub const DELTA: &str = "llm.delta";
/// Maximum UTF-8 byte length of one delta.
pub const MAX_DELTA_BYTES: usize = 4 * 1024;
/// Maximum UTF-8 byte length of all deltas of one stream.
pub const MAX_STREAM_BYTES: usize = 32 * 1024;

/// Offer embedded in an `llm.chat` request as its `stream` field.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StreamOffer {
    /// Requested protocol version.
    pub version: u16,
    /// Opaque stream ID assigned by the host; echo it in every [`Delta`].
    pub id: String,
}

impl StreamOffer {
    /// Whether this build speaks the offered protocol version.
    pub fn supported(&self) -> bool {
        self.version == VERSION && !self.id.is_empty()
    }
}

/// One chunk of partial answer text for the stream named by `stream`.
#[derive(Deserialize, Serialize)]
pub struct Delta {
    /// Stream ID from [`StreamOffer`].
    pub stream: String,
    /// Next piece of answer text, in order. Concatenation of all deltas
    /// must reproduce the final answer text.
    pub text: String,
}

impl std::fmt::Debug for Delta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Delta")
            .field("text_bytes", &self.text.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_support_checks_version_and_id() {
        assert!(StreamOffer { version: VERSION, id: "s1".into() }.supported());
        assert!(!StreamOffer { version: VERSION + 1, id: "s1".into() }.supported());
        assert!(!StreamOffer { version: VERSION, id: String::new() }.supported());
    }

    #[test]
    fn debug_omits_text() {
        let delta = Delta { stream: "s1".into(), text: "private answer".into() };
        assert!(!format!("{delta:?}").contains("private"));
    }
}
