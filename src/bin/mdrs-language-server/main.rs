//! `mdrs-language-server`: the MDRS language server over standard input and output.
//!
//! The analysis is `mdrs::language`; this binary keeps the open documents, applies
//! incremental edits, and publishes diagnostics 150 ms after the last change.

use std::collections::HashMap;
use std::error::Error;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crossbeam_channel::RecvTimeoutError;
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, Response};
use mdrs::language::{self, Analysis, Position};
use serde_json::{Value, json};

/// Protocol and transport failures end the session.
type Outcome = Result<(), Box<dyn Error>>;

const NAME: &str = "mdrs-language-server";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEBOUNCE: Duration = Duration::from_millis(150);
const HELP: &str = "Usage: mdrs-language-server [--stdio]

Starts the MDRS language server. Editors usually pass --stdio.

Options:
  --stdio     Talk over standard input and output (the default)
  --version   Print the version
  --help      Print this help";

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    Print(&'static str),
    Fail(String),
    Serve,
}

fn command(args: &[String]) -> Command {
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        return Command::Print(HELP);
    }
    if args.iter().any(|arg| arg == "--version" || arg == "-v") {
        return Command::Print(VERSION);
    }
    match args.iter().find(|arg| *arg != "--stdio") {
        Some(arg) => Command::Fail(format!(
            "{NAME}: unsupported option '{arg}'; the server only talks over --stdio\n\n{HELP}"
        )),
        None => Command::Serve,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match command(&args) {
        Command::Print(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Command::Fail(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Command::Serve => {
            let (connection, threads) = Connection::stdio();
            let served = serve(&connection);
            drop(connection);
            // Join even after an error, so the writer flushes the responses already queued.
            let joined = threads.join();
            match served.and(joined.map_err(Into::into)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{NAME}: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn initialize_result() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": 2,
            "completionProvider": { "triggerCharacters": [":", "{", ".", " "] },
            "hoverProvider": true,
            "documentSymbolProvider": true,
            "foldingRangeProvider": true,
            "definitionProvider": true,
            "referencesProvider": true,
            "documentHighlightProvider": true,
        },
        "serverInfo": { "name": NAME, "version": VERSION },
    })
}

/// Runs the protocol on a connection until the client shuts it down or goes away.
fn serve(connection: &Connection) -> Outcome {
    let (id, _) = connection.initialize_start()?;
    connection.initialize_finish(id, initialize_result())?;
    Server::default().run(connection)
}

struct Document {
    text: String,
    version: Value,
    analysis: Option<Analysis>,
}

impl Document {
    fn analysis(&mut self) -> &Analysis {
        self.analysis
            .get_or_insert_with(|| language::analyze(&self.text))
    }
}

#[derive(Default)]
struct Server {
    documents: HashMap<String, Document>,
    pending: HashMap<String, Instant>,
}

fn uri_of(params: &Value) -> String {
    params["textDocument"]["uri"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn position_of(value: &Value) -> Position {
    let number = |key: &str| {
        value[key]
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .unwrap_or(0)
    };
    Position {
        line: number("line"),
        character: number("character"),
    }
}

/// The byte offset of an LSP position, clamped like `TextDocument.offsetAt`: lines end at
/// `\r\n`, `\r` or `\n`, and a column past the end of its line stops before the break.
fn offset_at(text: &str, position: Position) -> usize {
    let bytes = text.as_bytes();
    let mut start = 0;
    for _ in 0..position.line {
        match bytes[start..]
            .iter()
            .position(|&byte| byte == b'\n' || byte == b'\r')
        {
            Some(at) => {
                start += at + 1;
                if bytes[start - 1] == b'\r' && bytes.get(start) == Some(&b'\n') {
                    start += 1;
                }
            }
            None => return text.len(),
        }
    }
    let mut units = 0;
    let mut offset = start;
    for ch in text[start..].chars() {
        if units >= position.character as usize || ch == '\n' || ch == '\r' {
            break;
        }
        units += ch.len_utf16();
        offset += ch.len_utf8();
    }
    offset
}

fn send(connection: &Connection, message: impl Into<Message>) -> Outcome {
    Ok(connection.sender.send(message.into())?)
}

impl Server {
    fn run(mut self, connection: &Connection) -> Outcome {
        loop {
            let message = match self.pending.values().min().copied() {
                Some(deadline) => {
                    match connection
                        .receiver
                        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    {
                        Ok(message) => message,
                        Err(RecvTimeoutError::Timeout) => {
                            self.publish_due(connection)?;
                            continue;
                        }
                        Err(RecvTimeoutError::Disconnected) => return Ok(()),
                    }
                }
                None => match connection.receiver.recv() {
                    Ok(message) => message,
                    Err(_) => return Ok(()),
                },
            };
            match message {
                Message::Request(request) => {
                    if connection.handle_shutdown(&request)? {
                        return Ok(());
                    }
                    let response = self.respond(request);
                    send(connection, response)?;
                }
                Message::Notification(notification) if notification.method == "exit" => {
                    return Ok(());
                }
                Message::Notification(notification) => self.notify(connection, notification)?,
                Message::Response(_) => {}
            }
        }
    }

    fn publish(&mut self, connection: &Connection, uri: &str) -> Outcome {
        // Only open documents are published, so the lookup always finds one.
        self.documents.get_mut(uri).map_or(Ok(()), |document| {
            let version = document.version.clone();
            let diagnostics = &document.analysis().diagnostics;
            let params = json!({ "uri": uri, "version": version, "diagnostics": diagnostics });
            send(
                connection,
                Notification::new("textDocument/publishDiagnostics".to_owned(), params),
            )
        })
    }

    fn publish_due(&mut self, connection: &Connection) -> Outcome {
        let now = Instant::now();
        let due: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, deadline)| **deadline <= now)
            .map(|(uri, _)| uri.clone())
            .collect();
        for uri in due {
            self.pending.remove(&uri);
            self.publish(connection, &uri)?;
        }
        Ok(())
    }

    fn notify(&mut self, connection: &Connection, notification: Notification) -> Outcome {
        let params = notification.params;
        let uri = uri_of(&params);
        match notification.method.as_str() {
            "textDocument/didOpen" => {
                let document = &params["textDocument"];
                self.documents.insert(
                    uri.clone(),
                    Document {
                        text: document["text"].as_str().unwrap_or_default().to_owned(),
                        version: document["version"].clone(),
                        analysis: None,
                    },
                );
                self.publish(connection, &uri)
            }
            "textDocument/didChange" => {
                let Some(document) = self.documents.get_mut(&uri) else {
                    return Ok(());
                };
                for change in params["contentChanges"].as_array().into_iter().flatten() {
                    let text = change["text"].as_str().unwrap_or_default();
                    if change["range"].is_object() {
                        let start =
                            offset_at(&document.text, position_of(&change["range"]["start"]));
                        let end = offset_at(&document.text, position_of(&change["range"]["end"]));
                        document.text.replace_range(start..end.max(start), text);
                    } else {
                        document.text = text.to_owned();
                    }
                }
                document.version = params["textDocument"]["version"].clone();
                document.analysis = None;
                self.pending.insert(uri, Instant::now() + DEBOUNCE);
                Ok(())
            }
            "textDocument/didClose" => {
                self.documents.remove(&uri);
                self.pending.remove(&uri);
                let params = json!({ "uri": uri, "diagnostics": [] });
                send(
                    connection,
                    Notification::new("textDocument/publishDiagnostics".to_owned(), params),
                )
            }
            _ => Ok(()),
        }
    }

    fn respond(&mut self, request: Request) -> Response {
        let params = &request.params;
        let uri = uri_of(params);
        let position = position_of(&params["position"]);
        let method = request.method.as_str();
        let empty = match method {
            "textDocument/hover" | "textDocument/definition" => Value::Null,
            "textDocument/completion"
            | "textDocument/documentSymbol"
            | "textDocument/foldingRange"
            | "textDocument/references"
            | "textDocument/documentHighlight" => json!([]),
            _ => {
                return Response::new_err(
                    request.id,
                    ErrorCode::MethodNotFound as i32,
                    format!("{NAME} does not handle {method}"),
                );
            }
        };
        let Some(document) = self.documents.get_mut(&uri) else {
            return Response::new_ok(request.id, empty);
        };
        let analysis = document.analysis();
        let result = match method {
            "textDocument/completion" => json!(language::complete(analysis, position)),
            "textDocument/hover" => json!(language::hover(analysis, position)),
            "textDocument/documentSymbol" => json!(language::document_symbols(analysis)),
            "textDocument/foldingRange" => json!(language::folding_ranges(analysis)),
            "textDocument/definition" => json!(language::definition(analysis, &uri, position)),
            "textDocument/references" => {
                let include = params["context"]["includeDeclaration"]
                    .as_bool()
                    .unwrap_or(false);
                json!(language::references(analysis, &uri, position, include))
            }
            _ => {
                let ranges = language::document_highlights(analysis, position);
                json!(
                    ranges
                        .iter()
                        .map(|range| json!({ "range": range }))
                        .collect::<Vec<_>>()
                )
            }
        };
        Response::new_ok(request.id, result)
    }
}

#[cfg(test)]
mod tests;
