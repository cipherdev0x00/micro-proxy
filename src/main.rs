use std::{io::{Read, Write}, net::{TcpListener, TcpStream}};

fn handle_client(mut stream: TcpStream) {
    //send a simple HTTP response
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nHello, World!";
    let mut request_buffer = [0; 1024];
    let request = stream.read(&mut request_buffer).unwrap();
    println!("Received request: {}", String::from_utf8_lossy(&request_buffer[..request]));
    stream.write_all(response.as_bytes()).unwrap();
}

fn main() -> std::io::Result<()> {

    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("Listening on {}", listener.local_addr()?);

    // Accept incoming connections in a loop
    for stream in listener.incoming() {
        handle_client(stream?);
    }
    Ok(())
}
