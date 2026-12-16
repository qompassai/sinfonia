//! The rmcp server: the sinfonia contract core, exposed as tools.
//!
//! The contract crate is vocabulary plus pure functions — device
//! classes and their capabilities, the codec ladder and its
//! negotiation, validated session requests, and the deterministic
//! admission decision. This face invents no operations: each tool
//! is one contract surface at its natural grain.
//!
//! - Introspection: `sinfonia_info`, `sinfonia_device_classes`,
//!   `sinfonia_codec_ladder` read the contract's own constants and
//!   tables from the library, never from a copied list.
//! - Validation: `sinfonia_device_validate` and
//!   `sinfonia_session_validate` run the contract's validating
//!   constructors; a rejection is the contract's own typed
//!   [`ContractError`], rendered in the contract-error shape.
//! - Decision: `sinfonia_codec_negotiate` is `codec::select`;
//!   `sinfonia_admission_decide` is `admission::admit` — the same
//!   pure verdict every other sinfonia component reaches.
//!
//! JSON names are the contract vocabulary in snake_case
//! (`nvidia_discrete`, `av1`, `interactive`, `power_gated`); the
//! mapping is fixed and total over each enum.
//!
//! Dispatch contract: an unknown tool name returns `unknown tool`
//! as an `isError` result — an execution failure, never a protocol
//! error (fleet Rule 6). Bad arguments return a typed
//! `invalid_argument` error result; nothing here panics on
//! external data, mirroring the contract crate's own law.
//!
//! Modern era only: the era guard (see `guard`) owns the stdio
//! front door, and `supported_protocol_versions` pins this
//! handler to 2026-07-28.

use std::borrow::Cow;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    InitializeResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ServerCapabilities, Tool, ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{Value, json};

use sinfonia::admission::{self, Admission, DenyReason, HostState};
use sinfonia::codec::{self, Codec};
use sinfonia::device::{Capabilities, Device, DeviceClass};
use sinfonia::error::ContractError;
use sinfonia::session::{SessionClass, SessionRequest};

/// The registry name this server publishes under.
pub const REGISTRY_NAME: &str = "ai.qompass/sinfonia";

fn text_result(value: &Value, is_error: bool) -> CallToolResult {
    let content = vec![ContentBlock::text(value.to_string())];
    if is_error {
        CallToolResult::error(content)
    } else {
        CallToolResult::success(content)
    }
}

fn typed_error(code: &str, message: &str) -> CallToolResult {
    text_result(&json!({"error": {"code": code, "message": message}}), true)
}

fn invalid_argument(message: String) -> CallToolResult {
    typed_error("invalid_argument", &message)
}

/// Render the contract's own typed error: the variant kind in
/// snake_case, the `Display` message, and the numeric fields the
/// variant carries, so a client sees the exact bound it crossed.
fn contract_error(error: &ContractError) -> CallToolResult {
    let (kind, details): (&str, Value) = match error {
        ContractError::DeviceCountOutOfRange { actual, max } => (
            "device_count_out_of_range",
            json!({"actual": actual, "max": max}),
        ),
        ContractError::DeviceNameEmpty => ("device_name_empty", json!({})),
        ContractError::DeviceNameTooLong {
            actual_bytes,
            max_bytes,
        } => (
            "device_name_too_long",
            json!({"actualBytes": actual_bytes, "maxBytes": max_bytes}),
        ),
        ContractError::FrameDimensionOutOfRange {
            actual_px,
            min_px,
            max_px,
        } => (
            "frame_dimension_out_of_range",
            json!({"actualPx": actual_px, "minPx": min_px, "maxPx": max_px}),
        ),
        ContractError::FrameRateOutOfRange { actual, min, max } => (
            "frame_rate_out_of_range",
            json!({"actual": actual, "min": min, "max": max}),
        ),
    };
    text_result(
        &json!({"error": {
            "code": "contract_error",
            "kind": kind,
            "message": error.to_string(),
            "details": details,
        }}),
        true,
    )
}

