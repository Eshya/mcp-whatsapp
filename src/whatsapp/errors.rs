use std::error::Error as StdError;
use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(json::JsonError),
    Protobuf(protobuf::ProtobufError),
    Bincode(bincode::Error),
    Ring(ring::error::Unspecified),
    Base64(base64::DecodeError),
    Url(url::ParseError),
    Ws(ws::Error),
    Custom(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Error::Io(ref err) => write!(f, "IO error: {}", err),
            Error::Json(ref err) => write!(f, "JSON error: {}", err),
            Error::Protobuf(ref err) => write!(f, "Protobuf error: {}", err),
            Error::Bincode(ref err) => write!(f, "Bincode error: {}", err),
            Error::Ring(ref err) => write!(f, "Ring error: {:?}", err),
            Error::Base64(ref err) => write!(f, "Base64 error: {}", err),
            Error::Url(ref err) => write!(f, "URL error: {}", err),
            Error::Ws(ref err) => write!(f, "WebSocket error: {}", err),
            Error::Custom(ref err) => write!(f, "Custom error: {}", err),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match *self {
            Error::Io(ref err) => Some(err),
            Error::Json(ref err) => Some(err),
            Error::Protobuf(ref err) => Some(err),
            Error::Bincode(ref err) => Some(err),
            Error::Ring(ref err) => Some(err),
            Error::Base64(ref err) => Some(err),
            Error::Url(ref err) => Some(err),
            Error::Ws(ref err) => Some(err),
            Error::Custom(_) => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Error {
        Error::Io(err)
    }
}

impl From<json::JsonError> for Error {
    fn from(err: json::JsonError) -> Error {
        Error::Json(err)
    }
}

impl From<protobuf::ProtobufError> for Error {
    fn from(err: protobuf::ProtobufError) -> Error {
        Error::Protobuf(err)
    }
}

impl From<bincode::Error> for Error {
    fn from(err: bincode::Error) -> Error {
        Error::Bincode(err)
    }
}

impl From<ring::error::Unspecified> for Error {
    fn from(err: ring::error::Unspecified) -> Error {
        Error::Ring(err)
    }
}

impl From<base64::DecodeError> for Error {
    fn from(err: base64::DecodeError) -> Error {
        Error::Base64(err)
    }
}

impl From<url::ParseError> for Error {
    fn from(err: url::ParseError) -> Error {
        Error::Url(err)
    }
}

impl From<ws::Error> for Error {
    fn from(err: ws::Error) -> Error {
        Error::Ws(err)
    }
}

impl From<String> for Error {
    fn from(err: String) -> Error {
        Error::Custom(err)
    }
}

impl From<&str> for Error {
    fn from(err: &str) -> Error {
        Error::Custom(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
