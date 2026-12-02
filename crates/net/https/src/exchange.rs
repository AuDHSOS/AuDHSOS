// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! HTTPS requests and their responses over one TLS connection.

use audhsos_tls::client::{self, Connection, Event};
use audhsos_tls::config::ClientConfig;
use audhsos_tls::record::MAX_PLAINTEXT;
use crypto_rng::Rng;
use net_http::{Decoder, Event as HttpEvent, Head, Request};
use net_wire::Writer;

use crate::error::HttpsError;

/// How many header fields of a response the decoder holds.
pub const MAX_FIELDS: usize = 64;

/// The byte stream an exchange runs over, usually a TCP connection.
pub trait Transport {
    /// Why the transport failed.
    type Error;

    /// Sends all of `bytes`.
    ///
    /// # Errors
    ///
    /// The transport's own.
    fn send(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;

    /// Receives bytes into `buffer` and returns how many. Zero is the end
    /// of the stream.
    ///
    /// # Errors
    ///
    /// The transport's own.
    fn recv(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error>;
}

/// A handler's refusal of a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// What receives the response.
pub trait Handler {
    /// Takes the head of the response.
    ///
    /// # Errors
    ///
    /// [`Refused`] ends the exchange.
    fn head(&mut self, head: &Head<'_>) -> Result<(), Refused>;

    /// Takes a piece of the body, in order.
    ///
    /// # Errors
    ///
    /// [`Refused`] ends the exchange.
    fn body(&mut self, piece: &[u8]) -> Result<(), Refused>;
}

/// The buffers of one connection, all owned by the caller.
pub struct Buffers<'a> {
    /// The buffers of the TLS connection.
    pub tls: client::Buffers<'a>,
    /// Where a request is written; at least the size of the largest request.
    pub request: &'a mut [u8],
    /// Where a record opens; at least [`MAX_PLAINTEXT`] bytes.
    pub plaintext: &'a mut [u8],
    /// Where a response head is assembled.
    pub head: &'a mut [u8],
    /// Where transport bytes arrive; at least one byte.
    pub receiving: &'a mut [u8],
    /// Where TLS bytes wait for the transport; at least one byte.
    pub sending: &'a mut [u8],
}

/// Sends `request` over `transport` on a new connection, hands the
/// response to `handler`, and closes the connection.
///
/// # Errors
///
/// [`HttpsError`] names the layer that failed. `handler` may have received
/// a head and part of a body before an error.
pub fn exchange<E>(
    config: &ClientConfig<'_>,
    rng: &mut dyn Rng,
    buffers: Buffers<'_>,
    transport: &mut dyn Transport<Error = E>,
    request: &Request<'_>,
    handler: &mut dyn Handler,
) -> Result<(), HttpsError<E>> {
    request
        .write(&mut Writer::new(&mut *buffers.request))
        .map_err(HttpsError::Http)?;
    let mut session = Session::connect(config, rng, buffers, transport)?;
    session.send(transport, request, handler)?;
    let _ = session.close(transport);
    Ok(())
}

/// One TLS connection that carries requests one after another (RFC 9112,
/// section 9.3).
pub struct Session<'a> {
    /// The TLS connection.
    connection: Connection<'a>,
    /// Where a request is written.
    request: &'a mut [u8],
    /// Where a record opens.
    plaintext: &'a mut [u8],
    /// Where a response head is assembled.
    head: &'a mut [u8],
    /// Transport bytes that arrived.
    inbox: Inbox<'a>,
    /// Where TLS bytes wait for the transport.
    sending: &'a mut [u8],
    /// Whether another request may follow.
    open: bool,
}

/// Transport bytes that arrived, and which of them the connection has not
/// taken.
struct Inbox<'a> {
    /// Where transport bytes arrive.
    bytes: &'a mut [u8],
    /// Start of the bytes the connection has not taken.
    start: usize,
    /// End of them.
    end: usize,
}