// ----------------------------------------------------------------
// The contract vocabulary in JSON (snake_case, fixed and total).
// ----------------------------------------------------------------

const DEVICE_CLASS_NAMES: [&str; 5] = [
    "amd_discrete",
    "intel_integrated",
    "nvidia_discrete",
    "nvidia_external",
    "software",
];

const CODEC_NAMES: [&str; 3] = ["av1", "hevc", "h264"];

const SESSION_CLASS_NAMES: [&str; 3] = ["batch", "interactive", "preview"];

fn device_class_name(class: DeviceClass) -> &'static str {
    match class {
        DeviceClass::AmdDiscrete => "amd_discrete",
        DeviceClass::IntelIntegrated => "intel_integrated",
        DeviceClass::NvidiaDiscrete => "nvidia_discrete",
        DeviceClass::NvidiaExternal => "nvidia_external",
        DeviceClass::Software => "software",
    }
}

fn parse_device_class(raw: &str) -> Option<DeviceClass> {
    Some(match raw {
        "amd_discrete" => DeviceClass::AmdDiscrete,
        "intel_integrated" => DeviceClass::IntelIntegrated,
        "nvidia_discrete" => DeviceClass::NvidiaDiscrete,
        "nvidia_external" => DeviceClass::NvidiaExternal,
        "software" => DeviceClass::Software,
        _ => return None,
    })
}

fn all_device_classes() -> [DeviceClass; 5] {
    [
        DeviceClass::AmdDiscrete,
        DeviceClass::IntelIntegrated,
        DeviceClass::NvidiaDiscrete,
        DeviceClass::NvidiaExternal,
        DeviceClass::Software,
    ]
}

fn codec_name(codec: Codec) -> &'static str {
    match codec {
        Codec::Av1 => "av1",
        Codec::Hevc => "hevc",
        Codec::H264 => "h264",
    }
}

fn parse_codec(raw: &str) -> Option<Codec> {
    Some(match raw {
        "av1" => Codec::Av1,
        "hevc" => Codec::Hevc,
        "h264" => Codec::H264,
        _ => return None,
    })
}

fn session_class_name(class: SessionClass) -> &'static str {
    match class {
        SessionClass::Batch => "batch",
        SessionClass::Interactive => "interactive",
        SessionClass::Preview => "preview",
    }
}

fn parse_session_class(raw: &str) -> Option<SessionClass> {
    Some(match raw {
        "batch" => SessionClass::Batch,
        "interactive" => SessionClass::Interactive,
        "preview" => SessionClass::Preview,
        _ => return None,
    })
}

fn deny_reason_name(reason: DenyReason) -> &'static str {
    match reason {
        DenyReason::InsufficientHeadroom => "insufficient_headroom",
        DenyReason::InteractivePriority => "interactive_priority",
        DenyReason::NoCapableDevice => "no_capable_device",
        DenyReason::NoCommonCodec => "no_common_codec",
        DenyReason::PowerGated => "power_gated",
        DenyReason::SessionLimitReached => "session_limit_reached",
    }
}

fn capabilities_json(capabilities: Capabilities) -> Value {
    json!({
        "cuda": capabilities.cuda,
        "hardwareEncode": capabilities.hardware_encode,
        "vulkanRemoting": capabilities.vulkan_remoting,
    })
}

fn device_json(device: &Device) -> Value {
    json!({
        "class": device_class_name(device.class()),
        "name": device.name(),
        "capabilities": capabilities_json(device.capabilities()),
    })
}

// ----------------------------------------------------------------
// Argument reading: every failure is a typed `invalid_argument`,
// never a panic.
// ----------------------------------------------------------------

fn req_str<'a>(args: &'a Value, field: &str) -> Result<&'a str, CallToolResult> {
    args.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid_argument(format!("argument `{field}` must be a string")))
}

fn req_u32(args: &Value, field: &str) -> Result<u32, CallToolResult> {
    let raw = args
        .get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            invalid_argument(format!(
                "argument `{field}` must be a non-negative integer"
            ))
        })?;
    u32::try_from(raw).map_err(|_| {
        invalid_argument(format!("argument `{field}` is out of range: {raw}"))
    })
}

