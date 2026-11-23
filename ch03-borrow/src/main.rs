// Chapter 3: borrowing, slices, and lifetimes.
// The project: split an HTTP request line without copying a single byte.

// ANCHOR: len
/// Borrows a String just to look at it.
fn letters(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}
// ANCHOR_END: len

// ANCHOR: mut_borrow
/// Borrows a String with permission to change it.
fn add_crlf(s: &mut String) {
    s.push_str("\r\n");
}
// ANCHOR_END: mut_borrow

// ANCHOR: first_word
/// Returns the first word of `s`. The result is a view INTO `s`.
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}
// ANCHOR_END: first_word

// ANCHOR: request_line
/// The three parts of a request line such as `GET /cats.html HTTP/1.1`.
/// Every field is a slice that points back into the original text.
#[derive(Debug, PartialEq)]
struct RequestLine<'a> {
    method: &'a str,
    path: &'a str,
    version: &'a str,
}

fn parse_request_line(line: &str) -> Option<RequestLine<'_>> {
    let mut parts = line.split(' ');
    let method = parts.next()?;
    let path = parts.next()?;
    let version = parts.next()?;
    if parts.next().is_some() || method.is_empty() {
        return None; // too many parts, or nothing at all
    }
    Some(RequestLine {
        method,
        path,
        version,
    })
}
// ANCHOR_END: request_line

// ANCHOR: main
fn main() {
    let mut line = String::from("GET /cats.html HTTP/1.1");
    println!("letters: {}", letters(&line));

    let req = parse_request_line(&line).expect("a valid request line");
    println!("{req:?}");

    // Proof that nothing was copied: `path` starts 4 bytes into `line`.
    let offset = req.path.as_ptr() as usize - line.as_ptr() as usize;
    println!("path starts {offset} bytes into the line");
    println!("first word: {}", first_word(&line));

    // `req` is not used after this point, so the borrow has ended
    // and we may change the line.
    add_crlf(&mut line);
    println!("{line:?}");
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_three_parts() {
        let r = parse_request_line("GET / HTTP/1.1").unwrap();
        assert_eq!(
            (r.method, r.path, r.version),
            ("GET", "/", "HTTP/1.1")
        );
    }

    #[test]
    fn rejects_bad_lines() {
        assert_eq!(parse_request_line("GET /"), None);
        assert_eq!(parse_request_line("GET / HTTP/1.1 extra"), None);
        assert_eq!(parse_request_line(""), None);
    }

    #[test]
    fn first_word_works() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
    }
}
