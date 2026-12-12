# Capability doc — sinfonia

- **Server:** sinfonia 0.2.0 (`ai.qompass/sinfonia`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/sinfonia/bin/sinfonia` (specs at `/opt/sinfonia/specs/` generated from source commit `3d0f342`)
  - The MCP face's source on branch `pax/sinfonia-mcp-20261208` in this repo (see the §6 divergence note: `main` does not carry it)
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — sinfonia

    - **Server:** sinfonia 0.2.0 (`ai.qompass/sinfonia`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/sinfonia/bin/sinfonia` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Call sinfonia before planning any session on the estate wireless GPU platform: sinfonia_info first for the contract vocabulary and bounds, then validate and decide through its tools — never guess capabilities, codec order, or admission from memory.\n…\nRead results exactly: a denied admission is a successful result with verdict \"denied\" and the reason naming the rule — accept it; do not re-argue it with altered inputs unless the real host state changed."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as sinfonia enters it):
    ```json
    "tools": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** 7 tools served from compiled-in definitions (`tool_definitions()` in `src/bin/sinfonia/server.rs`); no `listChanged` (the list cannot change within a build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | sinfonia_info | T | F | T | F | Contract introspection read from the library itself. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "plan-session" },
          "argument": { "name": "device-class", "value": "nvi" } } }

    ← { "result": { "completion": {
          "values": ["nvidia_discrete", "nvidia_external"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as sinfonia's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `prompts: []` and `resourceTemplates: []`, and there are no resources at all — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "verdict": { "enum": ["admitted", "denied"] }, "reason": { "type": "string" } }, "required": ["verdict"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No `instructions`.**
      - The highest-leverage gap: every client session currently meets sinfonia as a bare tool list.
      - Fix: set the §1 string in `get_info`. One string, no surface change.
    ```

---

## 1. Instructions

- **Current state: none.**
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `serverInfo` (in `_meta`) — no `instructions`.
  - In source, `get_info` (`src/bin/sinfonia/server.rs`, `impl ServerHandler for SinfoniaServer`) sets protocol version, capabilities, and server info only; no instructions are set anywhere in the tree.
- **Counts:** 1,681 chars total; first line 248 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Call sinfonia before planning any session on the estate wireless GPU platform: sinfonia_info first for the contract vocabulary and bounds, then validate and decide through its tools — never guess capabilities, codec order, or admission from memory.\nSinfonia is the contract core for API-remoted rendering (Mesa Venus/Zink), scoped CUDA shims, and NVENC/Quick Sync frame return: device classes and their capabilities, the frame-return codec ladder, validated session requests, and the deterministic host admission decision. The server is stateless and pure — every tool is a function of its arguments and the contract library; nothing is reserved, allocated, or started by calling it.\nBuild devices and session requests through sinfonia_device_validate and sinfonia_session_validate; build the admission question (host state, host/client codec lists, request) only from values those constructors accept, then call sinfonia_admission_decide.\nUse sinfonia_codec_ladder and sinfonia_codec_negotiate for codec questions; never hard-code a preference order — the ladder is av1, hevc, h264 today and the contract is the record.\nIf the work is not about this GPU platform's devices, codecs, session requests, or admission, do not call sinfonia at all.\nRead results exactly: a denied admission is a successful result with verdict \"denied\" and the reason naming the rule — accept it; do not re-argue it with altered inputs unless the real host state changed. An isError result is a typed refusal: contract_error names the bound crossed in its kind and details, invalid_argument names the bad argument. Fix the named input or stop; never invent values outside the contract's enums and bounds."
```

- **Drafting notes** — each forced by the live surface or the source:
  - The string names the stateless/pure property explicitly, because the tool name `sinfonia_admission_decide` invites the misreading that a call reserves a GPU; in source the handler is a unit struct (`SinfoniaServer`) and `admission::admit` is a pure function.
  - The codec ladder order in the string (`av1`, `hevc`, `h264`) is the live `sinfonia_info` / `codec::Codec::LADDER` order, and the string itself tells the caller not to hard-code it.
  - No tool name in the string is invented: all seven are the live `tools/list` names.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "tools": {}
}
```

- **Net:**
  - The declared set is already honest — the narrowest in the fleet, and accurate: this is a tools-only server.
  - The only capability-class gap is not in this object at all — it is the missing `instructions` (§1), which the era carries on the discover result, not inside `capabilities`.

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` returns `[]` and `resources/templates/list` returns `[]` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — sinfonia enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (sinfonia enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server declares and serves no MCP extension: live discover carries no `extensions` key and no `_meta.ui` link exists on any tool.
  - The agent card's `https://qompass.ai/extensions/mcp-interface/v1` entry is a card-level discovery manifest (how to invoke the server), not an MCP capability declaration — it does not belong in this object.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter** (sinfonia enters nothing):