impl Inbox<'_> {
    /// Hands `connection` the bytes it has not taken, as many as fit.
    fn hand<E>(&mut self, connection: &mut Connection<'_>) -> Result<usize, HttpsError<E>> {
        let pending = self.bytes.get(self.start..self.end).unwrap_or(&[]);
        let taken = connection.read_tls(pending).map_err(HttpsError::Tls)?;
        self.start = self.start.saturating_add(taken);
        Ok(taken)
    }

    /// Makes more bytes reach `connection`: the rest of the inbox, or a
    /// read from `transport` once the inbox is empty.
    fn refill<E>(
        &mut self,
        connection: &mut Connection<'_>,
        transport: &mut dyn Transport<Error = E>,
    ) -> Result<(), HttpsError<E>> {
        if self.start < self.end {
            // `poll` and `recv` consumed every whole record, so the
            // connection takes the next bytes or no record fits.
            if self.hand(connection)? == 0 {
                return Err(HttpsError::BufferTooSmall);
            }
            return Ok(());
        }
        let received = transport.recv(self.bytes).map_err(HttpsError::Transport)?;
        if received == 0 {
            return Err(HttpsError::Closed);
        }
        self.start = 0;
        self.end = received;
        Ok(())
    }
}

impl<'a> Session<'a> {
    /// A connection after its handshake.
    ///
    /// # Errors
    ///
    /// [`HttpsError::BufferTooSmall`] for a buffer below its minimum,
    /// [`HttpsError::Closed`] for a transport that ends during the
    /// handshake, and what the transport or TLS reports.
    pub fn connect<E>(
        config: &'a ClientConfig<'a>,
        rng: &mut dyn Rng,
        buffers: Buffers<'a>,
        transport: &mut dyn Transport<Error = E>,
    ) -> Result<Session<'a>, HttpsError<E>> {
        let Buffers {
            tls,
            request,
            plaintext,
            head,
            receiving,
            sending,
        } = buffers;
        if plaintext.len() < MAX_PLAINTEXT || receiving.is_empty() || sending.is_empty() {
            return Err(HttpsError::BufferTooSmall);
        }
        let mut session = Session {
            connection: Connection::new(config, rng, tls).map_err(HttpsError::Tls)?,
            request,
            plaintext,
            head,
            inbox: Inbox {
                bytes: receiving,
                start: 0,
                end: 0,
            },
            sending,
            open: true,
        };
        loop {
            session.inbox.hand(&mut session.connection)?;
            match session.connection.poll().map_err(HttpsError::Tls)? {
                Event::WantsWrite => flush(&mut session.connection, transport, session.sending)?,
                Event::Handshaked => return Ok(session),
                Event::PeerClosed => return Err(HttpsError::Closed),
                Event::WantsRead => session.inbox.refill(&mut session.connection, transport)?,
            }
        }
    }

    /// Whether another request may follow: every response so far was
    /// complete by its own length and kept the connection (RFC 9112,
    /// section 9.3).
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Sends `request` and hands the response to `handler`.
    ///
    /// # Errors
    ///
    /// [`HttpsError::Closed`] when the session is not open or the peer
    /// closed before the response was complete, and what the transport,
    /// TLS or HTTP reports. Every error closes the session for further
    /// requests.
    pub fn send<E>(
        &mut self,
        transport: &mut dyn Transport<Error = E>,
        request: &Request<'_>,
        handler: &mut dyn Handler,
    ) -> Result<(), HttpsError<E>> {
        if !self.open {
            return Err(HttpsError::Closed);
        }
        self.open = false;
        // A `close_notify` or data that arrived after the last response ends
        // the session before the request leaves; `recv` reads both.
        self.inbox.hand(&mut self.connection)?;
        let early = self
            .connection
            .recv(self.plaintext)
            .map_err(HttpsError::Tls)?;
        if early != 0 || self.connection.poll().map_err(HttpsError::Tls)? == Event::PeerClosed {
            return Err(HttpsError::Closed);
        }
        let mut writer = Writer::new(self.request);
        request.write(&mut writer).map_err(HttpsError::Http)?;
        let outgoing = writer.finish();

        let mut decoder = Decoder::<MAX_FIELDS>::new(self.head, request.method);
        let mut sent = 0usize;
        loop {
            self.inbox.hand(&mut self.connection)?;

            if let Some(rest) = outgoing.get(sent..).filter(|rest| !rest.is_empty()) {
                let sealed = self.connection.send(rest).map_err(HttpsError::Tls)?;
                sent = sent.saturating_add(sealed);
                flush(&mut self.connection, transport, self.sending)?;
                continue;
            }
            let opened = self
                .connection
                .recv(self.plaintext)
                .map_err(HttpsError::Tls)?;
            if opened != 0 {
                let plaintext = self.plaintext.get(..opened).unwrap_or(&[]);
                let left = deliver(&mut decoder, plaintext, handler)?;
                if decoder.is_done() {
                    // Bytes past the response are a response to no request.
                    self.open = left == 0 && decoder.head().is_some_and(|head| head.persists());
                    return Ok(());
                }
                continue;
            }

            match self.connection.poll().map_err(HttpsError::Tls)? {
                Event::WantsWrite => flush(&mut self.connection, transport, self.sending)?,
                Event::PeerClosed => {
                    decoder.finish().map_err(HttpsError::Http)?;
                    return Ok(());
                }
                Event::WantsRead | Event::Handshaked => {
                    self.inbox.refill(&mut self.connection, transport)?;
                }
            }
        }
    }

    /// The buffers, for the next session.
    #[must_use]
    pub fn into_buffers(self) -> Buffers<'a> {
        Buffers {
            tls: self.connection.into_buffers(),
            request: self.request,
            plaintext: self.plaintext,
            head: self.head,
            receiving: self.inbox.bytes,
            sending: self.sending,
        }
    }

    /// Sends `close_notify`.
    ///
    /// # Errors
    ///
    /// What TLS or the transport reports.
    pub fn close<E>(
        mut self,
        transport: &mut dyn Transport<Error = E>,
    ) -> Result<(), HttpsError<E>> {
        self.connection.close().map_err(HttpsError::Tls)?;
        flush(&mut self.connection, transport, self.sending)
    }
}

