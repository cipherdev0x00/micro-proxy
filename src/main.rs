mod utils;

use std::{
    io::{Write}, net::{TcpListener, TcpStream}, time::Duration,
};

use crate::utils::http_request::HttpRequest;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    println!("New connection from {}", stream.peer_addr()?);

    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;

    // Read the incoming HTTP request bytes from our connection socket buffer
    let http_request = HttpRequest::parse(&mut stream);
    println!("Parsed HTTP request: {:#?}", http_request);

    let response_body = "Hello, World!";
    let response = format!(
        // HTTP anatomy: Starline, headers, CRLF, body
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        response_body.len(),
        response_body
    );

    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("Listening on {}", listener.local_addr()?);

    // Accept incoming connections in a loop
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let error = handle_client(stream);
                if let Err(e) = error {
                    eprintln!("Error handling client: {}", e);
                }
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
    Ok(())
}
