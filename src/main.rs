mod utils;

use std::{
    io::{Write}, net::{TcpListener, TcpStream}, time::Duration,
};

use crate::utils::http_request::HttpRequest;
use crate::utils::http_response::HttpResponse;
use crate::utils::parse_error::ParseError;
use crate::utils::status_code::StatusCode;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    println!("New connection from {}", stream.peer_addr()?);

    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;

    // Read the incoming HTTP request bytes from our connection socket buffer
    let http_request = HttpRequest::parse(&mut stream);
    println!("Parsed HTTP request: {:#?}", http_request);

    let response = match http_request {
        Ok(_) => HttpResponse::text(StatusCode::Ok, "OK"),
        Err(
            ParseError::InvalidStartLine
            | ParseError::InvalidHeader
            | ParseError::InvalidContentLength,
        ) => HttpResponse::text(StatusCode::BadRequest, "Bad Request"),
        Err(ParseError::InvalidMethod(_)) => {
            HttpResponse::text(StatusCode::MethodNotAllowed, "Method Not Allowed")
        }
        Err(ParseError::Io(e)) => return Err(e),
        Err(ParseError::EmptyRequest) => return Ok(()),
    };

    stream.write_all(&response.to_bytes())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn send_raw_request(raw: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let _ = handle_client(stream);
        });

        let mut client = TcpStream::connect(addr).unwrap();
        client.write_all(raw.as_bytes()).unwrap();

        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();

        server.join().unwrap();
        response
    }

    #[test]
    fn valid_request_returns_200_ok_with_headers_and_body() {
        let response = send_raw_request("GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");

        assert_eq!(
            response,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK"
        );
    }

    #[test]
    fn malformed_start_line_returns_400_bad_request() {
        let response = send_raw_request("INVALID\r\nHost: localhost\r\n\r\n");

        assert!(
            response.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "unexpected response: {response:?}"
        );
    }

    #[test]
    fn unsupported_http_version_returns_400_bad_request() {
        let response = send_raw_request("GET / HTTP/2.0\r\nHost: localhost\r\n\r\n");

        assert!(
            response.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "unexpected response: {response:?}"
        );
    }

    #[test]
    fn malformed_header_returns_400_bad_request() {
        let response = send_raw_request("GET / HTTP/1.1\r\nBadHeader\r\n\r\n");

        assert!(
            response.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "unexpected response: {response:?}"
        );
    }

    #[test]
    fn invalid_content_length_returns_400_bad_request() {
        let response = send_raw_request("POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: abc\r\n\r\n");

        assert!(
            response.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "unexpected response: {response:?}"
        );
    }

    #[test]
    fn unsupported_method_returns_405_method_not_allowed() {
        let response = send_raw_request("TRACE / HTTP/1.1\r\nHost: localhost\r\n\r\n");

        assert!(
            response.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
            "unexpected response: {response:?}"
        );
    }

    #[test]
    fn empty_connection_closes_cleanly_without_response() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            handle_client(stream)
        });

        let mut client = TcpStream::connect(addr).unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();

        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();

        let result = server.join().unwrap();
        assert_eq!(response, "");
        assert!(result.is_ok(), "unexpected error: {result:?}");
    }
}