fn req_bool(args: &Value, field: &str) -> Result<bool, CallToolResult> {
    args.get(field)
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid_argument(format!("argument `{field}` must be a boolean")))
}

fn req_object<'a>(args: &'a Value, field: &str) -> Result<&'a Value, CallToolResult> {
    let value = args.get(field).ok_or_else(|| {
        invalid_argument(format!("argument `{field}` is required"))
    })?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(invalid_argument(format!(
            "argument `{field}` must be an object"
        )))
    }
}

fn parse_codec_list(args: &Value, field: &str) -> Result<Vec<Codec>, CallToolResult> {
    let list = args
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| {
            invalid_argument(format!(
                "argument `{field}` must be an array of codec names"
            ))
        })?;
    let mut codecs = Vec::with_capacity(list.len());
    for item in list {
        let raw = item.as_str().ok_or_else(|| {
            invalid_argument(format!(
                "argument `{field}` entries must be codec name strings"
            ))
        })?;
        codecs.push(parse_codec(raw).ok_or_else(|| {
            invalid_argument(format!(
                "unknown codec {raw:?}; expected one of {CODEC_NAMES:?}"
            ))
        })?);
    }
    Ok(codecs)
}

fn build_device(spec: &Value) -> Result<Device, CallToolResult> {
    let class_raw = req_str(spec, "class")?;
    let class = parse_device_class(class_raw).ok_or_else(|| {
        invalid_argument(format!(
            "unknown device class {class_raw:?}; expected one of {DEVICE_CLASS_NAMES:?}"
        ))
    })?;
    let name = req_str(spec, "name")?;
    Device::new(class, name).map_err(|e| contract_error(&e))
}

fn build_request(spec: &Value) -> Result<SessionRequest, CallToolResult> {
    let class_raw = req_str(spec, "class")?;
    let class = parse_session_class(class_raw).ok_or_else(|| {
        invalid_argument(format!(
            "unknown session class {class_raw:?}; expected one of {SESSION_CLASS_NAMES:?}"
        ))
    })?;
    let width = req_u32(spec, "frameWidthPx")?;
    let height = req_u32(spec, "frameHeightPx")?;
    let rate = req_u32(spec, "frameRate")?;
    let needs_cuda = req_bool(spec, "needsCuda")?;
    SessionRequest::new(class, width, height, rate, needs_cuda)
        .map_err(|e| contract_error(&e))
}

fn request_json(request: &SessionRequest) -> Value {
    json!({
        "class": session_class_name(request.class()),
        "frameWidthPx": request.frame_width_px(),
        "frameHeightPx": request.frame_height_px(),
        "frameRate": request.frame_rate(),
        "needsCuda": request.needs_cuda(),
        "heavy": request.class().is_heavy(),
        "needsFrameReturn": request.class().needs_frame_return(),
    })
}

// ----------------------------------------------------------------
// The tools themselves: one contract surface each.
// ----------------------------------------------------------------

fn tool_info(_args: &Value) -> CallToolResult {
    text_result(
        &json!({
            "name": "sinfonia",
            "version": env!("CARGO_PKG_VERSION"),
            "registryName": REGISTRY_NAME,
            "protocolEra": crate::guard::SUPPORTED_ERA,
            "contract": {
                "deviceClasses": DEVICE_CLASS_NAMES,
                "sessionClasses": SESSION_CLASS_NAMES,
                "codecLadder": CODEC_NAMES,
                "bounds": {
                    "deviceNameMaxBytes": sinfonia::device::DEVICE_NAME_MAX_BYTES,
                    "hostDeviceMax": sinfonia::device::HOST_DEVICE_MAX,
                    "frameDimensionMinPx": sinfonia::session::FRAME_DIMENSION_MIN_PX,
                    "frameWidthMaxPx": sinfonia::session::FRAME_WIDTH_MAX_PX,
                    "frameHeightMaxPx": sinfonia::session::FRAME_HEIGHT_MAX_PX,
                    "frameRateMin": sinfonia::session::FRAME_RATE_MIN,
                    "frameRateMax": sinfonia::session::FRAME_RATE_MAX,
                    "interactiveLatencyTargetMs":
                        sinfonia::session::INTERACTIVE_LATENCY_TARGET_MS,
                    "freeCpuThreadsMin": admission::FREE_CPU_THREADS_MIN,
                    "freeRamMinGib": admission::FREE_RAM_MIN_GIB,
                    "interactiveSessionMax": admission::INTERACTIVE_SESSION_MAX,
                },
            },
        }),
        false,
    )
}

