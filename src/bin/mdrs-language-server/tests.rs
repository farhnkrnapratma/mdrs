use std::thread;

use lsp_server::RequestId;

use super::*;

const URI: &str = "file:///doc.mdrs";

struct Client {
    connection: Connection,
    next: i32,
}

impl Client {
    fn start() -> (Self, thread::JoinHandle<bool>) {
        let (server, connection) = Connection::memory();
        let handle = thread::spawn(move || serve(&server).is_ok());
        let mut client = Self {
            connection,
            next: 0,
        };
        let result = client.request("initialize", json!({ "capabilities": {} }));
        assert_eq!(result, initialize_result());
        client.notify("initialized", json!({}));
        (client, handle)
    }

    fn notify(&self, method: &str, params: Value) {
        self.connection
            .sender
            .send(Notification::new(method.to_owned(), params).into())
            .expect("send");
    }

    fn send_request(&mut self, method: &str, params: Value) -> RequestId {
        self.next += 1;
        let id = RequestId::from(self.next);
        self.connection
            .sender
            .send(Request::new(id.clone(), method.to_owned(), params).into())
            .expect("send");
        id
    }

    fn response(&self, id: &RequestId) -> Response {
        loop {
            match self.connection.receiver.recv().expect("message") {
                Message::Response(response) if response.id == *id => return response,
                _ => {}
            }
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.send_request(method, params);
        self.response(&id).response_result.expect("result")
    }

    fn diagnostics(&self) -> Value {
        loop {
            match self.connection.receiver.recv().expect("message") {
                Message::Notification(notification)
                    if notification.method == "textDocument/publishDiagnostics" =>
                {
                    return notification.params;
                }
                _ => {}
            }
        }
    }
}

fn at(line: u32, character: u32) -> Value {
    json!({ "textDocument": { "uri": URI }, "position": { "line": line, "character": character } })
}

#[test]
fn reads_the_command_line() {
    assert_eq!(command(&[]), Command::Serve);
    assert_eq!(command(&["--stdio".to_owned()]), Command::Serve);
    assert_eq!(command(&["-h".to_owned()]), Command::Print(HELP));
    assert_eq!(command(&["--version".to_owned()]), Command::Print(VERSION));
    assert!(
        matches!(command(&["--node-ipc".to_owned()]), Command::Fail(message) if message.contains("'--node-ipc'"))
    );
}

#[test]
fn finds_offsets_like_text_document() {
    let text = "ab\r\ncd\re😀f\ng";
    let offset = |line, character| offset_at(text, Position { line, character });
    assert_eq!(offset(0, 1), 1);
    assert_eq!(offset(0, 9), 2);
    assert_eq!(offset(1, 1), 5);
    assert_eq!(offset(2, 3), 12);
    assert_eq!(offset(3, 0), 14);
    assert_eq!(offset(9, 0), text.len());
}

#[test]
fn serves_documents_over_the_protocol() {
    let (mut client, handle) = Client::start();
    let text = ":::define\nname: 'Ada'\n:::\n# Hi ${name}\n:::note\nbody\n:::\n";

    assert_eq!(client.request("textDocument/hover", at(0, 0)), Value::Null);
    assert_eq!(
        client.request("textDocument/completion", at(0, 0)),
        json!([])
    );

    client.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "mdrs", "version": 1, "text": text } }),
    );
    let published = client.diagnostics();
    assert_eq!(published["version"], 1);
    assert_eq!(published["diagnostics"], json!([]));

    let analysis = language::analyze(text);
    let position = Position {
        line: 3,
        character: 8,
    };
    assert_eq!(
        client.request("textDocument/hover", at(3, 8)),
        json!(language::hover(&analysis, position))
    );
    assert_eq!(
        client.request("textDocument/completion", at(4, 3)),
        json!(language::complete(
            &analysis,
            Position {
                line: 4,
                character: 3
            }
        ))
    );
    assert_eq!(
        client.request("textDocument/documentSymbol", at(0, 0)),
        json!(language::document_symbols(&analysis))
    );
    assert_eq!(
        client.request("textDocument/foldingRange", at(0, 0)),
        json!(language::folding_ranges(&analysis))
    );
    assert_eq!(
        client.request("textDocument/definition", at(3, 8)),
        json!(language::definition(&analysis, URI, position))
    );
    let mut references = at(3, 8);
    references["context"] = json!({ "includeDeclaration": true });
    assert_eq!(
        client.request("textDocument/references", references),
        json!(language::references(&analysis, URI, position, true))
    );
    let highlights = client.request("textDocument/documentHighlight", at(3, 8));
    assert_eq!(highlights.as_array().map(Vec::len), Some(2));
    assert!(highlights[0]["range"].is_object());

    let id = client.send_request("workspace/symbol", json!({}));
    let error = client.response(&id).response_result.expect_err("error");
    assert_eq!(error.code, ErrorCode::MethodNotFound as i32);

    // An incremental edit, then a full replacement; diagnostics follow the last version.
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": URI, "version": 2 },
            "contentChanges": [{ "range": { "start": { "line": 3, "character": 7 }, "end": { "line": 3, "character": 11 } }, "text": "nope" }],
        }),
    );
    client.notify(
        "textDocument/didChange",
        json!({ "textDocument": { "uri": "file:///other.mdrs", "version": 1 }, "contentChanges": [] }),
    );
    let published = client.diagnostics();
    assert_eq!(published["version"], 2);
    assert_eq!(
        published["diagnostics"][0]["message"],
        "'nope' is undefined"
    );
    client.notify(
        "textDocument/didChange",
        json!({ "textDocument": { "uri": URI, "version": 3 }, "contentChanges": [{ "text": ":::tabs\n:::" }] }),
    );
    let published = client.diagnostics();
    assert_eq!(published["version"], 3);
    assert_eq!(
        published["diagnostics"][0]["message"],
        ":::tabs requires at least one ::tab"
    );

    client.notify(
        "textDocument/didClose",
        json!({ "textDocument": { "uri": URI } }),
    );
    let published = client.diagnostics();
    assert_eq!(published, json!({ "uri": URI, "diagnostics": [] }));
    client.notify("$/cancelRequest", json!({ "id": 1 }));
    client
        .connection
        .sender
        .send(Response::new_ok(RequestId::from(99), json!(null)).into())
        .expect("send");

    client.request("shutdown", Value::Null);
    client.notify("exit", Value::Null);
    assert!(handle.join().expect("server thread"));
}

