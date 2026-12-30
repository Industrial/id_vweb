# GitHub - example/tinyhttp: A tiny HTTP server for tests

A tiny HTTP/1.1 server for tests: start it, point your client at it, assert on what it saw. No async runtime, no dependencies beyond `std`.

## Install

```
cargo add --dev tinyhttp
```

## Use

```
let server = tinyhttp::Server::start([("/health", 200, "ok")]);
let body = ureq::get(&server.url("/health")).call()?.into_string()?;
assert_eq!(body, "ok");
assert_eq!(server.requests().len(), 1);
```

## Features

- Canned responses by path, or a closure per request
- Every request kept: method, path, headers, body
- Optional TLS with a self-signed certificate (`--features tls`)

## License

MIT or Apache-2.0, at your option.
