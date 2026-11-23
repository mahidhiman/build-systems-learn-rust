// An echo server that serves MANY clients on ONE thread.
// Run:  cargo run -p ch15-eventloop --bin event-echo
use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

// ANCHOR: client
/// Everything we must remember about one client between visits.
struct Client {
    stream: TcpStream,
    outbox: Vec<u8>, // bytes we still owe this client
}

/// What happened when we visited a client.
enum Visit {
    Idle,   // nothing to do right now
    Worked, // we moved some bytes
    Closed, // the client is gone
}
// ANCHOR_END: client

// ANCHOR: visit
/// Does as much as possible for one client WITHOUT waiting.
fn visit(client: &mut Client) -> Visit {
    let mut worked = false;
    let mut buf = [0u8; 1024];

    match client.stream.read(&mut buf) {
        Ok(0) => return Visit::Closed,
        Ok(n) => {
            client.outbox.extend_from_slice(&buf[..n]);
            worked = true;
        }
        // "WouldBlock" is not a failure. It means: nothing yet.
        Err(e) if e.kind() == ErrorKind::WouldBlock => {}
        Err(_) => return Visit::Closed,
    }

    if !client.outbox.is_empty() {
        match client.stream.write(&client.outbox) {
            Ok(n) => {
                client.outbox.drain(..n); // forget what was sent
                worked = true;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(_) => return Visit::Closed,
        }
    }
    if worked { Visit::Worked } else { Visit::Idle }
}
// ANCHOR_END: visit

// ANCHOR: main
fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7000")?;
    listener.set_nonblocking(true)?; // accept() will no longer wait
    println!("event-loop echo server on 127.0.0.1:7000");
    let mut clients: Vec<Client> = Vec::new();

    loop {
        let mut busy = false;

        // 1. Greet anyone who is waiting at the door.
        loop {
            match listener.accept() {
                Ok((stream, peer)) => {
                    stream.set_nonblocking(true)?;
                    println!(
                        "{peer} joined ({} online)",
                        clients.len() + 1
                    );
                    clients.push(Client {
                        stream,
                        outbox: Vec::new(),
                    });
                    busy = true;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }

        // 2. Walk around the room once. Keep only clients still here.
        clients.retain_mut(|client| match visit(client) {
            Visit::Idle => true,
            Visit::Worked => {
                busy = true;
                true
            }
            Visit::Closed => false,
        });

        // 3. A quiet room? Nap briefly instead of spinning the CPU.
        if !busy {
            thread::sleep(Duration::from_millis(1));
        }
    }
}
// ANCHOR_END: main