```json
"extensions": {}
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its only out-of-band output is a stderr warning for unknown command-line arguments (`src/bin/sinfonia/main.rs`).
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (sinfonia enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts; live `prompts/list` returns `[]` (answered by the SDK default, not by a declared capability).
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (sinfonia enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server holds no resources; live `resources/list` returns `[]` and `resources/templates/list` returns `[]` (both answered by the SDK default, not by a declared capability).
  - The contract's tables are exposed as tools (`sinfonia_info`, `sinfonia_device_classes`, `sinfonia_codec_ladder`), which is the surface callers already use.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter** (sinfonia enters nothing):

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 7 tools served from compiled-in definitions (`tool_definitions()` in `src/bin/sinfonia/server.rs`), test-asserted as seven uniquely named `sinfonia_`-prefixed tools.
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
  - In source this is the one capability switched on: `ServerCapabilities::builder().enable_tools()` in `get_info`.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **7 tools**, and every one carries all four hints explicitly.
- **In source:** one blanket helper in `src/bin/sinfonia/server.rs`:
  - `read_ann()` = readOnly T / destructive F / idempotent T / openWorld F, applied to all seven tools in `tool_definitions()`.
- **Defaults:** "spec default" never applies, because nothing is unset.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile (the only profile sinfonia has):**

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### All seven tools — one profile, and it is exact

- **Verdict:** the current profile is correct for all seven; no change recommended.
- **Why:** the handler holds no state at all (`SinfoniaServer` is a unit struct; dispatch is synchronous and pure). Every tool is a function of its arguments and the contract library's constants — introspection, constructor validation, codec selection, and the admission decision. None of them modifies any environment, so readOnly T is literally true, not a courtesy; idempotent T and openWorld F follow from the same purity.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the tool definitions) |
|---|---|---|---|---|---|
| sinfonia_info | T | F | T | F | Name, version, registry name, era, and the contract's vocabulary and bounds, read from the library itself (`tool_info`). |
| sinfonia_device_classes | T | F | T | F | Every device class with its per-class capabilities (`DeviceClass::capabilities`); a table read. |
| sinfonia_device_validate | T | F | T | F | Runs `Device::new` on caller-supplied values and reports the result; a validation verdict creates and stores nothing. |
| sinfonia_codec_ladder | T | F | T | F | The codec ladder in preference order with ranks (`Codec::LADDER`); a table read. |
| sinfonia_codec_negotiate | T | F | T | F | `codec::select` over two caller-supplied lists; pure selection, no state. |
| sinfonia_session_validate | T | F | T | F | Runs `SessionRequest::new` and reports the request with its class facts; stores nothing. |
| sinfonia_admission_decide | T | F | T | F | `admission::admit` — pure and deterministic over the supplied host state, codec lists, and request. The name invites a "this reserves a GPU" misreading; it decides about described state and allocates nothing (the §1 string says so). |

- **openWorld F is correct for all 7:** sinfonia interacts only with its own compiled-in contract tables and the caller's arguments, never with an external or open set of entities.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `prompts: []` and `resourceTemplates: []`, and `resources: []` — there are no resources at all, fixed or templated.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-miss worth recording:**
  - Several tool arguments are chosen from small server-held sets — the device-class enum (5 values), the codec enum (3), the session-class enum (3).
  - But those are closed `enum` lists already carried in each tool's `inputSchema`, and completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If sinfonia ever grows a prompt (e.g. a "plan-session" prompt taking a device-class argument), that argument becomes the first real candidate, completing from the contract's class table.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — sinfonia serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "plan-session" },
      "argument": { "name": "device-class", "value": "nvi" } } }

← { "result": { "completion": {
      "values": ["nvidia_discrete", "nvidia_external"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - None of the 7 tools returns `structuredContent`, and none declares an `outputSchema` — the mirror image of servers that emit structured payloads without declaring them: here the payloads exist as structured values but are flattened before they leave.
  - Verified live: `sinfonia_info`, `sinfonia_codec_negotiate`, and `sinfonia_admission_decide` calls return a single text content block whose text is a JSON document; no `structuredContent` key is present.
- **In source:** the single result constructor `text_result()` (`src/bin/sinfonia/server.rs`) serialises the handler's `serde_json::Value` into a text block. Every handler already builds its full result as a `Value` — the structure exists one step before the flattening.
  - Failures are `isError` results carrying the same JSON-in-text shape (`contract_error` / `invalid_argument` / unknown-tool), with no structured content.
- **Recommendation:** set `structured_content` in that one constructor site and declare `outputSchema` per tool — one wrapper change covers all seven tools' emission; the declarations are per-tool.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — sinfonia_admission_decide** (the decision every caller ultimately wants as data; shape observed live and in `tool_admission_decide` — a two-variant verdict, so the schema is a union by `verdict`)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "verdict": { "enum": ["admitted", "denied"] }, "deviceIndex": { "type": "integer" }, "device": { "type": "object", "properties": { "class": { "type": "string" }, "name": { "type": "string" }, "capabilities": { "type": "object", "properties": { "cuda": { "type": "boolean" }, "hardwareEncode": { "type": "boolean" }, "vulkanRemoting": { "type": "boolean" } } } } }, "codec": { "type": ["string", "null"] }, "reason": { "enum": ["insufficient_headroom", "interactive_priority", "no_capable_device", "no_common_codec", "power_gated", "session_limit_reached"] } }, "required": ["verdict"] }
```

