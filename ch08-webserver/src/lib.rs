//! The heart of our web server: read one request, send one response.
//! Chapters 9 and 11 reuse this crate and only change WHO calls it.
use ch04_http::{Method, Request, parse};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};

// ANCHOR: read_head
/// Reads lines until the blank line that ends the request head.
/// Returns None if the client closed without sending anything.
pub fn read_head<R: BufRead>(
    reader: &mut R,
) -> io::Result<Option<String>> {
    const MAX_HEAD: usize = 8 * 1024; // refuse giant headers
    let mut head = String::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None); // connection closed
        }
        if line == "\r\n" || line == "\n" {
            return Ok(Some(head)); // blank line: the head is complete
        }
        head.push_str(&line);
        if head.len() > MAX_HEAD {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "request head too large",
            ));
        }
    }
}
// ANCHOR_END: read_head

// ANCHOR: response
/// A response we are about to send.
pub struct Response {
    pub status: u16,
    pub reason: &'static str,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(
        status: u16,
        content_type: &'static str,
        body: Vec<u8>,
    ) -> Self {
        let reason = match status {
            200 => "OK",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            502 => "Bad Gateway",
            _ => "Internal Server Error",
        };
        Response {
            status,
            reason,
            content_type,
            body,
        }
    }

    /// A short plain-text response, handy for errors.
    pub fn text(status: u16, message: &str) -> Self {
        let body = format!("{status} {message}\n").into_bytes();
        Response::new(status, "text/plain; charset=utf-8", body)
    }

    /// Writes the status line, the headers, a blank line, then the body.
    pub fn write_to<W: Write>(
        &self,
        out: &mut W,
        keep_alive: bool,
        send_body: bool,
    ) -> io::Result<()> {
        write!(out, "HTTP/1.1 {} {}\r\n", self.status, self.reason)?;
        write!(out, "Content-Type: {}\r\n", self.content_type)?;
        write!(out, "Content-Length: {}\r\n", self.body.len())?;
        let conn = if keep_alive { "keep-alive" } else { "close" };
        write!(out, "Connection: {conn}\r\n\r\n")?;
        if send_body {
            out.write_all(&self.body)?;
        }
        out.flush()
    }
}
// ANCHOR_END: response

// ANCHOR: safe_path
/// Turns a request path into a file path inside `root`.
/// Returns None for any path that tries to climb out of `root`.
pub fn safe_path(root: &Path, request_path: &str) -> Option<PathBuf> {
    // Ignore anything after `?` (the query string).
    let path = request_path.split('?').next().unwrap_or("");
    let mut full = root.to_path_buf();
    for part in path.split('/') {
        match part {
            "" | "." => continue,
            ".." => return None, // never walk upward
            p if p.contains('\\') || p.contains(':') => return None,
            p => full.push(p),
        }
    }
    if full.is_dir() {
        full.push("index.html");
    }
    Some(full)
}
// ANCHOR_END: safe_path

// ANCHOR: content_type
/// Picks a Content-Type from the file extension.
pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
// ANCHOR_END: content_type

// ANCHOR: respond
/// Decides what to answer. No sockets here, so it is easy to test.
pub fn respond(req: &Request, root: &Path) -> Response {
    if req.method == Method::Post {
        return Response::text(405, "this server only serves files");
    }
    let Some(path) = safe_path(root, &req.path) else {
        return Response::text(403, "that path is not allowed");
    };
    match fs::read(&path) {
        Ok(body) => Response::new(200, content_type(&path), body),
        Err(_) => Response::text(404, "no such file"),
    }
}
// ANCHOR_END: respond

// ANCHOR: handle_connection
/// Serves one connection: one request, one response, then goodbye.
pub fn handle_connection(
    stream: TcpStream,
    root: &Path,
) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;

    let Some(head) = read_head(&mut reader)? else {
        return Ok(()); // the client left without asking for anything
    };
    match parse(&head) {
        Ok(req) => {
            let res = respond(&req, root);
            println!("{:?} {} -> {}", req.method, req.path, res.status);
            res.write_to(&mut writer, false, req.method != Method::Head)
        }
        Err(e) => {
            let res = Response::text(400, &e.to_string());
            res.write_to(&mut writer, false, true)
        }
    }
}
// ANCHOR_END: handle_connection

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_ends_at_the_blank_line() {
        let raw = b"GET / HTTP/1.1\r\nHost: x\r\n\r\nBODY";
        let mut reader = &raw[..];
        let head = read_head(&mut reader).unwrap().unwrap();
        assert_eq!(head, "GET / HTTP/1.1\r\nHost: x\r\n");
        assert_eq!(reader, b"BODY"); // the body is still unread
    }

    #[test]
    fn closed_connection_gives_none() {
        let mut reader = &b""[..];
        assert!(read_head(&mut reader).unwrap().is_none());
    }

    #[test]
    fn paths_cannot_escape_the_root() {
        let root = Path::new("public");
        assert_eq!(
            safe_path(root, "/a/b.txt"),
            Some(PathBuf::from("public/a/b.txt"))
        );
        assert_eq!(safe_path(root, "/../secret.txt"), None);
        assert_eq!(safe_path(root, "/a/../../secret.txt"), None);
        assert_eq!(safe_path(root, "/C:/Windows/win.ini"), None);
        assert_eq!(safe_path(root, "/..\\secret.txt"), None);
    }

    #[test]
    fn response_has_the_right_shape() {
        let res = Response::text(404, "no such file");
        let mut out = Vec::new();
        res.write_to(&mut out, false, true).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(text.contains("Content-Length: 17\r\n"));
        assert!(text.ends_with("\r\n\r\n404 no such file\n"));
    }
}
// ANCHOR_END: tests
