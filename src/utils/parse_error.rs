use std::io;

#[derive(Debug)]
pub enum ParseError {
    /// Errores de red / socket (timeout, conexión rota, etc.)
    Io(io::Error),
    /// El cliente se conectó y cerró sin enviar datos
    EmptyRequest,
    /// La primera línea no tiene 3 partes o la versión no es HTTP/1.x
    InvalidStartLine,
    /// Método HTTP desconocido (ej. "FOOBAR")
    InvalidMethod(String),
    /// Una línea de header no contiene ':'
    InvalidHeader,
    /// Content-Length no es un número válido
    InvalidContentLength,
}

/// Este `From` permite usar `?` directamente sobre `read_line` y `read_exact`
/// dentro de `HttpRequest::parse`, convirtiendo `io::Error` en `ParseError::Io` automáticamente.
impl From<io::Error> for ParseError {
    fn from(err: io::Error) -> Self {
        ParseError::Io(err)
    }
}