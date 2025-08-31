use futures::future::FutureExt;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use tcp_http::{App, Executor, Request, Response};

fn handle_connection(mut stream: TcpStream, app: Arc<App>) {
    let mut buffer = [0; 1024];
    if let Ok(size) = stream.read(&mut buffer) {
        let request_str = String::from_utf8_lossy(&buffer[..size]);
        let mut lines = request_str.lines();
        let first_line = lines.next().unwrap_or("");
        let mut parts = first_line.split_whitespace();
        let method = parts.next().unwrap_or("GET").to_string();
        let path = parts.next().unwrap_or("/").to_string();

        let body = lines
            .skip_while(|l| !l.is_empty())
            .skip(1)
            .collect::<Vec<_>>()
            .join("\n")
            .into_bytes();

        let req = Request { path, method, body };
        let resp = app.handle(req);

        let response = format!(
            "HTTP/1.1 {} OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{}",
            resp.status,
            resp.body.len(),
            resp.body
        );

        let _ = stream.write_all(response.as_bytes());
    }
}

fn main() {
    let mut ex = Executor::new();

    // App の準備
    let mut app = App::new();

    app.at("/", |_req: Request| {
        Box::pin(async move {
            Response {
                status: 200,
                body: json!({"message":"Hello, world!"}).to_string(),
            }
        })
    });

    // POST /echo
    app.at("/echo", |req: Request| {
        Box::pin(async move {
            let body_str = String::from_utf8(req.body).unwrap_or_default();
            Response {
                status: 200,
                body: json!({"echo": body_str}).to_string(),
            }
        })
    });

    let app = Arc::new(app);

    let listener = TcpListener::bind("127.0.0.1:3000").unwrap();
    println!("Listening on http://127.0.0.1:3000");

    let app_clone = app.clone();

    ex.spawn(async move {
        for stream in listener.incoming() {
            if let Ok(stream) = stream {
                let app_clone = app_clone.clone();
                std::thread::spawn(move || handle_connection(stream, app_clone));
            }
        }
    });

    ex.run();
}
