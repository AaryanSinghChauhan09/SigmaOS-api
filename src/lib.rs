#![forbid(unsafe_code)]
//! SigmaOS-api: API endpoint model.
//!
//! Real implementation: endpoints, requests, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    pub endpoint_id: String,
    pub method: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    EmptyEndpointName,
    DuplicateEndpoint(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyEndpointName => write!(f, "endpoint name must not be empty"),
            Self::DuplicateEndpoint(id) => write!(f, "duplicate endpoint {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ApiError {}

pub struct Api {
    pub name: String,
    endpoints: BTreeMap<String, Endpoint>,
    requests: BTreeMap<String, Request>,
}

impl Api {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            endpoints: BTreeMap::new(),
            requests: BTreeMap::new(),
        }
    }

    pub fn add_endpoint(&mut self, e: Endpoint) -> Result<(), ApiError> {
        if e.name.trim().is_empty() {
            return Err(ApiError::EmptyEndpointName);
        }
        let id = e.id.clone();
        if self.endpoints.contains_key(&id) {
            return Err(ApiError::DuplicateEndpoint(id.clone()));
        }
        self.endpoints.insert(id, e);
        Ok(())
    }

    pub fn endpoint_count(&self) -> usize {
        self.endpoints.len()
    }

    pub fn get_endpoint(&self, id: &str) -> Option<&Endpoint> {
        self.endpoints.get(id)
    }

    pub fn add_request(&mut self, r: Request) {
        self.requests.insert(r.id.clone(), r);
    }

    pub fn get_request(&self, id: &str) -> Option<&Request> {
        self.requests.get(id)
    }
    /// Iterate all endpoint entries in id-sorted order.
    pub fn endpoint_items(&self) -> impl Iterator<Item = &Endpoint> {
        self.endpoints.values()
    }
    /// Iterate all request entries in id-sorted order.
    pub fn request_items(&self) -> impl Iterator<Item = &Request> {
        self.requests.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.endpoints.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.path)].join("\t")
            ));
        }
        for e in self.requests.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.endpoint_id), flat(&e.method)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ApiError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ApiError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ApiError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_endpoint(Endpoint {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        path: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_request(Request {
                        id: v[0].to_string(),
                        endpoint_id: v[1].to_string(),
                        method: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Api::new("Api");
        assert_eq!(a.name, "Api");
        assert_eq!(a.endpoint_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Api::new("Api");
        let endpoint = Endpoint {
            id: "e1".into(),
            name: "users".into(),
            path: "/api/users".into(),
        };
        a.add_endpoint(endpoint).unwrap();
        assert_eq!(a.endpoint_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Api::new("Api");
        let endpoint = Endpoint {
            id: "x".into(),
            name: "".into(),
            path: "x".into(),
        };
        assert!(a.add_endpoint(endpoint).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Api::new("Api");
        let endpoint = Endpoint {
            id: "x".into(),
            name: "X".into(),
            path: "x".into(),
        };
        a.add_endpoint(endpoint).unwrap();
        let endpoint2 = Endpoint {
            id: "x".into(),
            name: "X".into(),
            path: "x".into(),
        };
        assert!(a.add_endpoint(endpoint2).is_err());
    }
}
