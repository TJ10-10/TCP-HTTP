use std::collections::HashMap;

pub struct Request {
    pub path: String,
    pub method: String,
    pub body: Vec<u8>,
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

pub type Json = HashMap<String, String>;