#[test]
fn stops_on_exit_or_when_the_client_goes_away() {
    let (client, handle) = Client::start();
    client.notify("exit", Value::Null);
    assert!(handle.join().expect("server thread"));

    let (client, handle) = Client::start();
    drop(client);
    assert!(handle.join().expect("server thread"));

    let (client, handle) = Client::start();
    client.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "version": 1, "text": "" } }),
    );
    client.diagnostics();
    client.notify(
        "textDocument/didChange",
        json!({ "textDocument": { "uri": URI, "version": 2 }, "contentChanges": [{ "text": "x" }] }),
    );
    drop(client);
    assert!(handle.join().expect("server thread"));
}

#[test]
fn reports_a_client_that_stops_listening() {
    let (client, handle) = Client::start();
    let Connection { sender, receiver } = client.connection;
    drop(receiver);
    sender
        .send(
            Notification::new(
                "textDocument/didOpen".to_owned(),
                json!({ "textDocument": { "uri": URI, "version": 1, "text": "" } }),
            )
            .into(),
        )
        .expect("send");
    assert!(!handle.join().expect("server thread"));

    let (mut client, handle) = Client::start();
    client.send_request("shutdown", Value::Null);
    drop(client);
    assert!(!handle.join().expect("server thread"));

    let (mut client, handle) = Client::start();
    client.send_request("textDocument/hover", at(0, 0));
    let Connection { sender, receiver } = client.connection;
    drop((sender, receiver));
    assert!(!handle.join().expect("server thread"));
}

#[test]
fn reports_a_broken_handshake() {
    let (server, client) = Connection::memory();
    drop(client);
    assert!(serve(&server).is_err());

    let (server, client) = Connection::memory();
    client
        .sender
        .send(Request::new(RequestId::from(1), "initialize".to_owned(), json!({})).into())
        .expect("send");
    client
        .sender
        .send(Notification::new("textDocument/didOpen".to_owned(), json!({})).into())
        .expect("send");
    assert!(serve(&server).is_err());
}