fn tool_device_classes(_args: &Value) -> CallToolResult {
    let classes: Vec<Value> = all_device_classes()
        .into_iter()
        .map(|class| {
            json!({
                "class": device_class_name(class),
                "capabilities": capabilities_json(class.capabilities()),
            })
        })
        .collect();
    text_result(&json!({"classes": classes}), false)
}

fn tool_device_validate(args: &Value) -> CallToolResult {
    let device = match build_device(args) {
        Ok(device) => device,
        Err(result) => return result,
    };
    text_result(&json!({"valid": true, "device": device_json(&device)}), false)
}

fn tool_codec_ladder(_args: &Value) -> CallToolResult {
    let ladder: Vec<Value> = Codec::LADDER
        .into_iter()
        .map(|codec| {
            json!({
                "codec": codec_name(codec),
                "preferenceRank": codec.preference_rank(),
            })
        })
        .collect();
    text_result(&json!({"ladder": ladder}), false)
}

fn tool_codec_negotiate(args: &Value) -> CallToolResult {
    let host_codecs = match parse_codec_list(args, "hostCodecs") {
        Ok(codecs) => codecs,
        Err(result) => return result,
    };
    let client_codecs = match parse_codec_list(args, "clientCodecs") {
        Ok(codecs) => codecs,
        Err(result) => return result,
    };
    match codec::select(&host_codecs, &client_codecs) {
        Some(codec) => text_result(
            &json!({"negotiated": true, "codec": codec_name(codec)}),
            false,
        ),
        None => text_result(&json!({"negotiated": false, "codec": Value::Null}), false),
    }
}

fn tool_session_validate(args: &Value) -> CallToolResult {
    let request = match build_request(args) {
        Ok(request) => request,
        Err(result) => return result,
    };
    text_result(
        &json!({"valid": true, "request": request_json(&request)}),
        false,
    )
}

fn tool_admission_decide(args: &Value) -> CallToolResult {
    let host_spec = match req_object(args, "host") {
        Ok(spec) => spec,
        Err(result) => return result,
    };
    let device_specs = match host_spec.get("devices").and_then(Value::as_array) {
        Some(list) => list,
        None => {
            return invalid_argument(
                "argument `host.devices` must be an array of device objects".to_string(),
            );
        }
    };
    let mut devices = Vec::with_capacity(device_specs.len());
    for spec in device_specs {
        match build_device(spec) {
            Ok(device) => devices.push(device),
            Err(result) => return result,
        }
    }
    let host = match HostState::new(
        devices,
        match req_u32(host_spec, "activeInteractiveSessions") {
            Ok(v) => v,
            Err(result) => return result,
        },
        match req_u32(host_spec, "freeCpuThreads") {
            Ok(v) => v,
            Err(result) => return result,
        },
        match req_u32(host_spec, "freeRamGib") {
            Ok(v) => v,
            Err(result) => return result,
        },
        match req_bool(host_spec, "powerGated") {
            Ok(v) => v,
            Err(result) => return result,
        },
    ) {
        Ok(host) => host,
        Err(e) => return contract_error(&e),
    };
    let host_codecs = match parse_codec_list(args, "hostCodecs") {
        Ok(codecs) => codecs,
        Err(result) => return result,
    };
    let client_codecs = match parse_codec_list(args, "clientCodecs") {
        Ok(codecs) => codecs,
        Err(result) => return result,
    };
    let request_spec = match req_object(args, "request") {
        Ok(spec) => spec,
        Err(result) => return result,
    };
    let request = match build_request(request_spec) {
        Ok(request) => request,
        Err(result) => return result,
    };
    match admission::admit(&host, &host_codecs, &client_codecs, &request) {
        Admission::Admitted {
            device_index,
            codec,
        } => text_result(
            &json!({
                "verdict": "admitted",
                "deviceIndex": device_index,
                "device": device_json(&host.devices()[device_index]),
                "codec": codec.map(codec_name),
            }),
            false,
        ),
        Admission::Denied { reason } => text_result(
            &json!({"verdict": "denied", "reason": deny_reason_name(reason)}),
            false,
        ),
    }
}

