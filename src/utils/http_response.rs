use super::status_code::StatusCode;

pub struct HttpResponse {
    pub version: String,
    pub status_code: StatusCode,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn text(status_code: StatusCode, body: &str) -> Self {
        let body_bytes = body.as_bytes().to_vec();
        let headers = vec![
            ("Content-Type".to_string(), "text/plain".to_string()),
            ("Content-Length".to_string(), body_bytes.len().to_string()),
            ("Connection".to_string(), "close".to_string()),
        ];

        Self {
            version: "HTTP/1.1".to_string(),
            status_code,
            headers,
            body: body_bytes,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = Vec::new();
        let status_line = format!(
            "{} {} {}\r\n",
            self.version,
            self.status_code as u16,
            self.status_code.as_str()
        );
        response.extend_from_slice(status_line.as_bytes());

        for (key, value) in &self.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            response.extend_from_slice(header_line.as_bytes());
        }

        response.extend_from_slice(b"\r\n");
        response.extend_from_slice(&self.body);

        response
    }
}