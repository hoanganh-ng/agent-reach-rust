mod notice;

use std::env;
use std::fmt::Write as _;
use std::io::{self, Write};

use encoding_rs::Encoding;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::ser::{Formatter, Serializer};

#[derive(Deserialize)]
struct CatalogChannel {
    name: String,
    description: String,
    level: String,
    browser_login: bool,
    actions: Vec<CatalogAction>,
}

#[derive(Deserialize)]
struct CatalogAction {
    name: String,
    help: String,
    params: Vec<Param>,
    backends: Vec<String>,
    public_web: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Param {
    name: String,
    help: String,
    required: bool,
    #[serde(rename = "type")]
    kind: String,
    default: Value,
}

#[derive(Serialize)]
struct Channel {
    name: String,
    description: String,
    level: String,
    login: Option<Login>,
    actions: Vec<Action>,
}

#[derive(Serialize)]
struct Login {
    via: &'static str,
    logged_in: Option<bool>,
    command: String,
}

#[derive(Serialize)]
struct Action {
    name: String,
    help: String,
    usage: String,
    params: Vec<Param>,
    backends: Vec<String>,
    public_web: Vec<String>,
}

#[derive(Serialize)]
struct Catalog {
    schema_version: u8,
    ok: bool,
    commands: Commands,
    channels: Vec<Channel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    meta: Option<Meta>,
}

#[derive(Serialize)]
struct Commands {
    read: &'static str,
    action: &'static str,
}

#[derive(Serialize)]
struct Meta {
    update: notice::Update,
}

impl From<CatalogChannel> for Channel {
    fn from(channel: CatalogChannel) -> Self {
        let login = channel.browser_login.then(|| Login {
            via: "browser",
            logged_in: None,
            command: format!("agent-reach login {}", channel.name),
        });
        let actions = channel
            .actions
            .into_iter()
            .map(|action| {
                let mut usage = format!("agent-reach {} {}", channel.name, action.name);
                for param in &action.params {
                    if param.required {
                        write!(usage, " <{}>", param.name).ok();
                    } else {
                        write!(usage, " [--{} {}]", param.name, param.name.to_uppercase()).ok();
                    }
                }
                Action {
                    name: action.name,
                    help: action.help,
                    usage,
                    params: action.params,
                    backends: action.backends,
                    public_web: action.public_web,
                }
            })
            .collect();
        Self {
            name: channel.name,
            description: channel.description,
            level: channel.level,
            login,
            actions,
        }
    }
}

struct PythonJson;

impl Formatter for PythonJson {
    fn begin_array_value<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()> {
        if !first {
            writer.write_all(b", ")?;
        }
        Ok(())
    }

    fn begin_object_key<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()> {
        self.begin_array_value(writer, first)
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        writer.write_all(b": ")
    }
}

fn ascii_json(json: &str) -> String {
    let mut escaped = String::with_capacity(json.len());
    for character in json.chars() {
        if character.is_ascii() {
            escaped.push(character);
        } else {
            for unit in character.encode_utf16(&mut [0; 2]) {
                write!(escaped, "\\u{unit:04x}").ok();
            }
        }
    }
    escaped
}

pub fn print() -> io::Result<()> {
    let catalog: Vec<CatalogChannel> = serde_json::from_str(include_str!("catalog.json"))?;
    let response = Catalog {
        schema_version: 1,
        ok: true,
        commands: Commands {
            read: "agent-reach read <url>  (picks the channel from the URL)",
            action: "agent-reach <channel> <action> [args] [--timeout SECONDS]",
        },
        channels: catalog.into_iter().map(Channel::from).collect(),
        meta: notice::cached_update().map(|update| Meta { update }),
    };
    let mut bytes = Vec::new();
    response.serialize(&mut Serializer::with_formatter(&mut bytes, PythonJson))?;
    bytes.push(b'\n');
    let mut stdout = io::stdout().lock();
    let encoding = env::var("PYTHONIOENCODING").unwrap_or_default();
    let encoding = encoding.split(':').next().unwrap_or_default();
    if (cfg!(windows) && env::var_os("PYTEST_CURRENT_TEST").is_none()) || encoding.is_empty() {
        return stdout.write_all(&bytes);
    }
    let json = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    if let Some(encoding) = Encoding::for_label(encoding.as_bytes()) {
        let (encoded, _, unmappable) = encoding.encode(json);
        if !unmappable {
            return stdout.write_all(&encoded);
        }
    }
    stdout.write_all(ascii_json(json).as_bytes())
}
