# Rust API Client – Presentation Overview

## 🎯 Goal
Provide a concise, high‑level description of the Rust API client library for a slide deck. Focus on the main structs, functions, and how they interact during a typical GET or POST request. Include simple Mermaid flowcharts illustrating the request flow.

---

## 📦 Core Components
| Component | Purpose | Key Public API |
|-----------|---------|----------------|
| **`ApiClient`** | Holds configuration (base URL, default headers, timeout, session handling). | `new`, `with_base_url`, `get`, `post` |
| **`APIRequest`** | Represents a prepared HTTP request (method, path, query, body, headers). | `new`, `set_method`, `set_path`, `add_header`, `set_body` |
| **`APIResponse`** | Wrapper around the raw response; provides status, headers, and deserialized body. | `status`, `headers`, `json<T>()` |
| **`APIError`** | Unified error type covering network, timeout, serialization, and HTTP‑error cases. | Implements `std::error::Error` and `Display` |
| **`make_request`** (internal) | Low‑level helper that sends an `APIRequest` using `reqwest`, handles retries, and converts errors into `APIError`. | – |

---

## 🔄 Typical Usage Flow
1. **Create a client** – instantiate `ApiClient` and configure base URL, auth headers, etc.
2. **Call `get` / `post`** – convenience methods that accept a path and optional payload.
3. **Internally** the method builds an `APIRequest` and forwards it to `make_request`.
4. **`make_request`** performs the actual HTTP call, maps any `reqwest` errors to `APIError`, and wraps the response in `APIResponse`.
5. **Consume the response** – inspect status, read JSON, or handle errors.

---

## 📊 Mermaid Flowcharts
### GET/POST Request Flow
```mermaid
flowchart TD
    A["Create ApiClient"] --> B["Call client.get('/resource') or client.post('/resource', payload)"]
    B --> C["Build APIRequest (GET, path, headers) or (POST, path, body, headers)"]
    C --> D["Invoke make_request function"]
    D --> E{"Network call succeeds?"}
    E -->|Yes| F["Wrap reqwest::Response in APIResponse"]
    F --> G["Return Ok(APIResponse)"]
    E -->|No| H["Convert error to APIError"]
    H --> I["Return Err(APIError)"]
```

---

## ⚙️ Error Handling
All errors funnel through **`APIError`**, which distinguishes:
- **Transport errors** – connection, DNS, TLS failures.
- **Timeouts** – request exceeded the configured deadline.
- **HTTP errors** – non‑2xx status codes (exposes status and body).
- **Serialization errors** – JSON encode/decode problems.

Consumers can pattern‑match on `APIError` to implement retries, fallback logic, or user‑friendly messages.

---

## 🚀 Extensibility Highlights
- **Custom middleware** – wrap `make_request` to add logging, tracing, or request signing.
- **Additional HTTP verbs** – expose `put`, `delete`, etc., following the same internal pattern.
- **Sync façade** – a synchronous wrapper can be provided for simple scripts.

---

*Use the above bullet points and diagrams directly in your presentation slides.*
