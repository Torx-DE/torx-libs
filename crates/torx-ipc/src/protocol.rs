//! Request and response types, JSON-encoded with the shared JSONC codec.

use torx_config::jsonc::Value;
use torx_layout::Rect;

/// One window as seen over IPC.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowInfoMsg {
    pub id: u64,
    pub app_id: String,
    pub title: String,
    pub workspace: u32,
    pub rect: Rect,
    pub focused: bool,
    pub minimized: bool,
    pub fullscreen: bool,
}

impl WindowInfoMsg {
    pub fn to_json(&self) -> Value {
        Value::Object(vec![
            ("id".into(), Value::Num(self.id as f64)),
            ("app_id".into(), Value::Str(self.app_id.clone())),
            ("title".into(), Value::Str(self.title.clone())),
            ("workspace".into(), Value::Num(self.workspace as f64)),
            (
                "rect".into(),
                Value::Object(vec![
                    ("x".into(), Value::Num(self.rect.x as f64)),
                    ("y".into(), Value::Num(self.rect.y as f64)),
                    ("w".into(), Value::Num(self.rect.w as f64)),
                    ("h".into(), Value::Num(self.rect.h as f64)),
                ]),
            ),
            ("focused".into(), Value::Bool(self.focused)),
            ("minimized".into(), Value::Bool(self.minimized)),
            ("fullscreen".into(), Value::Bool(self.fullscreen)),
        ])
    }

    pub fn from_json(v: &Value) -> Option<WindowInfoMsg> {
        let num = |k: &str| v.get(k).and_then(|x| x.as_f64()).map(|x| x as u64);
        let num_i = |k: &str| v.get(k).and_then(|x| x.as_i32());
        let rect = v.get("rect")?;
        let _ = num_i;
        Some(WindowInfoMsg {
            id: num("id")?,
            app_id: v.get("app_id")?.as_str()?.to_string(),
            title: v.get("title")?.as_str()?.to_string(),
            workspace: num("workspace")? as u32,
            rect: Rect::new(
                rect.get("x")?.as_i32()?,
                rect.get("y")?.as_i32()?,
                rect.get("w")?.as_u32()?,
                rect.get("h")?.as_u32()?,
            ),
            focused: v.get("focused").and_then(|b| b.as_bool()).unwrap_or(false),
            minimized: v.get("minimized").and_then(|b| b.as_bool()).unwrap_or(false),
            fullscreen: v.get("fullscreen").and_then(|b| b.as_bool()).unwrap_or(false),
        })
    }
}

/// A control request.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Ping,
    /// Current workflow mode.
    ModeGet,
    /// Switch workflow mode.
    ModeSet(String),
    /// List windows (all workspaces).
    ListWindows,
    FocusWindow(u64),
    CloseWindow(u64),
    MinimizeWindow(u64),
    /// Launch an app by desktop entry id or command.
    Launch(String),
    /// Open the system settings window.
    ShowSettings,
    SwitchSpace(u32),
    /// Reload config from disk (hot reload path).
    ConfigReload,
    /// Dump the effective config as JSONC.
    ConfigDump,
    Quit,
}

impl Request {
    pub fn to_json(&self) -> Value {
        let (op, arg): (&str, Value) = match self {
            Request::Ping => ("ping", Value::Null),
            Request::ModeGet => ("mode-get", Value::Null),
            Request::ModeSet(m) => ("mode-set", Value::Str(m.clone())),
            Request::ListWindows => ("list-windows", Value::Null),
            Request::FocusWindow(id) => ("focus-window", Value::Num(*id as f64)),
            Request::CloseWindow(id) => ("close-window", Value::Num(*id as f64)),
            Request::MinimizeWindow(id) => ("minimize-window", Value::Num(*id as f64)),
            Request::Launch(app) => ("launch", Value::Str(app.clone())),
            Request::ShowSettings => ("show-settings", Value::Null),
            Request::SwitchSpace(n) => ("switch-space", Value::Num(*n as f64)),
            Request::ConfigReload => ("config-reload", Value::Null),
            Request::ConfigDump => ("config-dump", Value::Null),
            Request::Quit => ("quit", Value::Null),
        };
        Value::Object(vec![("op".into(), Value::Str(op.into())), ("arg".into(), arg)])
    }

