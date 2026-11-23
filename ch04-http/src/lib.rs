//! A small, strict HTTP/1.1 request parser.
//! We will reuse this crate in every server we build.
use std::fmt;

// ANCHOR: method
/// The request methods our servers understand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
}

impl Method {
    fn parse(word: &str) -> Result<Method, ParseError> {
        match word {
            "GET" => Ok(Method::Get),
            "HEAD" => Ok(Method::Head),
            "POST" => Ok(Method::Post),
            other => Err(ParseError::UnknownMethod(other.to_string())),
        }
    }
}
// ANCHOR_END: method

// ANCHOR: error
/// Everything that can go wrong while reading a request.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    BadRequestLine,
    UnknownMethod(String),
    BadVersion(String),
    BadHeader(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "the request is empty"),
            ParseError::BadRequestLine => {
                write!(f, "the first line must be: METHOD PATH VERSION")
            }
            ParseError::UnknownMethod(m) => {
                write!(f, "unknown method {m}")
            }
            ParseError::BadVersion(v) => {
                write!(f, "unsupported version {v}")
            }
            ParseError::BadHeader(h) => write!(f, "bad header line: {h}"),
        }
    }
}

impl std::error::Error for ParseError {}
// ANCHOR_END: error

// ANCHOR: request
/// One parsed request. It owns its text, so it can outlive the buffer
/// it was read from.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: Vec<(String, String)>,
}

impl Request {
    /// Looks up a header. Header names ignore upper and lower case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The body length the client promised, or 0 if it gave none.
    pub fn content_length(&self) -> usize {
        self.header("Content-Length")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    /// Does the client want us to keep the connection open?
    pub fn keep_alive(&self) -> bool {
        match self.header("Connection") {
            Some(v) => !v.eq_ignore_ascii_case("close"),
            None => true, // HTTP/1.1 keeps connections open by default
        }
    }
}
// ANCHOR_END: request

// ANCHOR: parse
/// Parses the head of a request: the request line and the headers.
/// `head` must not include the blank line that ends the headers.
pub fn parse(head: &str) -> Result<Request, ParseError> {
    let mut lines = head.split("\r\n");

    let first = lines.next().filter(|l| !l.is_empty());
    let first = first.ok_or(ParseError::Empty)?;

    let mut words = first.split(' ');
    let (Some(method), Some(path), Some(version), None) =
        (words.next(), words.next(), words.next(), words.next())
    else {
        return Err(ParseError::BadRequestLine);
    };

    let method = Method::parse(method)?;
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(ParseError::BadVersion(version.to_string()));
    }
    if !path.starts_with('/') {
        return Err(ParseError::BadRequestLine);
    }

    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| ParseError::BadHeader(line.to_string()))?;
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }

    Ok(Request {
        method,
        path: path.to_string(),
        headers,
    })
}
// ANCHOR_END: parse

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_normal_request() {
        let req = parse("GET /cats.html HTTP/1.1\r\nHost: localhost\r\n")
            .unwrap();
        assert_eq!(req.method, Method::Get);
        assert_eq!(req.path, "/cats.html");
        assert_eq!(req.header("host"), Some("localhost"));
        assert!(req.keep_alive());
    }

    #[test]
    fn reports_what_went_wrong() {
        assert_eq!(parse(""), Err(ParseError::Empty));
        assert_eq!(parse("GET /"), Err(ParseError::BadRequestLine));
        assert_eq!(
            parse("DANCE / HTTP/1.1"),
            Err(ParseError::UnknownMethod("DANCE".into()))
        );
        assert_eq!(
            parse("GET / HTTP/9"),
            Err(ParseError::BadVersion("HTTP/9".into()))
        );
        assert_eq!(
            parse("GET / HTTP/1.1\r\nno colon here"),
            Err(ParseError::BadHeader("no colon here".into()))
        );
    }

    #[test]
    fn reads_length_and_connection() {
        let req = parse(
            "POST /f HTTP/1.1\r\nContent-Length: 12\r\nConnection: close",
        )
        .unwrap();
        assert_eq!(req.content_length(), 12);
        assert!(!req.keep_alive());
    }
}
// ANCHOR_END: tests