// ----------------------------------------------------------------
// The declared surface.
// ----------------------------------------------------------------

fn read_ann() -> ToolAnnotations {
    ToolAnnotations::new()
        .read_only(true)
        .destructive(false)
        .idempotent(true)
        .open_world(false)
}

fn object_schema(properties: Value, required: &[&str]) -> serde_json::Map<String, Value> {
    let Value::Object(map) = json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    }) else {
        unreachable!("schema literal is an object");
    };
    map
}

fn codec_array_schema() -> Value {
    json!({
        "type": "array",
        "items": {"type": "string", "enum": CODEC_NAMES},
    })
}

fn device_object_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "class": {"type": "string", "enum": DEVICE_CLASS_NAMES},
            "name": {"type": "string"},
        },
        "required": ["class", "name"],
        "additionalProperties": false,
    })
}

fn request_object_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "class": {"type": "string", "enum": SESSION_CLASS_NAMES},
            "frameWidthPx": {"type": "integer", "minimum": 0},
            "frameHeightPx": {"type": "integer", "minimum": 0},
            "frameRate": {"type": "integer", "minimum": 0},
            "needsCuda": {"type": "boolean"},
        },
        "required": ["class", "frameWidthPx", "frameHeightPx", "frameRate", "needsCuda"],
        "additionalProperties": false,
    })
}

/// The declared tool surface, in dispatch order.
pub fn tool_definitions() -> Vec<Tool> {
    vec![
        Tool::new(
            "sinfonia_info",
            "Name, version, registry name, protocol era, and the contract's vocabulary and bounds (device/session classes, codec ladder, and every platform constant), read from the contract library itself.",
            object_schema(json!({}), &[]),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_device_classes",
            "Every device class the platform offers, with the capabilities each class carries by platform fact (device::DeviceClass::capabilities).",
            object_schema(json!({}), &[]),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_device_validate",
            "Validate one device description through the contract's Device::new constructor: on success the device with its class capabilities; on failure the contract's typed error (empty or over-long name).",
            object_schema(
                json!({
                    "class": {"type": "string", "enum": DEVICE_CLASS_NAMES},
                    "name": {"type": "string"},
                }),
                &["class", "name"],
            ),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_codec_ladder",
            "The frame-return codec ladder in preference order, with each codec's preference rank (codec::Codec::LADDER).",
            object_schema(json!({}), &[]),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_codec_negotiate",
            "Negotiate the frame-return codec between a host's encoder list and a client's decoder list (codec::select): the most preferred codec both sides hold, or negotiated=false when they share none.",
            object_schema(
                json!({
                    "hostCodecs": codec_array_schema(),
                    "clientCodecs": codec_array_schema(),
                }),
                &["hostCodecs", "clientCodecs"],
            ),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_session_validate",
            "Validate one session request through the contract's SessionRequest::new constructor (frame dimensions and rate against the platform bounds): on success the request with its class facts (heavy, needsFrameReturn); on failure the contract's typed error.",
            object_schema(
                json!({
                    "class": {"type": "string", "enum": SESSION_CLASS_NAMES},
                    "frameWidthPx": {"type": "integer", "minimum": 0},
                    "frameHeightPx": {"type": "integer", "minimum": 0},
                    "frameRate": {"type": "integer", "minimum": 0},
                    "needsCuda": {"type": "boolean"},
                }),
                &["class", "frameWidthPx", "frameHeightPx", "frameRate", "needsCuda"],
            ),
        )
        .with_annotations(read_ann()),
        Tool::new(
            "sinfonia_admission_decide",
            "The contract's admission decision (admission::admit), pure and deterministic: given a host state (devices, load, power gate), the host/client codec lists, and a session request, admit naming the chosen device and negotiated codec, or deny naming the rule that denied it. Host and request are themselves built through the contract's validating constructors first, so an out-of-contract input is a typed contract error, never a verdict.",
            object_schema(
                json!({
                    "host": {
                        "type": "object",
                        "properties": {
                            "devices": {"type": "array", "items": device_object_schema()},
                            "activeInteractiveSessions": {"type": "integer", "minimum": 0},
                            "freeCpuThreads": {"type": "integer", "minimum": 0},
                            "freeRamGib": {"type": "integer", "minimum": 0},
                            "powerGated": {"type": "boolean"},
                        },
                        "required": [
                            "devices",
                            "activeInteractiveSessions",
                            "freeCpuThreads",
                            "freeRamGib",
                            "powerGated",
                        ],
                        "additionalProperties": false,
                    },
                    "hostCodecs": codec_array_schema(),
                    "clientCodecs": codec_array_schema(),
                    "request": request_object_schema(),
                }),
                &["host", "hostCodecs", "clientCodecs", "request"],
            ),
        )
        .with_annotations(read_ann()),
    ]
}

