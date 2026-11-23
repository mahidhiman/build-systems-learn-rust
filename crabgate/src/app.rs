//! What crabgate does with one connection.
use crate::config::{Config, Target};
use ch04_http::{Method, Request, parse};
use ch08_webserver::{content_type, read_head, safe_path};
use ch13_cache::SharedCache;
use std::fs;
use std::io::{self, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

// ANCHOR: app
/// A file kept in memory. The bytes sit behind an Arc, so handing a
/// copy to a worker costs one counter bump, not a megabyte of copying.
#[derive(Clone)]
pub struct CachedFile {
    content_type: &'static str,
    body: Arc<Vec<u8>>,
}

/// Everything the workers share. No field needs `mut`: the cache
/// locks itself, and the counters are atomics.
pub struct App {
    pub config: Config,
    pub cache: SharedCache<CachedFile>,
    pub next_backend: Vec<AtomicUsize>, // one turn counter per route
    pub requests: AtomicU64,
    pub shutting_down: AtomicBool,
}

impl App {
    pub fn new(config: Config) -> App {
        App {
            cache: SharedCache::new(config.cache_bytes, 16),
            next_backend: config
                .routes
                .iter()
                .map(|_| AtomicUsize::new(0))
                .collect(),
            requests: AtomicU64::new(0),
            shutting_down: AtomicBool::new(false),
            config,
        }
    }
}
// ANCHOR_END: app

// ANCHOR: reply
/// What we decided to send back.
enum Reply {
    /// A response we build ourselves.
    Ours {
        status: u16,
        content_type: &'static str,
        body: Arc<Vec<u8>>,
        note: &'static str, // for the access log: hit, miss, error
    },
    /// Bytes from a backend, passed along untouched.
    Relayed(Vec<u8>),
}

fn error(status: u16, message: &str) -> Reply {
    Reply::Ours {
        status,
        content_type: "text/plain; charset=utf-8",
        body: Arc::new(format!("{status} {message}\n").into_bytes()),
        note: "error",
    }
}
// ANCHOR_END: reply

// ANCHOR: static_file
/// Serves a file, from memory if we have it, from disk if we must.
fn static_file(app: &App, root: &Path, req: &Request) -> Reply {
    if req.method == Method::Post {
        return error(405, "files cannot be posted to");
    }
    let Some(path) = safe_path(root, &req.path) else {
        return error(403, "that path is not allowed");
    };
    let key = path.to_string_lossy();

    if let Some(file) = app.cache.get(&key) {
        return Reply::Ours {
            status: 200,
            content_type: file.content_type,
            body: file.body,
            note: "hit",
        };
    }
    match fs::read(&path) {
        Ok(bytes) => {
            let file = CachedFile {
                content_type: content_type(&path),
                body: Arc::new(bytes),
            };
            // The weight is the file size, so the cache budget is real
            // bytes. A file bigger than a shard is simply not cached.
            app.cache.put(&key, file.clone(), file.body.len());
            Reply::Ours {
                status: 200,
                content_type: file.content_type,
                body: file.body,
                note: "miss",
            }
        }
        Err(_) => error(404, "no such file"),
    }
}
// ANCHOR_END: static_file

// ANCHOR: proxy
/// Sends the request to one backend and returns its whole answer.
fn ask_backend(
    app: &App,
    server: &str,
    req: &Request,
    body: &[u8],
) -> io::Result<Vec<u8>> {
    let addr = server
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::other("bad backend address"))?;
    let mut upstream =
        TcpStream::connect_timeout(&addr, app.config.timeout)?;
    upstream.set_read_timeout(Some(app.config.timeout))?;
    upstream.set_write_timeout(Some(app.config.timeout))?;

    // Rebuild the request. We always ask the backend to close when
    // it is done, so "read to the end" gives us the full answer.
    let method = format!("{:?}", req.method).to_uppercase();
    write!(upstream, "{method} {} HTTP/1.1\r\n", req.path)?;
    for (name, value) in &req.headers {
        if !name.eq_ignore_ascii_case("Connection") {
            write!(upstream, "{name}: {value}\r\n")?;
        }
    }
    write!(upstream, "Connection: close\r\n\r\n")?;
    upstream.write_all(body)?;

    let mut answer = Vec::new();
    upstream.read_to_end(&mut answer)?;
    if answer.is_empty() {
        return Err(io::Error::other("backend sent nothing"));
    }
    Ok(answer)
}