    pub fn from_json(v: &Value) -> Option<Request> {
        let op = v.get("op")?.as_str()?;
        let arg = v.get("arg").cloned().unwrap_or(Value::Null);
        Some(match op {
            "ping" => Request::Ping,
            "mode-get" => Request::ModeGet,
            "mode-set" => Request::ModeSet(arg.as_str()?.to_string()),
            "list-windows" => Request::ListWindows,
            "focus-window" => Request::FocusWindow(arg.as_f64()? as u64),
            "close-window" => Request::CloseWindow(arg.as_f64()? as u64),
            "minimize-window" => Request::MinimizeWindow(arg.as_f64()? as u64),
            "launch" => Request::Launch(arg.as_str()?.to_string()),
            "show-settings" => Request::ShowSettings,
            "switch-space" => Request::SwitchSpace(arg.as_f64()? as u32),
            "config-reload" => Request::ConfigReload,
            "config-dump" => Request::ConfigDump,
            "quit" => Request::Quit,
            _ => return None,
        })
    }
}

/// A control response.
#[derive(Debug, Clone, PartialEq)]
pub enum Response {
    Ok,
    Pong,
    Mode(String),
    Windows(Vec<WindowInfoMsg>),
    Config(String),
    Error(String),
}

impl Response {
    pub fn to_json(&self) -> Value {
        match self {
            Response::Ok => Value::Object(vec![("status".into(), Value::Str("ok".into()))]),
            Response::Pong => Value::Object(vec![("status".into(), Value::Str("pong".into()))]),
            Response::Mode(m) => Value::Object(vec![
                ("status".into(), Value::Str("ok".into())),
                ("mode".into(), Value::Str(m.clone())),
            ]),
            Response::Windows(wins) => Value::Object(vec![
                ("status".into(), Value::Str("ok".into())),
                (
                    "windows".into(),
                    Value::Array(wins.iter().map(|w| w.to_json()).collect()),
                ),
            ]),
            Response::Config(text) => Value::Object(vec![
                ("status".into(), Value::Str("ok".into())),
                ("config".into(), Value::Str(text.clone())),
            ]),
            Response::Error(e) => Value::Object(vec![
                ("status".into(), Value::Str("error".into())),
                ("message".into(), Value::Str(e.clone())),
            ]),
        }
    }

    pub fn from_json(v: &Value) -> Option<Response> {
        let status = v.get("status")?.as_str()?;
        // Payload-bearing statuses must be checked before the bare "ok".
        if let Some(mode) = v.get("mode").and_then(|m| m.as_str()) {
            return Some(Response::Mode(mode.to_string()));
        }
        if let Some(wins) = v.get("windows").and_then(|w| w.as_array()) {
            return Some(Response::Windows(
                wins.iter().filter_map(WindowInfoMsg::from_json).collect(),
            ));
        }
        if let Some(cfg) = v.get("config").and_then(|c| c.as_str()) {
            return Some(Response::Config(cfg.to_string()));
        }
        Some(match status {
            "ok" => Response::Ok,
            "pong" => Response::Pong,
            "error" => Response::Error(v.get("message")?.as_str()?.to_string()),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trip() {
        for req in [
            Request::Ping,
            Request::ModeGet,
            Request::ModeSet("dock".into()),
            Request::ListWindows,
            Request::FocusWindow(42),
            Request::Launch("foot".into()),
            Request::SwitchSpace(3),
            Request::Quit,
        ] {
            let json = req.to_json().to_jsonc();
            let v = torx_config::jsonc::parse(&json).unwrap();
            assert_eq!(Request::from_json(&v), Some(req));
        }
    }

    #[test]
    fn response_round_trip() {
        let resp = Response::Windows(vec![WindowInfoMsg {
            id: 1,
            app_id: "foot".into(),
            title: "Foot - ~".into(),
            workspace: 2,
            rect: Rect::new(10, 20, 300, 400),
            focused: true,
            minimized: false,
            fullscreen: false,
        }]);
        let json = resp.to_json().to_jsonc();
        let v = torx_config::jsonc::parse(&json).unwrap();
        assert_eq!(Response::from_json(&v), Some(resp));
    }

    #[test]
    fn unknown_ops_rejected() {
        let v = torx_config::jsonc::parse(r#"{"op": "hack", "arg": null}"#).unwrap();
        assert_eq!(Request::from_json(&v), None);
    }
}