/// Hands every byte the connection has written to the transport.
fn flush<E>(
    connection: &mut Connection<'_>,
    transport: &mut dyn Transport<Error = E>,
    sending: &mut [u8],
) -> Result<(), HttpsError<E>> {
    loop {
        let length = connection.write_tls(sending).map_err(HttpsError::Tls)?;
        if length == 0 {
            return Ok(());
        }
        transport
            .send(sending.get(..length).unwrap_or(&[]))
            .map_err(HttpsError::Transport)?;
    }
}

/// Decodes `plaintext`, hands what it holds to `handler`, and answers how
/// many bytes are left past the end of the message.
fn deliver<E>(
    decoder: &mut Decoder<'_, MAX_FIELDS>,
    plaintext: &[u8],
    handler: &mut dyn Handler,
) -> Result<usize, HttpsError<E>> {
    let mut rest = plaintext;
    loop {
        let (used, event) = decoder.feed(rest).map_err(HttpsError::Http)?;
        match event {
            HttpEvent::Head => {
                let head = decoder.head().ok_or(HttpsError::Closed)?;
                handler.head(&head).map_err(|Refused| HttpsError::Refused)?;
            }
            HttpEvent::Body(piece) => handler.body(piece).map_err(|Refused| HttpsError::Refused)?,
            HttpEvent::NeedMore | HttpEvent::Done => {}
        }
        rest = rest.get(used..).unwrap_or(&[]);
        if used == 0 {
            return Ok(rest.len());
        }
    }
}
