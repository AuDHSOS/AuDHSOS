# net-https

HTTPS over a caller's transport: `audhsos-tls` carries requests that
`net-http` writes and responses that `net-http` decodes. The caller
supplies the transport through the trait `Transport` and receives each
response through the trait `Handler`. The crate opens no connection, reads
no clock, and allocates nothing; the caller owns every buffer.

`Session` carries requests one after another on one connection (RFC 9112,
section 9.3):

1. `Session::connect`: `Connection::new` writes the first flight; `poll`
   drives the handshake.
2. `Session::send`: seals one request; `recv` opens each record;
   `Decoder::feed` decodes the plaintext. A complete message or the peer's
   `close_notify` ends the response.
3. `Session::close`: sends `close_notify`.
4. `Session::into_buffers`: hands the buffers back for the next session,
   which `Connection::into_buffers` of `audhsos-tls` does for the TLS ones.

`exchange` is `connect`, one `send`, and `close`.

`Session::is_open` after a response:

- `true`: the message was complete by `Content-Length`, the last chunk or
  a bodiless status, `Head::persists` holds, and no byte followed it.
- `false`: anything else, every error included. `send` on a closed session
  answers `HttpsError::Closed` before it writes.

A `close_notify` or a record that arrived before `send` ends the session
before the request leaves. A peer that closed and whose `close_notify` has not
arrived yet makes `send` fail before any head reaches the handler; the
caller may then retry an idempotent request on a new session (RFC 9110,
section 9.2.2).

End of the transport before `close_notify`:

- Message complete by `Content-Length` or the last chunk: `Ok`, because
  `send` returns before it reads further (RFC 9112, section 9.8).
- Any other message, a body that ends at close included:
  `HttpsError::Closed`, because a receiver of a transport-level close
  cannot know that all data arrived (RFC 8446, section 6.1).

A handler refuses a response with `Refused`, which ends the session; a
caller bounds the response size this way.
