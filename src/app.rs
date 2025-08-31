use crate::types::{Request, Response};
use futures::future::BoxFuture;
use futures::future::FutureExt;
use std::collections::HashMap;

pub type HandlerFn = fn(Request) -> BoxFuture<'static, Response>;

pub struct App {
    routes: HashMap<String, HandlerFn>,
}

impl App {
    pub fn new() -> Self {
        App {
            routes: HashMap::new(),
        }
    }

    pub fn at(&mut self, path: &str, handler: HandlerFn) {
        self.routes.insert(path.to_string(), handler);
    }

    pub fn handle(&self, req: Request) -> Response {
        self.routes
            .get(&req.path)
            .map(|h| futures::executor::block_on(h(req)))
            .unwrap_or_else(|| Response {
                status: 404,
                body: "{\"error\":\"Not Found\"}".to_string(),
            })
    }
}