/// The server state: none. Every tool is a pure function of its
/// arguments and the contract library, so the handler is a unit
/// struct and dispatch is synchronous.
pub struct SinfoniaServer;

impl SinfoniaServer {
    pub fn new() -> Self {
        SinfoniaServer
    }

    fn dispatch(&self, name: &str, args: &Value) -> CallToolResult {
        match name {
            "sinfonia_info" => tool_info(args),
            "sinfonia_device_classes" => tool_device_classes(args),
            "sinfonia_device_validate" => tool_device_validate(args),
            "sinfonia_codec_ladder" => tool_codec_ladder(args),
            "sinfonia_codec_negotiate" => tool_codec_negotiate(args),
            "sinfonia_session_validate" => tool_session_validate(args),
            "sinfonia_admission_decide" => tool_admission_decide(args),
            _ => text_result(&json!({"error": "unknown tool"}), true),
        }
    }
}

impl Default for SinfoniaServer {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerHandler for SinfoniaServer {
    fn get_info(&self) -> InitializeResult {
        let mut server_info = Implementation::default();
        server_info.name = "sinfonia".to_string();
        server_info.version = env!("CARGO_PKG_VERSION").to_string();
        let mut info = InitializeResult::default();
        info.protocol_version = ProtocolVersion::V_2026_07_28;
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info.server_info = server_info;
        info
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tool_definitions(),
            ..Default::default()
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        Ok(self.dispatch(&name, &arguments).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result_json(result: &CallToolResult) -> Value {
        let ContentBlock::Text(text) = &result.content[0] else {
            panic!("expected text content");
        };
        serde_json::from_str(&text.text).expect("result text is JSON")
    }

    fn call(name: &str, args: Value) -> (bool, Value) {
        let result = SinfoniaServer::new().dispatch(name, &args);
        (result.is_error.unwrap_or(false), result_json(&result))
    }

    fn host_json(devices: Value, power_gated: bool) -> Value {
        json!({
            "devices": devices,
            "activeInteractiveSessions": 0,
            "freeCpuThreads": 16,
            "freeRamGib": 64,
            "powerGated": power_gated,
        })
    }

    // ------------------------------------------------------------
    // Validation: the contract working as documented.
    // ------------------------------------------------------------

    #[test]
    fn surface_is_seven_tools_uniquely_named_and_prefixed() {
        let tools = tool_definitions();
        assert_eq!(tools.len(), 7);
        let mut names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 7);
        assert!(names.iter().all(|n| n.starts_with("sinfonia_")));
    }

    #[test]
    fn info_reports_the_contract_bounds_from_the_library() {
        let (is_error, body) = call("sinfonia_info", json!({}));
        assert!(!is_error);
        assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(body["registryName"], REGISTRY_NAME);
        assert_eq!(
            body["contract"]["bounds"]["hostDeviceMax"],
            sinfonia::device::HOST_DEVICE_MAX
        );
        assert_eq!(
            body["contract"]["bounds"]["frameRateMax"],
            sinfonia::session::FRAME_RATE_MAX
        );
        assert_eq!(
            body["contract"]["bounds"]["freeRamMinGib"],
            admission::FREE_RAM_MIN_GIB
        );
    }

    #[test]
    fn device_classes_match_the_library_capabilities() {
        let (is_error, body) = call("sinfonia_device_classes", json!({}));
        assert!(!is_error);
        let classes = body["classes"].as_array().expect("classes array");
        assert_eq!(classes.len(), 5);
        for (entry, class) in classes.iter().zip(all_device_classes()) {
            assert_eq!(entry["class"], device_class_name(class));
            assert_eq!(
                entry["capabilities"],
                capabilities_json(class.capabilities())
            );
        }
    }

    #[test]
    fn device_validate_accepts_a_named_nvidia() {
        let (is_error, body) = call(
            "sinfonia_device_validate",
            json!({"class": "nvidia_discrete", "name": "RTX A6000"}),
        );
        assert!(!is_error);
        assert_eq!(body["valid"], true);
        assert_eq!(body["device"]["capabilities"]["cuda"], true);
    }

    #[test]
    fn codec_negotiate_prefers_av1_then_hevc() {
        let (is_error, body) = call(
            "sinfonia_codec_negotiate",
            json!({"hostCodecs": ["h264", "hevc", "av1"], "clientCodecs": ["av1", "h264"]}),
        );
        assert!(!is_error);
        assert_eq!(body["codec"], "av1");
        let (_, body) = call(
            "sinfonia_codec_negotiate",
            json!({"hostCodecs": ["av1"], "clientCodecs": ["h264"]}),
        );
        assert_eq!(body["negotiated"], false);
        assert!(body["codec"].is_null());
    }

    #[test]
    fn session_validate_accepts_1080p60_and_reports_class_facts() {
        let (is_error, body) = call(
            "sinfonia_session_validate",
            json!({
                "class": "interactive",
                "frameWidthPx": 1920,
                "frameHeightPx": 1080,
                "frameRate": 60,
                "needsCuda": false,
            }),
        );
        assert!(!is_error);
        assert_eq!(body["valid"], true);
        assert_eq!(body["request"]["heavy"], true);
        assert_eq!(body["request"]["needsFrameReturn"], true);
    }

    #[test]
    fn admission_decide_admits_interactive_on_an_nvidia_host() {
        let (is_error, body) = call(
            "sinfonia_admission_decide",
            json!({
                "host": host_json(json!([{"class": "nvidia_discrete", "name": "RTX A6000"}]), false),
                "hostCodecs": ["hevc", "h264"],
                "clientCodecs": ["h264", "hevc"],
                "request": {
                    "class": "interactive",
                    "frameWidthPx": 1920,
                    "frameHeightPx": 1080,
                    "frameRate": 60,
                    "needsCuda": true,
                },
            }),
        );
        assert!(!is_error);
        assert_eq!(body["verdict"], "admitted");
        assert_eq!(body["deviceIndex"], 0);
        assert_eq!(body["device"]["name"], "RTX A6000");
        assert_eq!(body["codec"], "hevc");
    }

    #[test]
    fn admission_decide_denies_a_power_gated_host_by_rule_name() {
        let (is_error, body) = call(
            "sinfonia_admission_decide",
            json!({
                "host": host_json(json!([{"class": "nvidia_discrete", "name": "RTX A6000"}]), true),
                "hostCodecs": ["h264"],
                "clientCodecs": ["h264"],
                "request": {
                    "class": "preview",
                    "frameWidthPx": 1280,
                    "frameHeightPx": 720,
                    "frameRate": 30,
                    "needsCuda": false,
                },
            }),
        );
        assert!(!is_error);
        assert_eq!(body["verdict"], "denied");
        assert_eq!(body["reason"], "power_gated");
    }

    // ------------------------------------------------------------
    // Adversarial: hostile input is a typed refusal, never a panic
    // or a silent wrong answer.
    // ------------------------------------------------------------

    #[test]
    fn unknown_tool_is_an_error_result() {
        let (is_error, body) = call("sinfonia_nope", json!({}));
        assert!(is_error);
        assert_eq!(body["error"], "unknown tool");
    }

    #[test]
    fn device_validate_rejects_an_overlong_name_with_the_contract_error() {
        let (is_error, body) = call(
            "sinfonia_device_validate",
            json!({"class": "software", "name": "x".repeat(65)}),
        );
        assert!(is_error);
        assert_eq!(body["error"]["code"], "contract_error");
        assert_eq!(body["error"]["kind"], "device_name_too_long");
        assert_eq!(body["error"]["details"]["maxBytes"], 64);
    }

    #[test]
    fn device_validate_rejects_an_unknown_class() {
        let (is_error, body) = call(
            "sinfonia_device_validate",
            json!({"class": "quantum", "name": "QPU 0"}),
        );
        assert!(is_error);
        assert_eq!(body["error"]["code"], "invalid_argument");
    }

    #[test]
    fn session_validate_rejects_a_zero_frame_rate_with_the_contract_error() {
        let (is_error, body) = call(
            "sinfonia_session_validate",
            json!({
                "class": "interactive",
                "frameWidthPx": 1920,
                "frameHeightPx": 1080,
                "frameRate": 0,
                "needsCuda": false,
            }),
        );
        assert!(is_error);
        assert_eq!(body["error"]["code"], "contract_error");
        assert_eq!(body["error"]["kind"], "frame_rate_out_of_range");
    }

    #[test]
    fn admission_decide_rejects_seventeen_devices_with_the_contract_error() {
        let devices: Vec<Value> = (0..17)
            .map(|i| json!({"class": "software", "name": format!("sw-{i}")}))
            .collect();
        let (is_error, body) = call(
            "sinfonia_admission_decide",
            json!({
                "host": host_json(Value::Array(devices), false),
                "hostCodecs": ["h264"],
                "clientCodecs": ["h264"],
                "request": {
                    "class": "batch",
                    "frameWidthPx": 1920,
                    "frameHeightPx": 1080,
                    "frameRate": 60,
                    "needsCuda": false,
                },
            }),
        );
        assert!(is_error);
        assert_eq!(body["error"]["code"], "contract_error");
        assert_eq!(body["error"]["kind"], "device_count_out_of_range");
    }

    #[test]
    fn admission_decide_rejects_an_unknown_codec() {
        let (is_error, body) = call(
            "sinfonia_admission_decide",
            json!({
                "host": host_json(json!([{"class": "software", "name": "llvmpipe"}]), false),
                "hostCodecs": ["vp9"],
                "clientCodecs": ["h264"],
                "request": {
                    "class": "batch",
                    "frameWidthPx": 1920,
                    "frameHeightPx": 1080,
                    "frameRate": 60,
                    "needsCuda": false,
                },
            }),
        );
        assert!(is_error);
        assert_eq!(body["error"]["code"], "invalid_argument");
    }

    #[test]
    fn missing_arguments_are_invalid_argument_not_a_panic() {
        let (is_error, body) = call("sinfonia_device_validate", json!({}));
        assert!(is_error);
        assert_eq!(body["error"]["code"], "invalid_argument");
        let (is_error, body) = call("sinfonia_admission_decide", json!({}));
        assert!(is_error);
        assert_eq!(body["error"]["code"], "invalid_argument");
    }
}