/// Round robin: backends take turns. A dead one is skipped.
fn proxy(
    app: &App,
    route: usize,
    servers: &[String],
    req: &Request,
    body: &[u8],
) -> Reply {
    let turn = app.next_backend[route].fetch_add(1, Ordering::Relaxed);
    for attempt in 0..servers.len() {
        let server = &servers[(turn + attempt) % servers.len()];
        match ask_backend(app, server, req, body) {
            Ok(answer) => return Reply::Relayed(answer),
            Err(e) => eprintln!("backend {server} failed: {e}"),
        }
    }
    error(502, "no backend answered")
}
// ANCHOR_END: proxy

// ANCHOR: route
fn route(app: &App, req: &Request, body: &[u8]) -> Reply {
    match app.config.route_for(&req.path) {
        Some((i, r)) => match &r.target {
            Target::Static(root) => static_file(app, root, req),
            Target::Proxy(servers) => proxy(app, i, servers, req, body),
        },
        None => error(404, "no route matches"),
    }
}
// ANCHOR_END: route

// ANCHOR: connection
/// Serves one connection. With keep-alive, that can be many requests.
pub fn handle_connection(app: &App, stream: TcpStream) -> io::Result<()> {
    // A silent client may not hold a worker forever.
    stream.set_read_timeout(Some(app.config.timeout))?;
    stream.set_write_timeout(Some(app.config.timeout))?;
    let peer = stream.peer_addr()?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;

    loop {
        let Some(head) = read_head(&mut reader)? else {
            return Ok(()); // the client hung up between requests
        };
        let started = Instant::now();
        let req = match parse(&head) {
            Ok(req) => req,
            Err(e) => {
                let reply = error(400, &e.to_string());
                return send(&mut writer, reply, false, true).map(|_| ());
            }
        };

        // Read the body, if the client promised one.
        const MAX_BODY: usize = 1024 * 1024;
        let length = req.content_length();
        if length > MAX_BODY {
            let reply = error(400, "body too large");
            return send(&mut writer, reply, false, true).map(|_| ());
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body)?;

        let reply = route(app, &req, &body);
        // Relayed answers end with "Connection: close", so we must
        // close too. During shutdown we stop keeping connections open.
        let keep_alive = req.keep_alive()
            && matches!(reply, Reply::Ours { .. })
            && !app.shutting_down.load(Ordering::Relaxed);

        let (status, bytes, note) = send(
            &mut writer,
            reply,
            keep_alive,
            req.method != Method::Head,
        )?;
        app.requests.fetch_add(1, Ordering::Relaxed);
        println!(
            "{peer} {:?} {} -> {status} {bytes}b {note} {:.1?}",
            req.method,
            req.path,
            started.elapsed()
        );
        if !keep_alive {
            return Ok(());
        }
    }
}
// ANCHOR_END: connection

// ANCHOR: send
/// Writes a reply. Returns (status, body bytes, log note).
fn send<W: Write>(
    out: &mut W,
    reply: Reply,
    keep_alive: bool,
    with_body: bool,
) -> io::Result<(u16, usize, &'static str)> {
    match reply {
        Reply::Relayed(bytes) => {
            out.write_all(&bytes)?;
            out.flush()?;
            // The status code sits after "HTTP/1.1 " in the first line.
            let status =
                std::str::from_utf8(bytes.get(9..12).unwrap_or(b""))
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
            Ok((status, bytes.len(), "proxy"))
        }
        Reply::Ours {
            status,
            content_type,
            body,
            note,
        } => {
            let reason = match status {
                200 => "OK",
                400 => "Bad Request",
                403 => "Forbidden",
                404 => "Not Found",
                405 => "Method Not Allowed",
                _ => "Bad Gateway",
            };
            let conn = if keep_alive { "keep-alive" } else { "close" };
            // Build the whole head first: one write, one packet.
            let head = format!(
                "HTTP/1.1 {status} {reason}\r\n\
                 Content-Type: {content_type}\r\n\
                 Content-Length: {}\r\n\
                 Connection: {conn}\r\n\r\n",
                body.len()
            );
            out.write_all(head.as_bytes())?;
            if with_body {
                out.write_all(&body)?;
            }
            out.flush()?;
            Ok((status, body.len(), note))
        }
    }
}
// ANCHOR_END: send