- **Candidate 2 — sinfonia_info** (the vocabulary-and-bounds document every session starts from; shape observed live)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "name": { "type": "string" }, "version": { "type": "string" }, "registryName": { "type": "string" }, "protocolEra": { "type": "string" }, "contract": { "type": "object", "properties": { "deviceClasses": { "type": "array", "items": { "type": "string" } }, "sessionClasses": { "type": "array", "items": { "type": "string" } }, "codecLadder": { "type": "array", "items": { "type": "string" } }, "bounds": { "type": "object" } } } }, "required": ["name", "version", "registryName", "contract"] }
```

- **Candidate 3 — sinfonia_device_validate / sinfonia_session_validate** (the validation receipts: `valid` plus the constructed value; shapes from `tool_device_validate` / `tool_session_validate`)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "valid": { "type": "boolean" }, "device": { "type": "object", "properties": { "class": { "type": "string" }, "name": { "type": "string" }, "capabilities": { "type": "object" } } } }, "required": ["valid"] }
```

- **Candidate 4 — sinfonia_codec_negotiate** (the smallest stable shape on the surface; observed live)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "negotiated": { "type": "boolean" }, "codec": { "type": ["string", "null"], "enum": ["av1", "hevc", "h264", null] } }, "required": ["negotiated", "codec"] }
```

- **The remaining reads** (sinfonia_device_classes, sinfonia_codec_ladder):
  - Single-envelope array shapes (`classes`, `ladder`) from `tool_device_classes` / `tool_codec_ladder` — follow the same pattern at lower urgency; declare once the shape is pinned.
- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a name (`device_name_too_long`, `frame_rate_out_of_range`, `device_count_out_of_range`, `invalid_argument`).
  - Forcing it into a schema would spend the schema budget where no client needs machine shape.
  - The `isError` flag already carries the machine-readable part, and the error's `kind`/`details` fields already carry the bound crossed for a caller that parses the text.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No `instructions`.**
  - The highest-leverage gap: every client session currently meets sinfonia as a bare tool list, and the two rules a caller most needs are exactly the non-obvious ones — the admission tool *decides about described state and allocates nothing*, and a denial is a successful verdict to accept, not an error to retry around.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **2. `outputSchema` declared on 0 of 7 tools and `structuredContent` returned by none.**
  - Every handler already builds its result as a structured `Value`; the single `text_result()` constructor flattens it to JSON-in-text, so clients must parse text to get data the server already had as data.
  - Fix: set `structured_content` at that one constructor site and declare per-tool schemas, admission and info first (§5). Declaration-plus-one-site work against an existing behaviour.
- **3. DIVERGENCE — the MCP face is not on `main`.**
  - `main` (`ea7d473`) is the 0.1.0 contract library only: no server binary, no `src/bin/sinfonia/`. The installed 0.2.0 surface exists only on `pax/sinfonia-mcp-20261208` (server commit `3d0f342`, registry commit `8de8dfb`), with `pax/sinfonia-ping-cure-20261208` on top of it, also unlanded.
  - A rebuild from `main` produces no MCP server at all — this is the sharpest divergence shape in the fleet (not a dropped feature but a dropped face).
  - This doc branch is based on `main` per the rollout's shape; landing the MCP branch is an Owner act, named here, not done by this doc.
  - Note the programme record's premise is corrected by the live evidence: a sinfonia MCP server of record *does* exist — installed, probed above, and carded — it is simply unlanded in this repo's `main`.
- **Everything else probed needs no work:**
  - The capability declarations (tools-only, honest)
  - All seven tools' annotations (one profile, exact for a stateless pure surface)
  - The absence of completions, prompts, and resources
  - The era guard's behaviour (legacy `initialize` refused at the front door with the typed `-32022`; live `ping` answered)
