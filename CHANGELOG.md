# Changelog

## Unreleased

* Added transparent WebSocket proxy support (detects `Upgrade: websocket` requests and splices bidirectional I/O streams using `hyper::upgrade` and `tokio::io::copy_bidirectional`).
* Changed default behavior to strip the `Origin` header from incoming requests to prevent target server origin/CORS checks.
* Changed default behavior to omit the `Via: 1.1 simprox` header and explicitly set the `Host` header to the target host (previously required the `--no-via` flag).

## 0.7.0

* Added `--debug-headers` CLI argument (and `DEBUG_HEADERS` environment variable) to display incoming request, outgoing request, and response headers in the logs for easier debugging.
* Added `--no-via` CLI argument (and `NO_VIA` environment variable) to suppress adding the `Via: 1.1 simprox` header to forwarded requests, and to explicitly set the `Host` header to the target host and port instead of preserving the original client `Host` header.

## 0.6.0

* Added `--req-header` (`-H`) and `--resp-header` CLI arguments to allow adding, overriding, or removing HTTP headers on requests and responses (use `NAME:` or just `NAME` to remove a header).
* Added `--strip-prefix` CLI argument to remove a specific path prefix from incoming requests before forwarding them to the target host.
* Refactored internal configuration handling to use `Arc<Config>` for cleaner and more efficient state sharing in the async proxy handler.

## 0.5.0

* update all dependencies, rust edition 2024
* replace warp/openssl with hyper and rustls (no system SSL library needed anymore)
* reuse connections to the proxy target
* send the target's `Host` header instead of the proxy's
* add `--skip-cors` to answer CORS preflight requests in simprox
* fix the macOS release binary name (`simprox-macos-arm64`)

## 0.4.0

* update dependencies

Breaking change: `--listen-host` was renamed to `--listen`

## 0.3.0

* fix clippy warnings
* update to rust `1.52`

## 0.2.0

* Improve `Dockerfile` to reduce image size

## 0.1.0

Initial release
