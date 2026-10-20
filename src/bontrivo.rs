// BONTRIVO Desk: fixed client configuration and view-only enforcement.
//
// The upstream custom client mechanism (custom.txt) needs a config signed by
// RustDesk's key, so the settings are compiled in instead. Everything here is
// enforced on the sharing side: a peer may only receive the screen.

use base::message_proto::{login_request, message, misc, LoginRequest, Message};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const APP_NAME: &str = "BONTRIVODesk";
pub const DISPLAY_NAME: &str = "BONTRIVO Desk";
const PERMANENT_PASSWORD: &str = "billstedt";

const OVERRIDE_SETTINGS: &[(&str, &str)] = &[
    ("access-mode", "view"),
    ("enable-keyboard", "N"),
    ("enable-clipboard", "N"),
    ("enable-file-transfer", "N"),
    ("enable-camera", "N"),
    ("enable-terminal", "N"),
    ("enable-remote-printer", "N"),
    ("enable-audio", "N"),
    ("enable-tunnel", "N"),
    ("enable-remote-restart", "N"),
    ("enable-record-session", "N"),
    ("enable-block-input", "N"),
    ("enable-privacy-mode", "N"),
    ("allow-remote-config-modification", "N"),
    ("enable-lan-discovery", "N"),
    ("approve-mode", "password"),
    ("verification-method", "use-permanent-password"),
    ("enable-check-update", "N"),
    ("allow-auto-update", "N"),
    ("disable-group-panel", "Y"),
    ("disable-discovery-panel", "Y"),
    ("allow-remote-cm-modification", "N"),
    ("view-only", "Y"),
    ("disable-audio", "Y"),
    ("disable-clipboard", "Y"),
    ("show-remote-cursor", "Y"),
    ("remove-preset-password-warning", "Y"),
    ("disable-change-permanent-password", "Y"),
    ("hide-security-settings", "Y"),
    ("hide-network-settings", "Y"),
    ("hide-server-settings", "Y"),
    ("hide-proxy-settings", "Y"),
    ("hide-websocket-settings", "Y"),
    ("hide-remote-printer-settings", "Y"),
    ("hide-help-cards", "Y"),
    ("hide-powered-by-me", "Y"),
    ("one-way-clipboard-redirection", "Y"),
    ("one-way-file-transfer", "Y"),
    ("allow-deep-link-password", "N"),
    ("allow-deep-link-server-settings", "N"),
    ("enable-perm-change-in-accept-window", "N"),
    ("theme", "light"),
];

pub fn client_config() -> HashMap<String, Value> {
    let overrides: Map<String, Value> = OVERRIDE_SETTINGS
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    HashMap::from([
        ("app-name".to_owned(), json!(APP_NAME)),
        ("password".to_owned(), json!(PERMANENT_PASSWORD)),
        ("disable-account".to_owned(), json!("Y")),
        ("disable-ab".to_owned(), json!("Y")),
        ("override-settings".to_owned(), Value::Object(overrides)),
    ])
}

/// Only plain screen sessions may log in; file transfer, camera, terminal and
/// tunnels are refused regardless of any other setting.
pub fn is_login_allowed(lr: &LoginRequest) -> bool {
    !matches!(
        lr.union,
        Some(login_request::Union::FileTransfer(_))
            | Some(login_request::Union::ViewCamera(_))
            | Some(login_request::Union::Terminal(_))
            | Some(login_request::Union::PortForward(_))
    )
}

/// Messages from an authorized peer that would control the machine or open a
/// side channel (chat, voice call, clipboard, files) are dropped.
pub fn is_incoming_message_allowed(msg: &Message) -> bool {
    match &msg.union {
        Some(message::Union::MouseEvent(_))
        | Some(message::Union::PointerDeviceEvent(_))
        | Some(message::Union::KeyEvent(_))
        | Some(message::Union::Clipboard(_))
        | Some(message::Union::MultiClipboards(_))
        | Some(message::Union::Cliprdr(_))
        | Some(message::Union::FileAction(_))
        | Some(message::Union::FileResponse(_))
        | Some(message::Union::AudioFrame(_))
        | Some(message::Union::VoiceCallRequest(_))
        | Some(message::Union::VoiceCallResponse(_))
        | Some(message::Union::PortForwardChannel(_))
        | Some(message::Union::TerminalAction(_)) => false,
        Some(message::Union::Misc(m)) => !matches!(
            m.union,
            Some(misc::Union::ChatMessage(_))
                | Some(misc::Union::RestartRemoteDevice(_))
                | Some(misc::Union::ElevationRequest(_))
                | Some(misc::Union::TogglePrivacyMode(_))
                | Some(misc::Union::SwitchSidesRequest(_))
                | Some(misc::Union::ChangeResolution(_))
                | Some(misc::Union::ChangeDisplayResolution(_))
                | Some(misc::Union::ToggleVirtualDisplay(_))
                | Some(misc::Union::PluginRequest(_))
        ),
        _ => true,
    }
}
