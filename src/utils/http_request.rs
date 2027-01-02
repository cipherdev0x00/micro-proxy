use std::{io::BufRead, io::Read};

use super::http_method::HttpMethod;
use super::parse_error::ParseError;

#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn body_as_string(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.body)
    }

    pub fn parse(stream: &mut std::net::TcpStream) -> Result<HttpRequest, ParseError> {
        let mut reader = std::io::BufReader::new(stream);
        let mut line = String::new();

        let bytes_read = reader.read_line(&mut line)?;
        if bytes_read == 0 {
            return Err(ParseError::EmptyRequest);
        }

        let start_line_vec = line.split_whitespace().collect::<Vec<&str>>();

        if start_line_vec.len() != 3 {
            return Err(ParseError::InvalidStartLine)
        }
        
        if start_line_vec[2] != "HTTP/1.0" && start_line_vec[2] != "HTTP/1.1" {
            return Err(ParseError::InvalidStartLine)
        }

        let method = HttpMethod::from_str(start_line_vec[0])?;
        let path = start_line_vec[1].to_string();
        let version = start_line_vec[2].to_string();

        let mut headers: Vec<(String, String)> = Vec::new();

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line)?;

            //check if bytes_read is 0 the client closed the connection or if the line is empty (indicating the end of headers)
            if bytes_read == 0 || line.trim_end().is_empty() {
                break;
            }

            if let Some((key, value)) = line.trim_end().split_once(':') {
                headers.push((key.trim().to_ascii_lowercase(), value.trim().to_string()));
            } else {
                // Header malformed
                return Err(ParseError::InvalidHeader);
            }
        }

        let content_length = match headers.iter().find(|(k, _)| k == "content-length") {
            Some((_, value)) => value.parse::<usize>().map_err(|_| ParseError::InvalidContentLength)?,
            None => 0,
        };

        let mut body = vec![0u8; content_length];
        if content_length > 0 {
            reader.read_exact(&mut body)?;
        }

        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
        })
    }
}
