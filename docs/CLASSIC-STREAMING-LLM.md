# Classic streaming LLM

A native process plugin that provides the Classic text model can stream its
answer text to the host while it is still generating, so speech starts at the
first sentence instead of after the complete reply — the same pipeline the
built-in providers already use.

## Enable the extension

Use SDK `jarvis_plugin_sdk::streaming_llm` with the `process` feature. Use
the existing `process::serve_rpc` entry point and manifest
`"kind": "rust", "api": 2, "provides": ["llm", "llm_stream"]`. Keep answering
`llm.chat` with the complete final text; that path still applies to calls
outside Classic speech and hosts without this extension.

The optional extension is versioned independently of process RPC v2. An older
host ignores the new capability and sends the plain `llm.chat` request. A new
host offers streaming only to API 2 process plugins with `llm_stream`, and
only when the caller can speak partial text (Classic with a TTS provider
other than `none`/`gemini`). Lua plugins never receive the offer.

## Offer and deltas

When streaming is offered, the `llm.chat` request gains one field:

```json
{"messages": [...], "tools": [...], "stream": {"version": 1, "id": "llm-7"}}
```

While handling that request, send answer chunks back with the host callback
`llm.delta` (SDK: `HostLink::llm_delta(stream_id, text)`):

```json
{"stream": "llm-7", "text": "Первое предложение. "}
```

The callback replies JSON `null`. Rules:

- Chunks arrive in order; their concatenation must reproduce the final
  answer text (the `text` of the `llm.chat` reply, up to surrounding
  whitespace the host trims anyway). Send sentence-sized chunks when you
  can — the host speaks complete sentences as they arrive.
- One delta is at most 4 KiB of UTF-8, all deltas of one stream at most
  32 KiB. Empty deltas are ignored. Exceeding the stream limit closes the
  stream; the final reply is still processed normally.
- The stream is bound to the (plugin, id) pair and closes when the
  `llm.chat` call finishes. A late or unknown stream ID is an error —
  ignore it and just return the final answer.
- If the final reply is `{text, tool_calls}`, deltas of that step are
  spoken as they arrive; the next step after tool results gets a fresh
  stream ID. The host inserts a separator between steps.
- If the deltas and the final text disagree, already-spoken sentences are
  not retracted; history records the final text and the host logs a warning.
- Interruption cuts the speech queue on the host side; the `llm.chat` call
  itself is not cancelled, same as for built-in providers. The 30 s
  `llm.chat` timeout is unchanged.

Without a `stream` field in the request, answer exactly as before and do
not call `llm.delta`.

## Verify without a device

```sh
cargo test --manifest-path jarvis/Cargo.toml -p jarvis-plugin-sdk --features process
cargo test --manifest-path jarvis/Cargo.toml -p jarvis llm_delta
```
