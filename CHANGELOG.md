# Changelog

All notable changes to this project are documented in this file. The format
follows Keep a Changelog; the project follows Semantic Versioning.

## [Unreleased]

### Added

- `crypto-ec`: `ecdsa::PrivateKey`, ECDSA signing as product surface over
  P-256 with SHA-256 (`p256::PrivateKey`) and P-384 with SHA-384
  (`p384::PrivateKey`): FIPS 186-5, section 6.4.1 with the nonce of RFC
  6979, on the complete formulas and masked field operations of the P-384
  key exchange. Each signature is verified before it is returned; a refused
  one is wiped, and so is the stack of the computation
  (`crypto_ct::wipe_stack`), also after `p384::ecdh` and `x25519`. A
  secret field element is a `SecretElement`, which has no variable-time
  operation. The variable-time `sign` and
  `public_key` of both curves are gone; `test-signing` adds `sign_digest`
  alone. The range check of `p384::ecdh` is the masked one of the signer.
  `crypto-hash` compresses a buffered block without copying it and wipes
  the message schedule and the inner digest of HMAC. `check-layering`
  refuses a test feature in a product manifest. `audhsos-x509`:
  `encode_signature` writes the DER `ECDSA-Sig-Value`. `docs/nist/` holds
  FIPS 186-5 (D-200).

- `net-https`: `Session` carries requests one after another on one TLS
  connection: `connect`, `send`, `close`; `exchange` is the three for one
  request. `Session::into_buffers` and `Connection::into_buffers` of
  `audhsos-tls` hand the buffers back for the next connection. `Session::is_open` holds after a response complete by its own
  length that persists, with no byte after it. `net-http`: `Head::persists`
  (RFC 9112, section 9.3). Tests run up to three requests on one session
  against the test server of `audhsos-tls`.

- `net-https`: `exchange` runs one HTTPS request over a caller's `Transport`
  and hands the response to a `Handler`; `audhsos-tls` carries it, `net-http`
  writes and decodes it. End of the transport before `close_notify` is
  `HttpsError::Closed` unless the message is complete. Tests run it against
  the test server of `audhsos-tls`, down to one-byte reads (D-198).

- `crypto-rsa`: `PrivateKey` and `PrivateKey::sign_pkcs1`, RSASSA-PKCS1-v1_5
  signing as product surface on the constant-time `pow_secret` ladder. Each
  signature is verified before it is returned; a refused one is wiped. Tests
  cover a 1032-bit key, whose 129 bytes are narrower than the 136 the ladder
  writes (D-197).

- SMP on up to sixteen xAPIC processors: serial AP startup, private descriptor
  tables and timers, fixed-home scheduling, remote preemption, and synchronous
  TLB invalidation. Owner-aware cells preserve same-processor reentry refusal.
  QEMU acceptance and measurements run on 1, 2 and 4 processors (D-192).

- `.gitattributes`: GitHub Linguist detection is off for every path and on
  again for `*.rs`. The repository reported Shell, JavaScript and Linker
  Script beside Rust, from build scripts, test fixtures, the fuzzer corpus and
  the four linker scripts, none of which is part of the system; it now
  reports Rust alone, and a tracked file of a new kind adds no language.
  Section 5.1 of document 5 lists the file, section 5.8 states the rule.

- `docs/18-rasterization.md`: the design of `text-raster`, the crate that turns
  what `text-core` computes into pixels, in thirteen steps and eight decisions.
  D-177 makes the crate deterministic the way `text-core` is, with no floating
  point, so a golden image is a gate and asserts exact bytes. D-178 fixes four
  pixel formats: `A8` coverage, `Rgba16` premultiplied linear light for every
  blend and every group, and the two opaque display-space formats of `gfx`.
  D-179 forbids allocation and any `alloc` feature. D-180 refuses hinting,
  subpixel antialiasing over RGB stripes, vertical layout and faux-bold
  dilation, and states what each draws instead; the four non-separable blend
  modes are not refused. D-181 flattens to an eighth of a device pixel with a
  segment count computed from the control points. D-182 computes coverage by
  exact area accumulation with the non-zero winding rule, and states what each
  of five degenerate contours draws. D-184 states the glyph cache key, its
  first-in first-out ring and its memory bound. Track R of the roadmap carries
  the thirteen steps; sections 17.28 to 17.30 of document 17 become one table
  pointing at them.

- `text-raster`, steps R1 to R13 of track R. The crate turns what `text-core`
  computes into pixels: a surface of four formats with bounds-checked access
  (R1); outlines to polylines within an eighth of a device pixel, with the
  segment count computed from the control points (R2); exact-area coverage
  under the non-zero winding rule, one row of cells at a time (R3); the four
  horizontal subpixel positions and the whole vertical pixel of D-174 (R4); the
  transfer function of D-183 as two tables of 256 entries (R5); one coverage
  mask composited with one text colour, in linear light (R6); the glyph cache
  of D-184, a caller-owned ring evicted first in, first out (R7); a correctly
  rounded square root, an inverse tangent in half-turns and a power, each to a
  stated bound and with no floating point (R8); linear, radial and sweep
  gradients with pad, repeat and reflect, evaluated in the fill's own space
  through the inverted transform (R9); the clip stack (R10); all twenty-eight
  compositing and blending modes, the four non-separable ones included (R11);
  the whole paint stream of a colour glyph, with its clip and group stacks
  (R12); and `draw`, which walks a `LayoutView` and is the one entry point the
  compositor needs (R13).

  154 host tests and one doctest, every one on the host against a `Vec`
  surface. Nine golden images under `crates/text-raster/src/tests/golden/` are
  a gate, which D-177 allows because no product path has floating point: the
  five base glyphs of the COLRv1 fixture, and Latin, Arabic, bidirectional and
  wrapped text.

- `docs/w3c/compositing-1.html`: *Compositing and Blending Level 1*, the W3C
  Candidate Recommendation Draft of 21 March 2024, with its 43 figure files
  under `examples/`. `docs/microsoft/colr.html` defines a colour glyph's
  composite mode by naming that document's operators rather than restating
  them, so the twenty-eight formulas R11 implements are read from it.

- `text-core` T13: colour glyphs. `colr::Colr` reads `COLR` versions 0 and 1
  over `CPAL` and resolves one glyph's paint graph into a flat stream of paint
  operations in font units, written into caller storage: clip and group
  brackets, solid fills, and linear, radial and sweep gradients under the
  accumulated affine transform. Paint formats 1 to 32 with their `Var*` twins
  through the item variation store of T6, all three extend modes, all 28
  composite modes, and version 0 through the same emitter. The traversal bounds
  the path at 64 paint tables and the visits at 65 536 and returns `Cycle` for a
  paint table that is its own ancestor; an undefined format and its sub-graph
  are ignored and count as bounded. `clip_box` reads the `ClipList`, `extents`
  unions the outermost clipped outlines, and `Painted::bounded` carries the
  specification's verdict. Rotation and skew use integer Taylor series, so no
  floating point enters. 33 host tests over synthetic tables and a COLRv1 emoji
  fixture; the `text_font` corpus gains `colr-emoji` and `colr-cycle`.
  D-173 puts this in `text-core` rather than in the rasterizer, and D-176
  specifies it. `CBDT`/`CBLC`, `sbix` and OpenType-SVG stay refused, and a
  chain layer whose only glyph data is one of those now covers no cluster, so
  resolution falls through to the next layer instead of emitting a blank.

- Two contracts the rasterizer is written against, neither of them code here.
  D-174: a horizontal glyph origin is quantized to four subpixel positions per
  pixel, a vertical one to a whole pixel, and an advance stays fractional
  through layout; four is part of the glyph cache key, so changing it
  invalidates every cached entry, and hinting stays refused. D-175: coverage is
  gamma-corrected before it becomes alpha, with one system-wide value that
  `server-display` owns and reports through the display protocol of
  `user-proto`, default 2.2, because uncorrected coverage moves the apparent
  stroke weight when the appearance switches.


- `text-core` T1–T12: borrowed sfnt/TTC, cmap, metrics, TrueType/CFF/CFF2
  outlines and variations; generated Unicode 18.0.0 properties; segmentation,
  bidi, OpenType shaping, language-sensitive fallback, fractional layout,
  grapheme carets/selections, and deterministic numeric serialization.
  Caller-buffer APIs allocate nothing; optional owned APIs use fallible vectors.
  Complete Unicode conformance suites, malformed-input tests, licensed font
  oracles, coverage gates, and `text_font` fuzzing verify the pure stack.
  Document 17, roadmap track 8.28, and D-158–D-164 define the boundary;
  rasterization, glyph caching, and compositor integration remain unscheduled.

- `fonts/jigmo/`: Jigmo, Jigmo2 and Jigmo3 at the 2025-09-12 version, the
  last layer of the UI chain before Last Resort and reached by the terminal
  chain through the shared tail (D-172). Three files because one sfnt
  addresses 65536 glyphs and the set draws about 127000. It maps 125786
  code points and adds 82549 that Noto Sans CJK does not: CJK Unified
  Ideographs extensions B through J, the compatibility ideographs and their
  supplement, which no other font of `fonts/` draws. Its advances are 1024
  and 512 in an em of 1024 and nothing else, so it is the only layer after
  the third that holds the terminal grid exactly. It is Mincho, one weight,
  no italic, so text falling from layer 3 to layer 7 changes from sans to
  serif mid-line; the project builds no other style.

  Jigmo is the first font of `fonts/` outside the OFL. It is under CC0 1.0
  Universal, carried as `jigmo/LICENSE.txt`, and states its terms nowhere
  else: name ID 13 is absent from all three fonts. The MIT licence of the
  generator repository is retained beside them and covers no glyph. The
  project publishes no release and no tag, so the pin is the dated archive
  `Jigmo-20250912.zip` and its SHA-256, which `fetch.sh` checks before it
  extracts a file. The glyphs are GlyphWiki's and CC0 4(c) clears no third
  party's rights, so `fonts/README.md` records that GlyphWiki's glyph data is
  public domain, its licence page being kept as `jigmo/glyphwiki-license.txt`
  because the site answers a shell with a bot check, and that Konjaku Mojikyo
  is not used. D-169 no longer claims one licence covers the directory.

- `fonts/`: the fonts of the UI chain and the terminal chain, 173 font
  files, fetched byte for byte by `fonts/fetch.sh` from the commit or
  release each line names and pinned in `fonts/SHA256SUMS` (D-169).
  Atkinson Hyperlegible Next and Mono, Noto Sans and Noto Sans Mono, the
  two Noto CJK collections, one Noto font for each of 155 scripts, the
  five symbol and notation fonts, Noto Color Emoji and Last Resort
  18.000. `fonts/README.md` carries what each layer of a chain adds,
  measured: Atkinson maps 362 code points with no Cyrillic and four Greek
  letters, so Noto Sans is the font of every Greek and Cyrillic letter.
  Nothing reads the directory yet.

- The programs and the anchors move onto the scratch volume (D-151,
  D-152). `cargo xtask image` writes `target/scratch.img`: the fourteen
  programs outside the boot set under `AUDHSOS/BIN/` and the trust anchor
  table as `AUDHSOS/ANCHORS.BIN`, on a FAT32 volume of 128 MiB with no
  partition table. The boot volume keeps the three files the loader reads
  and falls from 130 023 424 bytes to 67 108 864. The root task opens
  `AUDHSOS/BIN` under `file::ROOT`, `app-tls` reads the table there, and
  every run writes its disk from the system volume before the machine
  starts — the Secure Shell run and the TLS run add their files to it with
  `image::fat32::add`. A machine that mounts no scratch volume writes
  `[init] no program volume` and starts nothing after the boot set, so
  the run without a framebuffer and the run without a network carry a
  disk of their own, and `cargo xtask run` attaches one whether or not
  `--scratch` was typed; `--scratch` now means the disk of the run before
  is kept.

- `docs/16-more-than-one-processor.md`: the design and implementation plan
  for running this kernel on more than one processor. What is already
  built and needs no change: `Scheduler`, whose doc comment names one
  processor; `TlbControl`, which `kernel-mm` calls and never implements;
  the destination field an I/O APIC entry and an MSI address already
  carry; the eighteen call sites that take the whole machine cell at
  once. What is missing, in twelve entries with the file and line of
  each. Eight decisions: a processor finds its own data through its local
  APIC identifier and not `GS_BASE`; the start-up code of an application
  processor is a `naked_asm!` function copied into a low frame, because
  R3 forbids `global_asm!`, with a table of the twenty instructions
  between reset and the first Rust call and what stops each from being
  Rust; the boot processor keeps the clock and an application processor's
  timer charges only its own time slice; a thread
  is given a home processor at creation; a borrow refuses the processor
  that holds the cell and makes another wait, so every caller that exists
  keeps its meaning; the lock order is controller, console, memory,
  machine; `CPUS` is sixteen; and the `unsafe` and `asm!` budgets rise by
  named sites, since three crates stand exactly at theirs. Eleven steps
  from the Intel manual on the disk to the measurement that decides
  whether the machine cell splits, and ten risks. Nothing of it is built.

- The root of the acceptance run reaches the guest (D-150). `xtask::tls`
  writes two files onto the run's scratch volume — `TLSCONF.TXT` with the
  port the server took and the name its certificate carries, and
  `TLSROOT.DER` with the root of its chain — and `app-tls` reads them and
  holds that root behind the anchors of the boot volume, so the trust set
  of that run is one larger than the table of the image and every other
  boot is unchanged. `cargo xtask test --tls` is the run that checks it,
  and `--e2e` performs it last. The anchor table stays what an operator
  put in `anchors/`, which is what D-148 decided; what the run still
  needs is the handshake of Phase 15.

- A TLS server to reach (D-149). `audhsos-tls` gains the module `server`
  behind the feature `test-server`: the other half of one connection,
  sans-I/O like the client and written against the same record layer and
  key schedule, so the two cannot drift. `xtask::tls` is the socket and
  the thread around it — `Material` builds a root and a leaf for
  `audhsos.test` with the certificate builder, `Server::start` takes a
  port of the loopback and answers one HTTP request per connection — and
  four host tests drive the client of this project against it over a real
  socket: the answer arrives, and a wrong name, another root and a clock
  past the window are each refused. It is what the acceptance run of
  Phase 15 starts; the guest's half is the handshake in `app-tls`.

- The image carries trust anchors (D-148). `cargo xtask image` reads every
  certificate of the directory `anchors/` — DER or PEM — and writes them
  as one table onto the boot volume as `AUDHSOS/ANCHORS.BIN`;
  `audhsos-x509::anchors` is the writer and the reader of that table, as
  `user_loader::tar` is of the archive. The program `app-tls` reads the
  table and reports what it found, and the end-to-end run checks that it
  reports as many anchors as the image was given. Five public roots are
  tracked in `anchors/`, moved there from `tools/tls-probe/`, so a
  checkout reaches a real host without fetching anything first. What is
  left for Phase 15 is the handshake, not the anchors under it.

- `user-programs`: `socket::Stream`, one end of a TCP connection over the
  protocol of `server-net`, with `socket::Listener` for the other end and
  `socket::Idle` for the wait every `WouldBlock` costs (D-142). It maps
  the rings, moves bytes through them, and answers one ask with bytes,
  `Waiting`, or `Ended`, so the ambiguity between "nothing yet" and "the
  peer is done" is a variant and not a zero. `app-net` and `app-ssh` are
  its callers; between them they lose about two hundred lines of near
  duplicate, both of their `unsafe` blocks, and every mention of a ring.
  A listener is consumed by its own `accept`, because under D-143 it
  becomes the connection it took.

- Track S, step S8 integrated: the Secure Shell client of the image
  reaches a live OpenSSH. `app-ssh` reads the port, the account, the
  command, the fingerprints it trusts and its own secret off the scratch
  volume, opens one connection through the socket protocol of
  `server-net`, gets through the key exchange, the host key, `publickey`
  and one `session` channel, runs a command, reads both of its streams,
  and takes its exit status. `sh tools/xtask.sh test --e2e` runs that
  handshake before the TLS run and `test --ssh` runs it alone: it
  generates an Ed25519 host key and client key into `keys/ssh/` where
  there are none, starts an `sshd` on a free port of the loopback with
  every algorithm of 14.5 named, and writes the trust file, the seed and
  the port onto a scratch disk of its own (D-146). No key of this
  repository is tracked.

- `audhsos-ssh`: `hostkey::Fingerprints`, a trust rule over a slice of
  SHA-256 digests that compares every one of them, so a program can be
  given the several hosts a file names.

- Phase 14: the network on the machine. A program of the image leases an
  address, resolves a name, takes a connection on the port the reference
  machine forwards, and makes an HTTP request over it that it parses.

- `driver-virtio-net`: the virtio network device as logic, over a register
  trait with a scripted double and a frame trait with a memory double.
  `VIRTIO_F_VERSION_1` and `VIRTIO_NET_F_MAC` are taken and all
  thirty-three other bits of virtio 5.1.3 are named and refused, mergeable
  receive buffers among them, which is what makes one buffer hold one
  whole frame and one used element one frame. The initialization is steps
  2 to 8 of virtio 3.1.1 over the state machine of `virtio-queue`, with a
  vector per queue read back as 4.1.5.1.3 asks. The receive path posts
  every buffer before the first frame arrives, copies the frame out from
  behind its twelve-byte header, and puts the buffer back in the call that
  took it; the transmit path drains the completions before it writes, and
  refuses rather than waits when every buffer is with the device.

- `server-net`: the network server as logic, around `net-stack`. It keeps
  one socket table per client, found by the badge of the endpoint the
  message came through, and two rings per socket in one memory object. A
  round moves what a connection holds into the inbound ring as far as the
  ring has room and what the client wrote into the connection as far as
  its window allows, which is the back pressure TCP already has. It is
  tested against a second server on the same link and against a station
  that answers a discover, a request and one name.

- The socket protocol in `user-proto`, with the byte ring both directions
  of a socket travel through, and `app-net`, the program of the image that
  uses it. `server-net` and `app-net` join the start table of the root
  task, which prepares the network device the way it prepares the block
  devices: the register window, the message interrupt, and the
  notification it is bound to.

- D-142: every call of the socket protocol is answered at once, and what
  is not ready yet is answered `WouldBlock`. A server of this system holds
  one reply capability at a time, so a reply held back until a connection
  opens stalls every other client behind the one that is waiting.

- D-143: a listener of the socket protocol becomes the connection a peer
  opened and keeps its number, `net-tcp` opening one connection in
  `LISTEN` and turning that same connection into an open one.

- D-144: the two programs of the network are a package of their own,
  `user-net-programs`, and every other program stays in `user-programs`. A
  binary of this workspace names every dependency of its package, so a
  package is the unit that decides what a program carries; the stack under
  these two is megabytes of an image every other program is read off the
  volume one message at a time. The end-to-end run is what noticed.

- The fuzz target `virtio_net_rx`: a used element and a receive buffer of
  arbitrary bytes, which the driver yields a frame from or refuses, and
  which never costs more than the one buffer it refused.

- The end-to-end run opens the forwarded port, sends a line and reads it
  back, answers the request the program makes over the same connection,
  and checks that the driver reported the hardware address the command
  line gave the device, that the lease is the address the built-in server
  hands out first, that the gateway reached the client, and that the name
  was resolved. The run without the two network lines checks that the
  server reports no interface and that the program is told there is none.

- D-141: the client of step S8 is built off the phases, and what is left
  of that step is the integration alone. D-123 put the whole of S8 behind
  Phase 14 because the step was written as the client over a socket; two
  of the three things it names need no socket, since 14.6 makes the client
  a state machine with no I/O and 14.12 checks most of it on the host. The
  decision records what that changed and what it did not: the step keeps
  its number and its size, and the socket of `server-net`, the program of
  the image and the handshake against a live OpenSSH still wait on Phase
  14. It also records the two smaller things the first end-to-end run
  settled — that a connection begins in `Exchange::Asked`, because this
  side sends its `SSH_MSG_KEXINIT` as soon as it has sent its
  identification string, and that the client's buffers are the caller's at
  the size RFC 4253, section 6.1, makes mandatory.

- Two fuzz targets for the Secure Shell client, which 14.12 named and
  which now exist. `ssh_packet` reads arbitrary bytes as a binary packet
  with the cipher in use and without it — a packet that is read lies
  inside what arrived, its payload is shorter than the packet that carried
  it, and the sequence number counts a packet that was read and nothing
  else — and frames the same bytes as a payload and reads them back.
  `ssh_handshake` reads them as the identification string, as a
  `SSH_MSG_KEXINIT` with its ten name-lists, as the reply of either key
  exchange method, and as a host key blob, which are the places where a
  byte from the network chooses a length; what it holds is that nothing is
  read as longer than what arrived, that what the negotiation chooses is a
  name both sides offered, and that no input is admitted as a host key by
  a rule that names another.

- Track S, the client of step S8: `audhsos-ssh` gains `client`, one state
  machine over every layer below it with no I/O. It is given bytes that
  arrived and a buffer to write into, and it answers with what it wants
  sent, what it has to give its caller, and what it waits for; the
  generator, the private key, the rule that admits a host key and the
  moment are parameters (D-46, D-49). What it does, in order: the
  identification string of RFC 4253, section 4.2, the negotiation and the
  key exchange of sections 7 and 8, `publickey` authentication with the
  query first and the signature after it, one `session` channel with
  `exec` or `shell`, the window granted back as it is spent, and a
  re-exchange whenever either side asks for one. Its buffers are the
  caller's and their minimum is the packet size section 6.1 makes
  mandatory, which is what one connection costs. No document publishes a
  complete SSH handshake with the keys that made it, so the machine is
  driven end to end against a server written in the tests over the same
  layers: it reaches a command, reads both of its streams, takes its exit
  status, and answers the close; a re-exchange the server starts changes
  the keys and not the session identifier; a host key no rule admits and
  a server that refuses the key each end the connection. Catalog 6.6.79.
  What is left of S8 is the socket of `server-net`, the program of the
  image, and the handshake against an OpenSSH, all of which need Phase 14.

- Track S, step S7, the re-exchange: `audhsos-ssh` gains `rekey`, which
  says when this client asks for a key re-exchange, what the peer's
  `SSH_MSG_KEXINIT` asks of it, and what may be sent while one runs. One
  is due after a gigabyte carried or an hour of connection time, which
  RFC 4253, section 9, recommends, and at half the sequence number space,
  which is this crate's: the number of section 6.4 wraps at 2^32 and a
  re-exchange has to happen before it does. Time is a parameter and no
  clock is read here (D-46). The roles do not change and the session
  identifier does not change; what the new keys reset is the byte count
  and not the packet count, because the sequence number they stand for is
  not reset either. While an exchange runs only messages below 50 may be
  sent, so the authentication of RFC 4252 and the channels of RFC 4254
  wait for the new keys. Beside it `msg` gains `Disconnect`, the message
  of section 11.1 with the reason codes RFC 4250, section 4.2.2, assigns.
  Catalog 6.6.78. Every layer of the protocol is now built; what is left
  of the track is the client over a socket, which needs Phase 14.

- Track S, step S6, the session channel: `audhsos-ssh` gains `channel`,
  which opens the one `session` channel of RFC 4254, section 6.1, carries
  data and extended data under the window of section 5.2, sends the
  `exec`, `shell` and `env` requests of sections 6.4 and 6.5, reads the
  exit status and the exit signal of section 6.10, and runs the close
  sequence of section 5.3. The window is a credit the sender spends and
  the receiver grants back, in both directions and never past 2^32 - 1;
  extended data spends the same window as ordinary data, which a second
  window would have got wrong. Nothing is sent before the open is
  confirmed, after a close, or — for data — after an end of file this
  side sent; a write that does not fit its buffer spends no window. Two
  refusals are new, one for a message this channel cannot take and one
  for a window that cannot be what a message makes it. Catalog 6.6.77.

- Track S, step S5, the authentication exchange: `audhsos-ssh` gains
  `auth`, which writes the service request of RFC 4252, section 5, the
  `publickey` query with the boolean false, and the request that
  authenticates with the signature of section 7 over the session
  identifier and the fields that follow it — which is what makes a
  signature captured from one connection worthless on another. The signed
  data is written once into a buffer the caller owns and the request is
  that data without the session identifier, so no field is encoded twice;
  `signed_len` and `request_len` say how long the two are, and the crate
  still allocates nothing. `ClientKey` takes the private key as a
  parameter and clears it when it is dropped: where that key comes from
  is the program's, and 14.13 holds the question open against step S8.
  `Response` is the four answers a server sends — the failure with its
  method list and its partial-success flag, the success, the banner, and
  the `SSH_MSG_USERAUTH_PK_OK` that is leave to sign — and `ExtInfo`
  reads the `SSH_MSG_EXT_INFO` of RFC 8308, section 2.3, keeps
  `server-sig-algs`, and skips every other extension whatever bytes its
  value holds, which section 2.5 requires of every reader. Catalog
  6.6.76.

- Track S, step S4, the host key: `audhsos-ssh` gains `hostkey`, which
  reads the `ssh-ed25519` blobs of RFC 8709, sections 4 and 6, checks the
  signature over the exchange hash, and computes the SHA-256 fingerprint
  of a blob that OpenSSH prints after `SHA256:`. SSH has no certificate
  chain, so which key a client will talk to is a rule the crate is given
  and never decides: `Trust` is a trait, `Fingerprint` is the one rule
  this crate carries — the first of the two sources 14.10 names, a digest
  the image holds — and `accept` reads the blob, asks the rule, and checks
  the signature in that order, so a key from a host this client will not
  reach costs no signature check. A blob of another algorithm, a key or a
  signature of another length, and a byte after either are refused before
  any arithmetic runs. Three refusals are new — a blob this client does
  not read, a key no rule admits, and a signature that is not the peer's —
  and `SSH_DISCONNECT_HOST_KEY_NOT_VERIFIABLE` of RFC 4250, section
  4.2.2, is the reason code the last two carry. Catalog 6.6.75.

- `norec`, a NoREC fuzzer: random SQL against a database engine, checked
  against the same query in a form that engine cannot optimize. One case
  is a random database, a random predicate, and two queries over it —
  the predicate in a `WHERE` clause, where an optimizer works, and the
  same predicate summed over every row of the same `FROM` clause, where
  there is nothing to optimize. The two must count the same rows; when
  they do not, the engine answered its own query two ways. The technique
  needs no reference implementation and no model of SQL semantics, which
  is what keeps the tool small. What it generates is what an optimizer
  has something to do with: affinities and collations, indexes, partial
  indexes, indexes over expressions, `ANALYZE`, and a second table joined
  by a comma, a `JOIN` or a `LEFT JOIN`. What it never generates is what
  section 3.4 of the paper excludes — a subquery, a function of the clock
  or of a random source, `DISTINCT` and the aggregates — because each may
  answer the two forms differently. A finding is shrunk to its smallest
  form, every candidate strictly smaller than the last, and written as a
  file the shell reproduces it from. It is not a step of `check`:
  `sh tools/xtask.sh norec` runs it against the build
  `sh tools/sqlite.sh` leaves under `research/`. SQLite 3.28.0, the
  version the paper was evaluated against, answers three of twenty
  thousand cases two ways, each a `LEFT JOIN` whose unmatched row the
  `WHERE` clause drops and the sum keeps; 3.53.4 answers all twenty
  thousand consistently. D-140, catalog 6.6.74, and the paper in
  `docs/acm/`.

- The NoREC paper in `docs/acm/`: Rigger and Su, *Detecting Optimization
  Bugs in Database Engines via Non-Optimizing Reference Engine
  Construction*, ESEC/FSE 2020, which `norec` implements and cites by
  section. The authors' accepted version, because the ACM Digital Library
  answers an automated request with `403` and the first author serves the
  same paper; the second case of D-124, so the README records the terms
  it is kept under. D-140.

- `tools/sqlite.sh`, which clones SQLite, checks out one release tag, and
  builds it below `research/`, where `.gitignore` already keeps the other
  cloned operating systems out of this repository. The reason is reading:
  a database engine that has been maintained for twenty-five years answers
  questions about file formats, journaling and page caches that no
  document does. The default is 3.53.4 and `--version X.Y.Z` picks another
  tag; `--dir`, `--jobs` and `--clean` are the rest. The clone is shallow
  and a different tag is fetched the same way, because one commit is all a
  depth-1 clone carries. Which tag is checked out is read from the tags
  that point at `HEAD`, not from `git describe`, which returns `release`
  for these commits. No `tclsh` is needed: SQLite's autosetup builds its
  own `jimsh`. 07 section 7.3 has it.

- `driver-virtio-blk`, the virtio block device of virtio 5.2 as logic:
  what the registers of one mean, which features it asks for, how a
  request is framed, and the order the device is brought up in. Registers
  reach it through a trait of its own — a structure, an offset and a
  width — so it computes no address, and the queue is `virtio-queue`'s,
  so it encodes no descriptor. It depends on that crate and on nothing
  else; `BLOCK_DEVICE` stands in `pci::virtio` beside `NETWORK_DEVICE`,
  because what reads a device identifier is a bus walk. Read, write and
  flush are implemented and the other five request types are named
  refusals, as is every feature bit of 5.2.3 the driver turns down. What
  it contributes beyond the framing is the refusals of 5.2.6.1 at the
  call rather than a request sent and lost: data that is not whole
  sectors, a flush that carries data or names a sector, a read or a write
  that carries none, anything past the last sector, and a write to a
  device that said it is read-only. Two rules of the transport that are
  easy to miss are kept: the feature windows are read at step 4 of 3.1.1
  and not before, and the capacity is read between two reads of the
  configuration generation. D-139, catalog 6.6.73, roadmap step F4.

- `fs-gpt`, the GUID partition table as structures over the block device
  trait `fs-fat` defines: the protective record, both headers with their
  checksums, the entry array, and the CRC-32 the format is checked with.
  The reason is the reason D-53 gave for `fs-fat`: a file system server
  that reads the boot volume has to find the partition before it can
  mount it, and a second implementation of the header would be a second
  place for an offset to be wrong. Reading checks everything UEFI 2.11,
  section 5.3.2 asks for and falls back to the backup in the last block
  when the primary is torn; writing lays the protective record down
  first, then both arrays, then the backup header, then the primary, so
  that a write cut short leaves a table that reads. The xtask image
  writer is a user of it and keeps no structure of the format — its own
  `gpt.rs` and `crc32.rs` are gone — and the bytes of the image did not
  change. D-138, catalog 6.6.72.

- A wall clock. The loader calls `EFI_RUNTIME_SERVICES.GetTime` once,
  before it leaves the boot services, and the moment travels to the kernel
  in the boot information; `clock_wall`, system call 51, answers it as
  microseconds since 1970-01-01T00:00:00Z with the source the firmware
  named. This is what certificate validation has been missing: document
  11 section 11.14 has carried "a clock" as a gap since the TLS client was
  finished, because `ClientConfig::now` is a parameter and no crate of the
  project had a value to put in it. D-137 records the arrangement. Nothing
  changed about D-46 — no logic crate reads a clock, and the one place
  that touches the device is the loader, which is an adapter.

  The reading has to happen before `ExitBootServices`, because a runtime
  service after that point needs the virtual address map of
  `SetVirtualAddressMap`, which this system never sets. The conversion
  from `EFI_TIME` lives in `audhsos-uefi` rather than in the loader, so
  that a calendar conversion is host-tested under the coverage gate and
  the loader gains only the call: the offset is applied in the direction
  UEFI 2.11, section 8.3.1 gives, `Localtime = UTC - TimeZone`, and the
  daylight bits are checked but change nothing, because the firmware
  moves the offset with the time and a correction here would be applied
  twice.

  A firmware that names no offset is not refused. `EFI_UNSPECIFIED_TIMEZONE`
  means a local time whose zone the firmware does not know, which is what
  OVMF reports on the reference machine, so the value is read as universal
  time and the source travels beside it saying it may be wrong by a zone.
  What is refused is a clock that was never set: an all-zero structure, a
  field outside the calendar, and a moment that is not after the epoch are
  each an error, and a machine without a usable clock is answered
  `Unavailable` rather than a guess. A certificate is never judged against
  a made-up date.

  The boot information goes to version 2 and its fixed part from 136 bytes
  to 144: `reserved` becomes `wall_clock` and `boot_unix_seconds` is
  appended. Version 1 is refused rather than read with a zero clock — the
  loader and the kernel ship together, so there is no machine on which the
  two versions meet. The seconds are a plain `i64` and not a `UnixTime`,
  so `audhsos-abi` keeps depending on nothing, which is the arrangement
  D-120 already made for the deadlines of the scheduler.

  What this does not fix is drift. The wall clock is the boot moment plus
  the microseconds `clock_now` answers, and that count comes from an APIC
  timer calibrated against the interval timer once at boot with nothing
  correcting it afterwards. For a certificate window, which is days wide,
  that is enough; the documentation says so rather than implying a
  precision the machine does not have. There is no `clock_set`, because
  nothing would call it yet.

  Catalog 6.6.71. The unsafe budget of `boot-uefi-x86_64` rises from 39 to
  41 for the deref of the runtime services table and the call, and that of
  `user-test-programs` from 98 to 105 for the image that reads the date
  from ring three.

- What the UEFI Forum publishes, in `docs/uefi/`: the UEFI specification
  release 2.11, which the loader is written against, and the ACPI
  specification release 6.6, which `kernel-acpi` parses the root pointer,
  the table headers and the multiple APIC description table out of. Both
  under the second case of D-124 — the Forum serves them at no charge and
  does not licence them for redistribution, and the copies are kept anyway
  because a clause has to be readable without a network at wording that
  cannot change. The README records one thing the other directories have
  not had to: the Forum's site answers an automated request with a bot
  check, so both files were fetched by hand and the checksum is what
  stands in for the fetch.

  `kernel-acpi` was written before the document was at hand and says "the
  specification" where D-40 wants a section named. Its citations are not
  updated here; the directory is what makes updating them possible.

- A second disk for a run that writes, so that nothing the system writes
  can reach the volume it boots from. The boot volume is one FAT32
  partition the firmware and the loader read, and FAT32 has no journal: a
  write torn by a crash loses a chain, and on that volume a lost chain is
  a machine that no longer boots. `cargo xtask run --scratch` attaches a
  blank `virtio-blk-pci` disk beside it instead — no partition table, so
  the system formats the whole disk — and the runner keeps one per run
  name under `target/qemu/`, blank when it is new and untouched when it is
  not, which is what a test that boots twice to see what survived will
  need. No run carries the device unless it asks for it. The alternatives
  are in D-136: rebuilding the image before every run is what the runner
  does today and it is why nothing has been corrupted yet, but it makes a
  persistence test impossible, and `snapshot=on` does the same. 03 section
  3.1.1 has the two lines, catalog 6.6.20.

- A second cursor sprite, the double arrow a window shows while it is
  being resized, and the shape field that chooses it. `SetCursor` carries
  a `CursorShape` beside the position, packed into the word that already
  carried whether the sprite is shown, and a shape code the protocol does
  not have is refused rather than drawn as the arrow. The display server
  keeps one bitmap per shape and derives body from edge for both, so the
  new sprite adds one table and no second rule; the position stays the
  corner of the sprite for either shape, so nothing about erasing and
  restoring changes. Nothing asks for the resize shape yet: this system
  has no window manager, and the program that drags a corner is the one
  that will. Catalog 6.6.27 and 6.6.56.

- `tools/target-clean.sh`, which drops from the target directory what no
  build has touched for a while. The tree passes twenty gigabytes on this
  machine and most of it belongs to work that is finished: one `find` pass
  deletes the files whose mtime predates a cutoff of fourteen days by
  default and then the directories that empties, and Cargo and the xtask
  rebuild what goes. `--dry-run` names every file and the total instead.
  The cutoff is a marker file and `find ! -newer`, because the two `find`
  implementations round `-mtime` differently, and `CACHEDIR.TAG` stays,
  since it is what keeps a backup out of the tree. 07 section 7.5 has it.

- Ed25519 signing as product surface, with the arithmetic a secret scalar
  needs (D-135). `ed25519::sign` and `ed25519::public_key` lose the
  `#[cfg]` that kept them behind `test-signing`, because the Secure Shell
  client of document 14 authenticates with a key of its own and step S5
  signs with it. The gate was not the whole of it: `Point::mul` adds where
  a bit of its scalar is set, `Scalar::mul` does the same, and
  `subtract_order` stopped as soon as the value had fallen below the
  order, all three variable-time on a long-term private key and on the
  nonce of a signature, because that module was written for a verifier.
  `Point::mul_secret` and `Scalar::mul_secret` now double and add at every
  position and keep the sum behind a mask of `crypto-ct`, `subtract_order`
  runs both rounds always and selects its difference with a mask, and
  signing calls nothing else. The branching pair stays for the public
  scalars of verification; what separates them is the name, as it is for
  `pow_secret` in `crypto-bignum` (D-122), and the modules say so. ECDSA
  signing stays behind `test-signing`. Catalog 6.6.33.

- `pem::encode_wrapped` and `pem::decode_wrapped` in `audhsos-encoding`,
  the RFC 7468 frame at a width the RFC does not fix. `openssh-key-v1`
  wraps at seventy characters, which is not a multiple of four, so a body
  line holds part of a Base64 quantum and cannot be encoded or decoded on
  its own: the body is now written as one text and pushed apart into
  lines from the back, and it is read a quantum at a time with the
  quantum carried across a line boundary. The reader of a wrapped text
  holds a line to a maximum rather than to a length, because a width no
  standard fixes is the width some writer chose; the RFC 7468 reader is
  unchanged and still demands full lines. `encode` and `decode` are those
  two at the width of `LINE`. `EncodingError::LineLength` carries the
  width it judged a line against, which the message no longer spells as
  64. Catalog 6.6.40.

- The two documents the private key of a Secure Shell client is written
  in. `docs/openssh/PROTOCOL.key` is `openssh-key-v1`: the magic string,
  the cipher and KDF names, the public keys, and the one string that
  holds the private keys, with the two `checkint` words that say a
  passphrase was right and the padding that counts up from one.
  `docs/rfc/rfc9987.txt` is the SSH agent protocol, which that file
  defers to where the key itself is encoded and which nothing here
  implements otherwise: section 5.2.3 is the Ed25519 blob, `string
  "ssh-ed25519"`, `string ENC(A)`, `string k || ENC(A)`, whose `k` is the
  32-byte seed of RFC 8032, section 3.2, and not the scalar the seed
  expands into. No code cites either yet. Step S5 signs with a key of
  this client's own, and 14.13 holds the open question of where that key
  comes from; every answer to it reads a file in this format. Both
  directory READMEs, document 14, section 14.4, and the index of `docs/`
  name them.

- The rest of step S2 of track S and the whole of S3, in `audhsos-ssh`.
  `exchange` is the two key exchange methods and the exchange hash: an
  `Ephemeral` that holds the scalar or the exponent and clears it when it
  is dropped, the two messages of RFC 5656, section 7.1, and RFC 4253,
  section 8, and the hash over the eight values of that section. The
  public values are strings for the curve and `mpint`s for the group, and
  the shared secret is an `mpint` for both, which is the trap RFC 8731,
  section 3.1, exists to name — a test holds the hash against a
  fixed-length encoding for a secret whose top bit is set and shows the
  two agreeing when it is clear, which is why that mistake works half the
  time. The aborts of RFC 8731, section 3, and RFC 8268, section 4, are
  refusals where they are found. `keys` is the six keys of section 7.2
  with the extension rule the 64 bytes of the cipher need.

- `cipher` is `chacha20-poly1305@openssh.com`, checked against the worked
  example of appendix A of the draft in `docs/openssh/`: the packet of
  that example seals to the bytes it prints and opens back. Two things
  the vector settled that no prose in either document states: the two key
  halves are named the other way round in the two documents, and the
  length field lies outside the region the padding aligns, which is why
  the example's 76-byte packet names 72. `Encoder::set_cipher` and
  `Decoder::set_cipher` take keys into use without touching the sequence
  number, which is what `SSH_MSG_NEWKEYS` needs of them, and a decoder
  checks the tag before it decrypts a byte. Sealing and opening share one
  operation, because encrypting and decrypting a frame are the same one,
  and it refuses a frame it cannot encrypt rather than answering with a
  tag over plaintext. The `mpint` encoding of the shared secret exists
  once and is used by the exchange hash and by the key derivation, which
  have to agree about what `K` is. Catalog 6.6.70.

- The front of step S2 of track S, in `audhsos-ssh`: the greeting and the
  negotiation both key exchange methods start with. `ident` is the
  identification string of RFC 4253, section 4.2 — the part before the CR
  LF is handed back because that is what the exchange hash takes, the
  lines a server may send first are skipped and counted, and every line
  is held to 255 characters whether it has ended or not, so what is
  refused does not depend on how the bytes were split on the way here.
  `msg` is the message numbers of RFC 4250, section 4.1.2. `kex` is
  `SSH_MSG_KEXINIT` with the cookie in one call on the generator, the
  algorithm set of 14.5 including `ext-info-c` (RFC 8308), and the rule
  of section 7.1 that chooses from two proposals: the first name the
  other side also has, except for the key exchange method and the host
  key algorithm, which are chosen together because a method that needs a
  signature cannot be run with a key that cannot sign. An extension
  indicator that ends up chosen is a disconnect, and a guessed packet is
  ignored unless both of the peer's first names are the chosen ones. The
  MAC lists this client sends are empty, which document 14, section 14.5,
  now states as what it is: the one cipher offered is an AEAD, and naming
  a MAC this client does not have would be the alternative. Catalog
  6.6.69.

- Step S1 of track S: the crate `audhsos-ssh` at `crates/net/ssh`,
  sans-I/O and host-tested, with the two layers everything above it is
  written in. `wire` is the types of RFC 4251, section 5, over a cursor
  that leaves its position where it was when a read fails and writes
  nothing when a write does not fit. The two types with rules of their
  own are checked rather than trusted: an `mpint` is refused unless it is
  canonical — zero as no bytes, one zero byte before a positive number
  whose top bit is set, no unnecessary leading `00` or `ff` — and a
  name-list is refused for a name of no length, a byte outside US-ASCII,
  or a null. `Writer::write_unsigned` is the encoding RFC 8731, section
  3.1, requires of the shared secret, which is the trap that fails one
  connection in two. `packet` is the binary packet of RFC 4253, section
  6: an `Encoder` pads to a whole number of blocks with at least four
  bytes of padding drawn in one call on the caller's generator (D-121),
  and a `Decoder` judges the length from the four bytes that hold it
  before it waits for the packet, against the largest packet that can
  satisfy both bounds of section 6.1 at once, so the 35000 bytes that
  section makes mandatory are more than a connection ever buffers. Each
  holds the sequence number of section 6.4, which never appears on the
  wire and wraps at 2^32; a new cipher changes the block size through
  `set_block`, because a second constructor would be a way to reset a
  count that must not be reset. Catalog 6.6.68; the crate is in the workspace, in the crate table of `xtask`,
  and in document 5.

- `docs/openssh/`, for the one algorithm of the Secure Shell client that
  no standards body published (D-134). Two documents, because one
  replaced the other: `PROTOCOL.chacha20poly1305` of the OpenSSH source
  at revision 1.5, which is the last there was — OpenSSH removed the file
  in August 2025 because what it documented now has IETF documents — and
  `draft-ietf-sshm-chacha20-poly1305-04`, which is where the `PROTOCOL`
  file now points and which the crate will be written against. The README
  carries both checksums, the two commits the OpenSSH file is pinned
  between, why a draft is citable here at all and what happens when it
  becomes an RFC. Appendix A of that draft is a worked example — one
  packet with its keys, its sequence number and the bytes on the wire —
  and it is the only published vector this track has for a whole packet.
  This answers the precondition of step S3; document 14 and the roadmap
  carry it, and 14.13 is down to three open questions.

- Phase 13, the bus: `kernel-acpi` gains `mcfg.rs`, which reads the `MCFG`
  table of the firmware the way `madt.rs` reads the MADT — signature,
  length and checksum through the existing `SdtHeader`, then the allocation
  structures with their base address, segment group and bus range, into a
  bounded array. An allocation whose last bus is below its first, or whose
  base is no page, is an error rather than something a mapping finds out
  later. `Platform` gains `ecam()` and the `x86_64` adapter fills it at the
  entry, before the memory bring-up, because the range has to be among the
  device apertures by the time a program may ask for it.

- `system_info` gains four result words, twenty-six to twenty-nine: the
  base address of the configuration window, its segment group, and its
  first and last bus, all four zero on a machine whose firmware published
  no `MCFG` table. `MAX_RESULT_WORDS` and `SYSTEM_INFO_WORDS` are thirty.
  The kernel records the window beside the `MmioReserved` apertures whether
  or not the memory map marked it — the firmware of the reference machine
  publishes it in the table and leaves it out of the map — so
  `memory_create_device` admits the one aperture that makes the bus
  reachable. `boot::run` reports
  `[info] ecam=<base> segment=<n> buses=<first>..=<last>`, or
  `[info] ecam=absent`.

- The crate `pci`: a layer-1 logic crate over a `ConfigSpace` trait of two
  methods, with the ECAM address arithmetic as a pure function, the type-0
  header, the walk bounded by the bus range of the window, base address
  register decoding with size probing, the capability list, the MSI-X
  capability and its table entry, and the vendor capabilities of virtio 1.x
  from section 4.1.4. Four rules the tests hold it to: probing clears the
  decode bits of the command register and restores it on every path out,
  the failing ones included; the capability walk is bounded by the entries
  that fit below the extended space, so a list pointing at itself is an
  error and never a hang; a 64-bit register consumes the register above it
  and that one is never decoded again; and `virtio` reports every structure
  it found in the order the capability list had them and chooses none,
  because that order is the device's order of preference and the choice
  belongs to the driver. Bridges are read, reported, and not descended into
  (D-112).

- `RecordedConfigSpace` behind the feature `test-doubles`: the
  configuration space of a `q35` machine with a virtio-net device, read out
  of the ECAM window of a running machine through the monitor and kept as a
  byte fixture. The one thing a byte dump cannot carry is what a register
  answers after all ones were written to it, so the size masks the machine
  reported are recorded beside the bytes and a probe answers them.

- `user-sys-x86_64` gains `mmio.rs`: read and write of `u8`, `u16`, `u32`
  and `u64` over a mapped region, each one `read_volatile` or
  `write_volatile` at an offset checked against the length of the region,
  plus a sub-window that narrows a region to a structure. A register is not
  memory that behaves, and a framebuffer reached as a byte slice is; this
  is what keeps everything above it safe (13.7, D-113). The `unsafe` budget
  of the crate grows from twenty-one sites to thirty-two.

- `app-lspci`, a program of the archive: it asks `system_info` for the
  window through the root task, maps it one bus at a time — a window of
  every bus is two hundred and fifty-six mebibytes, and one bus is a page
  table — walks each bus, and reports every function with its
  identifiers, its class, the base address registers it decoded and the
  capabilities it found, and for the virtio device the structures it
  published and the size of its message table. A machine whose firmware
  published no window, and one started without the network device, report
  that and end.

- The reference machine gains `-netdev user,id=n0,hostfwd=...` and
  `-device virtio-net-pci,disable-legacy=on,mq=off`, with the host port
  chosen free by the runner. Nothing drives the device in this phase; it is
  there so that the bus walk finds a device with real base address
  registers and a real MSI-X table. The end-to-end run is accepted a third
  time without the two lines, as it is accepted without a graphics adapter
  (D-118).

- Two fuzz targets, `mcfg` and `pci_config`: arbitrary bytes as an ACPI
  table and as the configuration space of four functions. Enumeration must
  end with functions or with an error, read nothing outside the bytes it
  was given, and never loop.

- The timer takes the processor in the kernel that ships. Time-slice
  preemption was built and proved in Phase 5 and wired into the test
  harness only: `Scheduler::tick` charges the running thread its tick and
  asks for a switch when the slice runs out, and `crates/kernel/bin` never
  called it, so the one kernel that boots handed the processor over only
  when a thread asked it to. Every program of the boot archive blocks on
  IPC or a notification, which is why nothing had shown it (D-133).

- Phase 12, the three capabilities everything above the kernel wants and
  the kernel did not have: time, randomness, and message interrupts. Four
  system calls, numbers forty-seven to fifty. `clock_now` answers the
  microseconds since the kernel started, computed from the ticks it counts
  and the rate it reports; the unit is the microsecond and the resolution
  is the tick, which at a thousand ticks a second is a millisecond, and the
  documentation says so rather than implying a precision the timer has not
  got. `notification_wait_until` is `notification_wait` with a deadline in
  that same scale, and answers zero bits when the deadline came first; the
  existing call is untouched (D-108). `random_bytes` answers the four words
  a stream cipher seed is, each drawn from `RDSEED` inside a retry bound,
  and `Unavailable` rather than a word the hardware did not give.
  `interrupt_create_msi` allocates one vector out of the space the I/O APIC
  lines are allocated from and answers the `Interrupt` handle, the message
  address, and the message data, so that a driver can program its device's
  MSI-X table itself. Two error codes carry them: `Unavailable` and
  `NoVector`.

- A deadline on the `BlockedNotification` state of `kernel-sched`: a plain
  word of microseconds in the thread entry, so that no kernel crate has to
  depend on `audhsos-time`, and one list ordered by it. The tick handler
  walks that list from the front and stops at the first deadline that has
  not passed, so a tick that wakes nobody costs one comparison. A thread
  signalled, suspended or killed before its deadline leaves the list in the
  call that changes its state, so an entry never outlives the wait it
  belongs to. The list is threaded through the thread entries the way the
  run queues are, and not held as an `IndexList` over them: a `Link` in no
  list is not zero, and the `Scheduler` lives in the one `static` that
  carries the object pools (D-131).

- `IndexList::insert_after` in `audhsos-collections`, the one operation the
  type was missing: it could push at either end and unlink anywhere, and
  the `Link` fields are private, so no caller could splice for it. An
  insert after `None` is a `push_front`, after the tail a `push_back`, and
  in the middle it links both neighbours; its ownership checks are those of
  `push_back`. This is the only change the phase makes to a finished crate.

- `kernel-hal-api` gains `trait Random` with a `ScriptedRandom` double, and
  `InterruptController` gains `allocate_msi` and `release_msi`. The
  `x86_64` adapter implements the first with `RDSEED` behind a `CPUID`
  check — a machine without the instruction raises an invalid opcode, and a
  kernel that found that out in an interrupt handler would have found it
  out too late — and the second from the local APIC's message region and
  the destination it already knows. The two raise the unsafe budget of
  `kernel-hal-x86_64` from 145 to 149 and its `asm!` budget from 28 to 30
  (D-132).

- Every vector of the message space has a gate in the interrupt descriptor
  table from the start. A message interrupt is routed by nobody: the device
  writes the vector itself, so a vector without a gate arrives as a general
  protection fault rather than as an interrupt. The plan of
  `kernel_x86_tables::vectors` names the space — `MSI_BASE` at 0x58,
  forty vectors, ending below the system call vector — so no message can
  alias a line and no line a message.

- The reference machine's CPU model is `qemu64,+rdrand,+rdseed`. `qemu64`
  carries neither flag, which was asked of QEMU through
  `query-cpu-model-expansion` and not assumed (D-110).

- The test image `clock` and the three user programs it runs:
  `clock_and_wait` reads the clock around a wait of fifty milliseconds that
  nothing but its deadline ends, `entropy` draws two seeds and reports
  whether they differ, and `msi_vector` takes a message interrupt, binds
  it, and reports the bit it woke with when the image raises the vector.
  Catalog 6.6.59 and 6.6.60.

### Changed

- `text-core`: an endchar component resolves its SID in one pass over the
  charset ranges, O(R) where it was O(G × R) (issue #482). FDSelect formats
  3 and 4 select by binary search, O(log R) where it was O(R) (issue #483).
  The charstring decoder and the DICT parser size the operand stack by
  format, 48 entries for CFF and 513 for CFF2; on 64-bit targets the CFF
  decoder state is 1,016 bytes where it was about 5 KiB (issue #484).

- `crypto-aead`: GHASH multiplies with three 64-bit carry-less products
  and one fixed reduction, where it ran 128 masked shift-and-reduce steps
  over `u128` per block (issue #46). The hash key and the accumulator are
  held bit-reversed, the order the shifts of a carry-less product assume,
  so `new` reverses the key, `block` reverses each input block and
  `finish` reverses the result back into the order of the standard. The
  Karatsuba split is 3 products of 64 steps each over `u64` words against
  128 steps over `u128`, and no memory access depends on the key or on the
  message, which is what the table-free form is for. Two regression tests
  pin the product to the bit-at-a-time form of NIST SP 800-38D,
  section 6.3, over 256 generated pairs and over the operand edges.

- `crypto-aead`: the AES-GCM tag mask rides a lane of the first group of a
  message (issue #47). The bitsliced cipher encrypts four lanes for the
  price of one, and the mask used to take a group of its own: the first
  group now holds counter blocks one to four, lane zero is the mask and
  the other three lanes are the keystream of the first three message
  blocks. A 100-byte record pays two cipher passes where it paid three.
  The hash key stays one pass per key, which `new` has no group to share
  with. Two regression tests seal every length from none to past two
  groups against the block-at-a-time definition and hold the keystream of
  a message to be a prefix of the keystream of a longer one.

- `crypto-hash`: `hkdf::expand` builds the keyed HMAC state once and
  clones it per block, where it called `Hmac::new` in every iteration
  (issue #48). Each call absorbs two padded blocks, so a 255-block
  expansion paid 510 compressions for a schedule that does not change. A
  regression test runs the longest expansion the construction allows
  against a reference that builds the schedule per block.

- `crypto-hash`: `Sha256::finish` and the SHA-512 core absorb the padding
  as one slice of zeros (issue #49). The run was one `absorb` call per
  zero byte, up to 63 or 127 of them with the buffer bookkeeping each
  time; `zeros_after` computes the count, which wraps into the next block
  when the buffer is already past the start of the length field. Four
  regression tests hold the count for every buffer state and every message
  length up to three blocks for SHA-256, SHA-384 and SHA-512 against an
  independent implementation.

- `crypto-ec`: ECDSA and Ed25519 verification run one chain of doublings
  for both scalars, by Shamir's trick (issue #50). `Point::mul_add` on the
  Jacobian curve and on Ed25519 adds `self`, `other`, or their sum at each
  position as the bit pair selects, so P-256 and P-384 take 256 and 384
  doublings where they took 512 and 768. Ed25519 checks `[s]B + [k](-A) =
  R`, the rearrangement of `[s]B = R + [k]A` that shares the chain, with
  `Point::negate` as the new inverse. Four regression tests hold the joint
  form to two separate chains across zero scalars, equal points and a
  point against its inverse.

- `crypto-bignum`: `Modulus` carries no `Copy`, and `ModpGroup` and
  `PublicKey` carry none because they embed it (issue #51). The type is a
  kibibyte wide whatever the modulus is, so a bare use copied the kibibyte
  and said nothing; `ModpGroup::new` held one such copy. A copy is now
  written `clone`, and three `compile_fail` doc tests hold the three
  types. `pow_secret` also writes its result where the base was, which
  drops one register of `MAX_BYTES` bytes from its frame.

### Fixed

- `text-core` (issue #481): a version 2.0 post glyph name that is empty or
  breaks the charset or 63-byte limit (`docs/microsoft/post.html:839`) clears
  `Post::names_valid` instead of failing `Post::parse`, so metrics, outline
  and instance parsing accept the face. Name-bound and count errors still fail.

- The four-processor `bench` image overran its 60 s limit on slower hosts
  inside `bench::machine_wait`. The cause is cell contention under QEMU TCG,
  not a lost wakeup: `processor()` read the local APIC ID over MMIO on every
  lock-wait spin, and QEMU serializes that MMIO on its global lock.
  `processor()` reads the GDT base with `sgdt` (D-195); `nothing_is_held`
  checks the owner word through `is_held_by` and waits for no cell; `sweep`
  borrows the memory only when a thread ended; APs keep no turn log. The
  image runs in about 29 s instead of 42 s.

- `kernel-hal-x86_64` audit findings (issues #87, #92, #95, #98, #103,
  #105, #108, #110):
  - #87: `testing::read_byte` and `testing::write_byte` are `unsafe fn` with
    a `# Safety` section; the test images call them in `unsafe` blocks.
  - #92: the crate builds with `--no-default-features` and with each of
    `debug-uart` and `test-exit` alone. `xtask lint` runs clippy on these
    three feature sets, listed in `policy::FEATURE_SETS`.
  - #95: section 4.5 of document 4 lists the `cpuid`, `rdseed` site and the
    application processor startup trampoline.
  - #98: `kernel_acpi::find_table` skips a table the window does not reach
    or whose header does not parse; `find_madt` and `find_mcfg` use it.
  - #103: the interrupt descriptor table is a `Preset` in `.bss`, filled in
    place. A second `install` returns `AlreadyInstalled` before it touches
    the global descriptor table or the task state segment.
  - #105: `bring_up` enables the local APIC before it reads the identifier;
    a QEMU smoke test compares both with a message interrupt's address.
  - #108: `Ports::new` and `DeviceAccess::new` are `unsafe fn`; `Ports` has
    a private field and no `Default`.
  - #110: the doc comment of `descriptors::address_of` names what it returns.
  - D-194 raises the unsafe budgets to 179 and 49.

- `text-core` shaping work (issues #485, #488, #490, #497): the
  `LayoutTable::apply` calls of one `layout` or `measure` call share one
  `shape::Budget` of 64 million operations; a hostile font multiplied the
  per-application limit by the number of candidate lines. One application
  may spend one million operations plus 64 per input glyph, and a lookup
  pass spends one operation per glyph instead of two, so a 65,536-glyph line
  runs 16 or more lookups. A context rule marks, scans and clears only the
  glyphs from its first match to its last match plus the glyphs its actions
  inserted, not the whole buffer. Lookup selection uses a 512-byte bitset in
  place of a 4 KiB `bool` array per feature stage.

- `user-sys-x86_64` (issues #99, #101, #102, #104, #106, #107, #109, #111,
  #112): an `Mmio` access at a misaligned address answers `None`; the bound
  is `user_rt::mmio::checked_offset`, tested on the host. `Mmio::window` is
  removed. The IPC buffer pointer takes exposed provenance. `write_line`
  without an endpoint refuses a line longer than the message area with
  `BufferTooSmall`. The panic handler of `program!` and of every program of
  `user-test-programs` executes `ud2`, so the thread stops in `Faulted`.
  The kernel starts a user thread with its stack top aligned down to 16 and
  `rsp + 8` a multiple of 16 (psABI 3.2.2, D-193). The safety policy row, the README
  and document 10 name the MMIO accessor and drop the count of forty-two
  wrappers.

- `driver-uart16550`: `read_byte` reads the line status once and returns
  `UartError::Line` with bits 1 to 4 when any is set. A parity error, a
  framing error or a break discards the byte at the top of the FIFO; an
  overrun keeps that byte, which SLLS597E page 37 states is valid. A break
  reached a console client as a typed 0. `read_bytes` drains at most
  `FIFO_DEPTH` bytes per call and returns `Received` with the discarded and
  overrun counts; the interrupt thread of `server-console` and
  `Console::take_from_controller` drain with it per interrupt. The interrupt
  thread took one byte per interrupt, with two FIFO slots free at trigger
  level 14. `Console::line_errors` counts the errors. The serving thread's
  transmit poll clears the error bits in the register, so `server-console`
  keeps the bits it reads in an atomic for the interrupt thread. `interrupt_pending` becomes `interrupt_source`, which
  decodes identification bits 3 to 0 into `InterruptSource`, because the
  read resets a pending THRE. `enable_receive_interrupt` is removed;
  `enable_interrupts(true, false)` writes the same value. Catalog 6.6.17
  names the two doubles the tests use. Issues #324, #328, #332, #334, #341.

- `kernel-sched`: `Scheduler::pick_next` applied one event, `Event::Preempt`,
  to the outgoing thread for both a slice that ran out and a loss of the
  processor to a higher priority, sent it to the tail of its queue, and handed
  the picked thread a whole slice, so every displacement rotated the queue and
  discarded the remaining ticks. A thread of higher priority that wakes once
  per timer tick therefore cut the run of each peer to one tick, whatever
  `DEFAULT_TIME_SLICE_TICKS` says. The event splits into `Event::SliceExpired`,
  which keeps the tail placement and the fresh slice, and `Event::Displaced`,
  which puts the thread at the head of its queue with the ticks it had; the
  pick refreshes a slice only when it is zero. D-191 records the change, with
  eight host tests over `pick_next` and `set_priority`. Issue #54.

- `kernel-ipc`: `cancel` marks the reply object of a `Wait::Reply` consumed.
  It cleared the caller's record alone, which `reply_caller` compares but
  `destroy_reply` does not, so the server closing its reply handle woke a
  caller that had stopped waiting for the answer. A caller suspended out of
  its call and blocked on another endpoint afterwards became ready while its
  wait links still chained it into that endpoint's queue, and a later send
  copied a message into a thread that was ready or running; a receive on a
  third endpoint after that put one thread's links in two queues. Catalog
  6.6.8 of document 6 carries the item.

- `crypto-hash`: the README stated the round constants and the initial
  values were generated from their definition in FIPS 180-4, while
  `sha256.rs` and `sha512.rs` hold them as literal arrays (issue #26).
  The README now states the tables, and `tests::constants` derives all
  168 of them — 24 initial words and 144 round constants — from the
  fractional parts of the square and cube roots of the first 80 primes.
  The derivation is integer arithmetic 256 bits wide, because the widest
  radicand is `409 * 2^192`, and finds each root bit by bit from the top
  in O(log n) products; a mistyped digit now fails a test.

- `crypto-hash`: `Sha256::update` counted bytes with `wrapping_add` and
  `Sha256::finish` multiplied by eight with `wrapping_mul`, so a message
  of 2^61 bytes or more padded with the bit length of a short message and
  produced that message's digest with no error (issue #27). The counter
  clamps at `MAX_MESSAGE_LEN`, the `2^61 - 1` bytes FIPS 180-4,
  section 1, defines SHA-256 for, so a message past the domain pads with
  a length no message inside it can pad with. The counter of SHA-512 and
  SHA-384 saturates at `u64::MAX` for the same reason; the domain of
  those two is wider than a 64-bit byte counter reaches, so the counter
  is their only bound. Two regression tests drive each counter to its
  bound.

- `xtask`: the Secure Shell interop run waited for `[init] started app-ssh`
  under one `E2E_TIMEOUT` of 180 seconds, which had to cover the firmware, the
  kernel and the fifteen programs up to it, eleven of them read off the scratch
  volume; the run in CI reached `app-net` and lost the budget there. The
  network server and `app-net` go in front of that line as checkpoints, each
  with a timeout to itself, as the TLS run already has (D-92).

- `xtask`: the `sshd` of that run wrote `PermitRootLogin no` and authenticates
  the account that started the check (D-146), so the run failed at `publickey`
  wherever that account is `root`, which a container of the cloud runner uses.
  The configuration now writes `PermitRootLogin prohibit-password` for `root`
  and keeps `no` for every other account; password and keyboard-interactive
  authentication stay off, so the directive admits the one public key alone.
  D-189 records the change, with two host tests over the text. The run as
  `root` also makes `/run/sshd`, which `sshd` under that account chroots into
  and a container does not carry, and `ssh::account` asks `id -un` where
  neither `USER` nor `LOGNAME` names an account.

- `kernel-objects`: `Slot<T>` held its occupant as `Option<Occupant<T>>`, whose
  `None` the compiler encodes in a niche of `T` wherever `T` has one, and every
  object type but `IoPortRange` has one. That `None` was a byte of value 2 at
  the niche's offset and not a zero, so an empty pool was not all zeros and
  `kernel_core::machine::MACHINE` landed in `.data`: the kernel image carried
  1.37 MiB of pool bytes the loader copies, against the `.bss` D-66 was decided
  to reach. A `#[repr(u32)]` enum with `Free` at discriminant zero replaces the
  `Option`, which fixes the tag's offset, forbids niche-filling it, and leaves
  the payload bytes unconstrained. `.data` falls from 1,437,728 to 11,016 bytes
  and `MACHINE` moves to the `.bss`. D-188 records the change. Two regression
  tests cover it: a host test holds that no slot of any pool hides its free tag
  in a niche, and the new check step `kernel-sections` reads the section table
  of the built kernel and refuses a `.data` above 64 KiB or a `.bss` below
  1 MiB.

- `crypto-bignum`: `write_be` filled `out`, wrote the low bytes of the
  result, and only then reported `OutputTooShort`, so `pow` and
  `pow_wide` left a truncated value in a buffer they had refused. The
  width of the result is now measured before a byte is written and a
  refused call leaves `out` as the caller passed it. `pow_secret` checks
  the width before the ladder and was not affected. A result narrower
  than the modulus still fits a buffer narrower than the modulus, which
  is what `crypto-rsa` passes for a key whose byte length is not a
  multiple of eight. Issue #28.

- `crypto-dh`: `ModpGroup::shared_secret` handed the peer's value to
  `pow_secret` as it arrived. A value of 513 bytes under a leading zero
  byte passes `check_public`, and `pow_secret` derives its limb count
  from the byte length and refused it as `TooWide`, which the caller read
  as `OutputTooShort`. The exponentiation now takes the value
  right-aligned in `MAX_BYTES` bytes, which is the form `check_public`
  already builds, so the two agree on what a value of the group is.
  Issue #23.

- `crypto-dh`: `shared_secret` returned `DegenerateSharedSecret` with the
  degenerate value still in `out`, and `public_value` returned
  `PublicValueOutOfRange` the same way, so a caller that ignored the
  result kept a value neither may be used. Both wipe `out` before they
  return, as `crypto-aead::open` does. Issue #29.

- `crypto-rng`: `ChaChaRng::fill` reseeded when a request was wider than
  the remaining budget and then served the whole request from one key, so
  a request of 2 MiB produced twice `RESEED_BYTES` under one key against
  what the crate documents. A request is now served in runs of at most
  the remaining budget with a reseed between them; a reseed that fails
  wipes the run already written. Issue #25.

- `crypto-rng`: `fill` reported `RngError::Exhausted` for the
  `MessageTooLong` of `apply_keystream`, a variant the scripted generator
  of the test doubles owns. A run is at most `RESEED_BYTES`, which is
  2^14 blocks, so `fill` now writes the keystream block by block and has
  no error of its own beyond a failing reseed. Issue #24.

- `kernel-hal-x86_64`: `enter_user_trampoline` ran `iretq` with every
  register but `rdi` as the kernel left it, because `switch` saves and
  restores only the six callee-saved registers. A new thread read the
  virtual address of its own kernel stack out of `rsi` and kernel data out
  of `rax`, `rcx`, `rdx` and `r8` to `r11` at its entry point. The
  trampoline now zeroes all fourteen; the clearing costs no kernel-to-kernel
  switch, which is why it stands there and not in `switch`. The user test
  image runs `entry_registers`, a program with a naked entry point that
  reports the bitwise or of the registers it started with. Issue #82.

- `kernel-hal-x86_64`: `PhysicalWindow` derived `Clone` and `Copy`, so safe
  code held two `&mut [u8; 4096]` over one physical frame: `frame_bytes_mut`
  and `FrameAccess::table_mut` are safe and rest on the exclusive borrow of
  one window, and a copy is a second value with no borrow relation to the
  first. The two derives are gone, `read_array` and `read_table` in `acpi`
  take `&PhysicalWindow`, and a compile-time assertion in the module fails
  if the type becomes `Copy` again. The contract of `PhysicalWindow::new`
  gains the clause the borrow cannot carry: no second window may hand out a
  reference to a frame this one hands out a reference to. Issue #85.

- `kernel-hal-x86_64`: the `cli` and `sti` blocks declared `options(nomem)`,
  which lets the compiler cache a global in a register across the block and
  move a load or a store to the other side of it. The release store of the
  borrow flag of a cell an interrupt handler also reaches could sink past
  the `sti` of `InterruptGuard::drop`, where a timer interrupt finds the cell
  busy, `acknowledge` returns without an end-of-interrupt, and the local APIC
  delivers nothing further at that priority. Both blocks now declare
  `options(nostack, preserves_flags)` and are full compiler barriers. R11 of
  document 4 and a check in `cargo xtask lint` keep `nomem` off both
  instructions. Issue #90.

- `kernel-mm`: `Mapper::unmap` flushed the page before `collect_empty_tables`
  cleared the parent entry of every empty table and released the table frame,
  against Intel SDM Vol. 3A, 5.10.4.2, which requires the invalidation after
  the write of an entry that references another paging structure. The
  processor could cache a still-present parent entry after the flush, and a
  later access walked the content of a frame the allocator had handed out
  again. The flush now follows the collection, on the error path as well.
  Issue #59.

- `text-raster`: the segment count of a quadratic came from
  `max(|start - control|, |end - control|)` rather than the curve's own second
  difference `start - 2*control + end`, so the polyline left the eighth of a
  device pixel D-181 states, by 0.248 px on `(0,0)-(60,0)-(0,1)`, and an
  ordinary curve took several times the segments it needs, eleven where two
  suffice on `(0,0)-(50,1)-(100,0)`. Two regression tests cover the tolerance
  and the count. The fix moved six golden images by 2 to 461 bytes, a largest
  step of 39 of 255 on antialiased edge pixels and no change of shape.

- `text-raster`: `gradient::extend` returned `Result<Option<Fixed>, _>` where
  every arm gives `Some`, which left `Gradient::sample` with an unreachable
  fallback to the first stop; `extend` returns `Result<Fixed, _>`.

- `text-raster`: `composite` computed `source.straight()` once per channel
  inside the blend loop although the same value sits one line above it, which
  cost nine 64-bit divisions per pixel of every blend-mode composite.

- `text-raster`: four defects a review of the new crate found, each with a
  regression test that fails without its fix. The normalization of a gradient
  compared the largest coordinate against a limit that halved with every shift
  instead of doubling, so any geometry above 128 units drove the shift to its
  maximum and every pixel to the last stop; COLR states a gradient in font
  units, so that was every real gradient. A gradient was built against a
  transform with the glyph box's corner taken out of it but evaluated at device
  coordinates, so a colour glyph whose box did not start at the surface origin
  read the gradient at the wrong place. The interpolation of an edge's x at a
  row boundary biased a half-tie by the sign of the denominator as well as the
  numerator, so an edge running one way rounded differently from the same edge
  running the other. The length of a second difference used checked products,
  so a curve beyond the arithmetic returned an error rather than taking the
  clamp D-181 states. The first two moved the golden images: the fifth base
  glyph of the COLRv1 fixture went from 139 inked pixels to 460, which is the
  difference between a scattering of edge pixels and the whole emoji.

### Changed

- `crypto-dh`: `ModpGroup::shared_secret` holds the peer's public value to
  the subgroup of order `(p-1)/2` as well as to the interval RFC 8268,
  section 4, requires (issue #30). For a safe prime that subgroup is the
  quadratic residues; a peer value of order `2q` is a non-residue, and
  `v^x` is a residue exactly when `x` is even, so keying from one handed
  the peer the low bit of this side's private exponent in the Legendre
  symbol of the shared secret. The check is `v^((p-1)/2) = 1`, one
  exponentiation with a public base and a public exponent — `pow_wide`
  and not the ladder — and it runs once per exchange, after the interval
  and after the output-width check. `DhError::PeerValueOutsideSubgroup`
  is the new refusal. `check_public` stays the document's interval and
  nothing more, and `public_value` does not pay the check: the generator
  of every group of RFC 3526 is a residue and every power of a residue is
  one. Four regression tests cover the refusal, the residues that pass,
  the order of the two checks, and an honest exchange.

- `crypto-dh`: the doc comment of `ModpGroup::new` and the README state
  that the caller vouches for the prime (issue #31). Construction judges
  the bytes against what the arithmetic needs — odd, normalized, narrow
  enough — and against nothing else, because deciding more costs a
  primality test of `p` and of `(p-1)/2` that this crate does not carry.
  The two arguments that rest on a safe prime are named where they are:
  the subgroup check, and the reading of `1 < v < p-1` as excluding every
  small subgroup. A regression test holds that `2^64 - 1`, odd and
  composite, is accepted.

  `ModpGroup::new` also holds the generator to `2 <= g < p-1`, the
  interval every public value of the group lies in. The doc comment
  argued the upper end away from the prime having a non-zero top limb,
  which is `2^63` for a prime of eight bytes and below the largest byte
  for a modulus of one limb; a modulus of three with a generator of 200
  was accepted, and `public_value` then reported `OutputTooShort`. A
  regression test covers the three generators that reach `p-1` for that
  modulus.

- D-183 supersedes D-175 in its mechanism: the gamma value corrects the colour
  channels around every blend rather than the coverage before it, because at
  γ = 2.2 and coverage 0.5 a blend in display space needs an alpha of 0.27 for
  black on white and 0.73 for white on black to reach the same result, so one
  coverage value would have to become two alphas, while a blend in linear light
  with alpha equal to coverage reaches it in both directions. The owner of the
  value, its default of 2.2 and the rule that `text-core` never holds it are
  unchanged.

- `text-demo` stays the throwaway D-177 to D-184 replace. Bringing it under the
  workspace checks — the policy table, the SPDX headers, `forbid(unsafe_code)`
  and two Clippy findings — was done on `main` in parallel by 05bf4e6, and the
  merge keeps that version.

- `fonts/`: layer 6 of both chains is `noto/emoji/Noto-COLRv1.ttf`, the COLRv1
  build of Noto Color Emoji 2.051, in place of the CBDT `NotoColorEmoji.ttf`
  (D-176, amending D-169). The vector build survives the fractional scaling
  factors this system allows; a bitmap strike does not. Remeasured over the new
  file: the layer maps 1499 code points and adds 1030, where the CBDT build
  mapped 1501, the two extra being U+0000 and U+000D and neither an emoji. Its
  em is 1024 rather than 2048 and it carries `glyf` outlines, so no font of
  `fonts/` holds a bitmap table any more. `Noto-COLRv1-noflags.ttf` was not
  taken, because it drops the 26 regional indicators and ten plane 15 code
  points, and `Noto-COLRv1-emojicompat.ttf` was not, because its extra table
  serves Android's downloadable font service.

- `text-core` drops `Run::baseline` (D-171). The field was `Fixed::ZERO` in
  `Default`, assigned nowhere, and serialized by `layout::encode`, so every
  consumer read a constant. This track places every run on one alphabetic
  baseline and reads no `BASE` table; `Line::baseline` remains the computed
  alphabetic coordinate of a line. The serialized layout stream loses the
  field and rises to `TEXT\x02`, because the version number denotes one record
  layout: version 1 carries the per-run baseline offset, version 2 does not.
  The mixed-script fixture digest becomes `937fa8061318a96c`.

- `text-core` names the `u16` the layout stream header carries after the
  magic: it is the major Unicode version of the property tables, which the
  generator now emits as `unicode::VERSION_MAJOR` from the same pinned
  `VERSION` the tables are built from, so it cannot go stale when Unicode 19
  lands (D-156). The byte stream is unchanged. The version byte selects the
  record layout; this word reports which property data produced the result.

- 10.15 states what the transport glue of Phase 15 has to do about the
  ring: `RING_CAPACITY` is 4072 bytes and a TLS record is up to 16640, so
  a record crosses in four passes at least, which is what
  `socket::Stream` already carries because the ring holds a byte stream
  and no record boundary.

- The documents record that the cryptography track waits on nothing: 11.14
  strikes the entropy row, which Phase 12 filled with `random_bytes` over
  `RDSEED`, and the transport row, which Phase 14 filled with `server-net`
  and the socket protocol, leaving step T8 and the trust-anchor conversion
  of D-42 as the unwritten parts. The `audhsos-der` rows of 11.3 and 11.12
  name `audhsos-time` as the dependency it has, and `ClientConfig::now`
  says where a caller gets the value rather than that this system has no
  clock.

### Fixed

- `text-core`: `Glyf::outline_instance` accepts a static face (D-170). It
  parsed `fvar` as its first statement and returned `MissingTable` for every
  face without one, so the documented calling pattern — take
  `Run::coordinates()` from the resolver and pass it on — could not render
  Noto Sans Regular or any other static glyf face. An absent `fvar` now means
  zero axes: an empty coordinate slice decodes the same outline as `outline`,
  a nonempty one returns `InvalidTable`. `layout::line` drops the static-face
  branch it carried to work around this.

- PCI inspection uses read-only BAR decoding. `app-lspci` no longer disables
  active disk MMIO decoding while probing sizes, which dropped notifications
  and blocked system startup during E2E tests (D-165).

- `audhsos-tls`: a chain that reaches an anchor and carries the wrong name
  is `bad_certificate` and no longer `unknown_ca`. RFC 8446, section 6.2
  gives `unknown_ca` one meaning — no anchor was found — and a caller that
  reads the alert could not tell a certificate for another host from a
  chain it does not trust. The same moves `NotForServerAuthentication`,
  which is also a property of the certificate and not of the authority.

- `audhsos-ssh`: a global request that arrives while a key exchange runs
  is answered after the new keys are in use. `SSH_MSG_REQUEST_FAILURE` is
  82, which RFC 4253, section 9, keeps off the wire between
  `SSH_MSG_KEXINIT` and `SSH_MSG_NEWKEYS`; the client sent it at once and
  a peer that enforces the rule would have disconnected. `Rekey::may_send`
  existed for this and was called nowhere.

- `user-programs`: `socket::Stream::connect` and `socket::Listener::accept`
  close what they made before they answer an error. A connect that was
  refused or ran out of time left the window mapped and the socket open in
  `server-net`, so the next connect at the same address was refused by the
  kernel for a range the program believed it had given up; an accept that
  failed took the only record of the listening socket with it and the port
  stayed taken. `Stream::close` now takes the window back even where the
  close request never reached the server.

- `audhsos-abi`: `Error::Unavailable` carries a message that fits every
  caller. It read "the hardware source would not deliver inside its retry
  bound", which describes `random_bytes` alone, so a boot where the file
  system server could not serve reported five programs failing on an
  entropy message. The wall clock, the file system server, the network
  server, a device and a refused connection answer the same code; the
  message names none of them, and a test of 6.6.6 holds it there.

- Document 13 dates its table of what is missing: the seven rows it marks
  missing were built in Phases 12 to 14, and the opening paragraph says
  so in the tense the state deserves.

- `audhsos-ssh`: a global request the peer makes of the connection
  (RFC 4254, section 4) no longer ends the connection. This client offers
  nothing a peer can ask of it, so the answer is
  `SSH_MSG_REQUEST_FAILURE` where a reply was asked for and nothing where
  it was not. OpenSSH sends `hostkeys-00@openssh.com` as such a request
  as soon as it has authenticated a client, which is what the handshake
  against a live server found.

- A switch out of a thread that holds one of the kernel's cells leaves that
  cell borrowed by a thread that is no longer running, and nothing gets it
  back. `task::run` refuses to switch from there now, as the test harness
  has refused since the `ipc` image wedged on it about one run in six: a
  tick that finds a cell held switches nobody, and the next one tries a
  millisecond later. The kernel checks three cells where the harness checks
  two, and the console is the one this found. `task::start` writes
  `root task at ...` once the root task is ready, so a tick between the
  borrow of the console and the end of that line switched into the root
  task and left the console held for good: the machine ran on, and every
  line it had left to say — the servers' own, a fault, a panic — went
  nowhere. Four of nine end-to-end runs stopped saying anything at that
  line, which from outside is indistinguishable from a machine that has
  stopped (D-133).

### Fixed

- The network server no longer loses a pool buffer when the stack refuses
  the call it travelled into: the port is asked about first, through the
  new `Stack::is_bound` and `Stack::listens_on`, and a destination this
  host has no address for is refused before a window pair leaves the pool.
  A `UdpBind` or `TcpListen` on a port that is held answers `AddressInUse`.

- `push` leaves the outbound ring alone while a connection is not open, so
  what a client writes between `TcpConnect` and the handshake goes when the
  connection opens instead of being dropped; `TcpShutdown` moves what the
  ring holds into the connection before the `FIN`.

- A datagram is whole or it is not delivered: `UdpSendTo` refuses a `len`
  above one datagram of the link rather than sending part of it and leaving
  the rest to prefix the next one, and a datagram that arrives goes into
  the ring at its whole length.

- The rings of a socket slot stay with the client they were first given to
  until the server learns that client is gone, and both rings are emptied
  before they are handed out. A closed client could otherwise read and
  write the socket of whoever took the slot next.

- A second `Resolve` with another name while one runs answers `Busy`
  instead of the running name's addresses.

- The socket number of a slot handed out more than sixty-five thousand
  times names that slot again: the count the slot holds is kept inside the
  sixteen bits the number carries.

- The network driver puts every receive buffer back when a used element
  refuses, so eight refusals no longer leave the receive queue empty and
  the server deaf.

### Changed

- D-145: every thread of a program gets sixty-four pages of stack, not
  thirty-two. `Server` of `server-net` is twenty-nine kibibytes, `main`
  holds one and `Server::new` holds two more while it builds one, which
  reached the last mapped page of the old stack: the network server
  faulted between the line that reports the device and its first poll.

- A fuzzing run of more than one worker is one orchestrator process and N
  workers, where it was N independent engines over one corpus directory.
  Loading a corpus means running every file in it to learn what it
  reaches, so the old shape paid the whole corpus on every core before it
  mutated anything. The orchestrator reads the corpus once, deals the
  files round robin, keeps the pool, and draws the seeds; a worker
  mutates, runs, and says what it reached. The draw stays with the pool
  because it weights an input by the features it owns times its place,
  which no process that sees a part of the corpus can compute. What a
  worker needs to answer whether an input reached anything is the
  coverage table alone, which it is handed once after the load; it keeps
  only the features that table lets it claim, so the pipe carries nothing
  for the inputs that reach nothing. Measured on four cores over 6,925
  `jrs_backend` inputs with a budget of 120 seconds: loading went from
  113-129 seconds of that budget to 34, and the run from 48,056
  executions across four processes to 799,868, which is 394 executions a
  second against 6,665. `-workers` is implemented rather than refused, and
  the fleet it asks for is never larger than the machine has cores, which
  the run says when it gives fewer than were asked for; `-fuzz_worker` is
  this engine's own flag for a worker process. `-jobs` and `-fork` stay
  refused (D-147).

- `Interrupt::line` is an `Option<u8>`: a message interrupt has no line at
  any controller the kernel could mask. `interrupt_ack` on such an object
  clears the outstanding flag and touches no hardware, because the mask bit
  lies in the device's own table, which is mapped in the driver and not in
  the kernel; a device that raises interrupts faster than its driver
  services them is quieted by its driver (D-111). The vector of such an
  object goes back to the space when the last handle to it closes.

- `ioport_write_string`, the forty-sixth system call: a run of bytes in the
  message area to one I/O port, checked against the same `IoPortRange`
  capability at width one that `ioport_write` is checked against. The
  payload words are little-endian, so the area read as bytes is the run in
  order and the kernel copies nothing. It exists because every register
  access of a userland driver is a system call, so a console line written a
  byte at a time cost one call a byte whatever else was done (D-129).

- Phase 11, the graphical demonstration: `app-canvas`, which is a
  host-tested logic crate under `crates/user/apps/canvas` and a binary of
  `user-programs` around it, as D-97 has every program of the userland
  be. The logic keeps a pointer position clamped to the screen, joins one
  position to the next with a Bresenham segment while button 0 is held,
  writes the characters of the `us` layout at a text cursor that wraps at
  both edges, and puts the background back on the escape key; the binary
  is the loop that maps the surface and the ring, presents the damage of
  each event, and sends `SetCursor` after every pointer event. The root
  task starts it with both badged capabilities, and it is the eleventh
  program of the boot archive.
- The three end-to-end tests of catalog 6.6.29's combined item.
  `canvas_cursor` moves the pointer twice and checks, in a picture of the
  screen taken after each step, that every pixel of the sprite is what
  `server-display::cursor::pixel_of` says it should be and that the place
  the sprite left carries the background again. `canvas_stroke` holds the
  button down over a segment and checks that the pen stands somewhere
  across every step of its longer axis. `canvas_text` types three
  characters and checks each against the glyph table pixel for pixel.
  Each looks only where the canvas said on the console that it drew, so
  the runner assumes no position and no resolution. All three run after
  the program that listens has ended, so what they inject is no part of
  what that one is checked against, and they drive the machine over the
  monitor connection that is already open, because it serves one client
  at a time.
- `Session::wait_for_another` in the xtask: `wait_for` is satisfied by a
  line that arrived before the wait began, which for a line the canvas
  repeats is every earlier event. The three tests wait for the next one.
- `user-proto` re-exports the button constants of `driver-i8042` beside
  the event types, so the driver, the server, and every client name the
  button that draws by one constant. `server-display` makes
  `cursor::pixel_of` public for the reason the tests above give.

- The JPEG standards, under a new `docs/itu/` and a new `docs/cipa/`,
  each fetched twice and recorded with its checksum. JPEG answers in two
  documents what is usually asked as one question. ITU-T T.81 |
  ISO/IEC 10918-1 is the entropy-coded stream: the markers of Annex B,
  the Huffman and arithmetic coders of Annexes C and D, the four modes of
  operation, the example tables of Annex K. It states nothing that makes
  a stream a file, so a decoder implementing it alone cannot tell whether
  the three components it decoded are YCbCr or RGB. ITU-T T.871 |
  ISO/IEC 10918-5 is the file: eighteen pages for the `APP0` segment, the
  density, the thumbnail, and the colour space T.81 leaves unstated.
  Beside them ITU-T T.84 | ISO/IEC 10918-3 for SPIFF, the second file
  format, which claims the `APP8` marker, and the C-Cube JFIF 1.02 paper
  the text of T.871 formalizes.

  `docs/cipa/` holds Exif 3.0, CIPA DC-008-Translation-2023, because a
  JPEG file on a disk is usually not the file T.871 describes: a camera
  writes `APP1` with a TIFF Rev. 6.0 structure in it. `Orientation` is a
  tag there and appears in neither ITU document, so a decoder reading
  only those displays a large share of photographs rotated ninety degrees
  while being right about every byte it read.

  `docpdf` needs nothing: its `spec/` section is for the standards kept
  as HTML, these are PDFs and are passed over, and the two READMEs land
  in `other/` beside the one from `docs/pcisig/`.

- Document 14, *Secure Shell as a Client*, and D-123, which admits it:
  Secure Shell enters this project as a client, document 14 is its
  design, and it is track S of the roadmap with steps S1 to S8. It is a
  client and not a server, because a server needs a process server, a
  file system, user accounts and a pseudo-terminal, and this system has
  none of the four. The algorithm set it offers needs no cryptographic
  primitive that does not already exist: `curve25519-sha256` and
  `diffie-hellman-group14-sha256` for the key exchange, `ssh-ed25519` for
  the host key and for `publickey` authentication, and
  `chacha20-poly1305@openssh.com` as the cipher, which carries its own
  integrity so that no MAC is negotiated. What it refuses is written out
  with a reason each, in the form D-114 uses, and three of the refusals
  — `ssh-dss`, `3des-cbc` and `hmac-sha1` — are REQUIRED by RFC 4253 and
  are a deliberate departure that the interop test is what measures. Three
  things D-123 does not settle and says so: where the specification of a
  cipher that has no RFC is kept, how a host key is trusted on a system
  with no writable storage, and where the client's private key comes
  from. Each is a precondition of one step rather than of the track. And
  one difference from the TLS track decides the shape of its testing: no
  document publishes a complete SSH handshake with the keys that made it,
  so there is no RFC 8448 to replay and the only check from outside is a
  live OpenSSH.

- `crypto-dh`, finite-field Diffie-Hellman over a MODP group, and the
  constant-time modular exponentiation in `crypto-bignum` it stands on.
  RFC 9142, table 12, makes `diffie-hellman-group14-sha256` the single
  MUST of SSH key exchange, and it is the 2048-bit MODP group of
  RFC 3526, section 3, with SHA-256. What was missing was not the
  arithmetic but a place to put a secret exponent: `Modulus::pow` and
  `Modulus::pow_wide` are left-to-right square-and-multiply and branch on
  every bit of the exponent, which for a Diffie-Hellman private value is
  the whole secret. `Modulus::pow_secret` is a Montgomery ladder over the
  full length of the exponent buffer — eight rounds per byte whatever the
  bytes are, one squaring and one multiplication in each, and a masked
  exchange of the two working values rather than a branch — and
  `limbs::montgomery_secret` gives it products whose final subtraction is
  masked rather than conditional. Measured on the 2048-bit group at 256
  bits of exponent, the old path runs between five microseconds and eight
  hundred depending on the exponent; the new one runs at eight hundred
  for all of them. `ModpGroup` above it holds the prime and the
  generator, derives a public value, derives a shared secret, and refuses
  a peer value outside the open interval `1 < v < p-1` that RFC 8268,
  section 4, prescribes after correcting RFC 4253, section 8. The prime
  is transcribed from RFC 3526 and checked in the tests against a second
  transcription of the same rows. What is not here is the SSH method:
  the two messages, the exchange hash, and the negotiation.
- `cargo xtask test-ext`, which brings the external conformance suites under
  `docs/test-ext/` to the revision the policy table `EXTERNAL_SUITES` pins:
  it creates the checkout, fetches that revision without its history where the
  server allows it, checks it out detached, and reads back what landed. It is
  idempotent, refuses a foreign directory and a checkout with uncommitted
  changes instead of discarding either, and `--status` reports the state of
  every suite without the network. It is the only subcommand that uses the
  network and is never a step of `check`. `docs/test-ext/README.md` records
  the suite, its revision, its terms and who runs it.

- Array.flat/flatMap with an explicit depth-first frame stack, same-realm species,
  hole skipping, top-level-only mapping and observable getter mutations. Frames
  share a cumulative nesting quota across reentry; cycles remain fuel/frame bounded
  without recursive Rust traversal. Model/reference, GC, depth and quota tests plus
  source fuzz seeds cover the new implementation.

- Array.toReversed/with/toSpliced with ordinary data-property results, dense
  hole materialization, source-order reads and omitted replacement/removal getters.
  53-bit generic input arithmetic retains 32-bit Array result limits and normal
  resource bounds. All 136 focused Test262 variants pass; sparse model/reference,
  getter mutation, metadata, GC and quota tests plus a source fuzz seed are included.

- Array.toSorted with read-through-hole semantics and ordinary own result
  properties, sharing stable merge passes with the now 53-bit generic sort path.
  Comparator/length order, snapshot mutations, partial writes, GC, resource and
  stable sparse-model tests cover both methods. Mutable method metadata and an
  alternating before/after performance comparison are included.

- Full 53-bit Array iterator index slots and live array-like length conversion,
  retaining length/element-error and reentrant-next ordering. Iterator methods
  have mutable cached intrinsic metadata and stable values/@@iterator aliases.
  Internal boundary tests, GC/reentrancy cases and generated mutation comparisons
  cover the implementation; TypedArray and general iterator-helper support is open.

- Mutable Array constructor static properties and Symbol.species, with traced
  Function metadata. Generic Array.of honors constructor receivers and final
  length writes. Array.from supports iterable/array-like inputs, ordered mapper
  validation, cached iterator acquisition, closing on mapper/definition errors,
  hole materialization and GC-safe bounded execution. Original focused tests and
  250 generated sparse factory comparisons exercise the shared paths.

- String Symbol.replace dispatch and two-phase RegExp Symbol.replace, retaining
  actual exec result identities before capture/group conversion and callbacks.
  Shared substitution handles numeric/named custom captures, dollar/prefix/suffix
  tokens and malformed named tokens with bounded scans. Tests cover aliasing,
  overlap, hook order, GC and resource limits; the Thompson matcher is unchanged.

- String Symbol.split dispatch and species-aware RegExp Symbol.split with
  ordered construction/limit hooks, capture identity and dynamic exec. A guarded
  Thompson fast path merges only hook-free failed sticky starts; custom and mutated
  splitters retain observable steps. Tests cover Unicode custom advancement,
  reentry, GC, quotas, metadata and 400 generated reference cases.

- RegExp Symbol.match/Symbol.search and String match/search hook dispatch, with
  shared dynamic exec validation, same-value lastIndex restoration, flags-string
  snapshots and UTF-16 empty-match advancement. RegExpCreate fallback is distinct
  from the public constructor path. GC, mutation, exception, metadata and resource
  regression tests preserve the existing bounded Thompson-only matcher policy.

- RegExp constructor/prototype identity, mutable intrinsic metadata, branded
  source/flag getters, generic flags/toString and test's overridden-exec protocol.
  Constructor Call/new, IsRegExp hooks, original-slot copying, newTarget order,
  subclassing and Object.toString branding are implemented without changing the
  Thompson matcher. LastIndex conversion and quota-bounded source rendering have
  regression/GC tests; unsupported pattern features remain explicit failures.

- Same-realm Array species support for map/filter/slice and full 53-bit generic
  indexing for callback iteration, push/pop/join/indexOf/includes/concat. Mutable
  Function metadata covers these methods; Math has its required toStringTag.
  Species mutation/aliasing, hole preservation, strict partial writes, wide index,
  GC and fatal-fuel tests cover the extended paths. Sort/iterator widening and
  Proxy/cross-realm integration remain open.

- Nine original JavaScript WPT timer files verified at the pinned revision
  (combined selected run: 34 files / 198 subtests). Timer nesting no longer leaks
  into Promise/microtask checkpoints, and the shell runner respects single_test
  and test-requested explicit_done completion. Regression fixtures reject missing
  and late failing completion instead of accepting premature done calls.

- Optional jrs timeout/interval tasks and AbortSignal.timeout with explicit host
  active-time clock, one-task Realm pumping, microtask checkpoints, nested timer
  clamping, cancellation, string compilation policy and resource limits.
  Reusable `crates/timer-queue` supplies stable bounded deadlines and independent
  model/fuzz validation. The original WPT Abort timer files now pass (selected
  run: 25 files / 186 subtests); full browser lifecycle/realm integration is open.

- Noncoercing Number.isFinite/isInteger/isNaN/isSafeInteger with mutable
  intrinsic metadata. Integer classification uses exponent/fraction bits and
  preserves signed-zero/large-integer semantics. All 68 focused Test262 variants
  pass; generated binary64, no-coercion, GC and metadata tests are included.

- Global and Number.parseInt/parseFloat with shared mutable Function identity,
  ordered hooks, prefix scanning, signed zero and fuel accounting. Number
  constructor properties have traced mutable storage. `crates/math` gains an
  allocation-free 1024-bit radix integer accumulator with one final nearest-even
  binary64 rounding, also used for source literals and Number string conversion.
  This fixes double-rounding in large nondecimal inputs. Unit/reference tests
  and expanded math/source fuzzing cover rounding, metadata, hooks and quotas.

- Generic Array.splice with 53-bit receiver indices, shared same-realm
  ArraySpeciesCreate, hole-preserving deleted results and overlap-safe ordered
  shifts. Strict writes/deletions retain observable partial mutations on
  exceptions; loops consume fuel and native temporaries remain GC-rooted.
  Sparse model, species, property-order, wide-index and quota tests plus a
  source fuzz seed cover the implementation.

- Generic Array.at/find/findIndex/findLast/findLastIndex with full 53-bit
  array-like lengths, unconditional hole/getter visits, snapshot iteration
  ranges and original-value returns. Mutable native Function objects dispatch
  predicate bodies through bounded VM frames. Conversion, mutation, GC,
  exception, callback-reentry and fatal resource tests plus a fuzz seed are
  included; splice, Proxy and TypedArray-dependent cases remain open.

- Generic Array.fill/copyWithin with shared 53-bit length/index helpers,
  overlap-aware copy direction, hole deletion, observable strict writes and
  fuel limits. Array.prototype Symbol.unscopables now has the draft-required
  null-prototype record. Sparse model, getter/setter/GC, mutation-order and
  quota tests cover both methods; Proxy/TypedArray integration remains open.

- Generic Array.reverse/lastIndexOf with hole/inherited-property semantics,
  observable mutation order and 53-bit array-like indices under fuel limits.
  Object.values/entries have mutable native Function metadata; the Object
  constructor now has traced mutable static-property storage. Eight Number
  constants are supplied, and empty indexOf/includes skip fromIndex coercion.
  Sparse model, getter/GC, mutation and resource-limit tests are included.

- Independent `crates/regex-bt` bounded iterative backtracking VM, explicitly
  authorized separately from the unchanged Thompson engine. Shared regex syntax
  profiles/classes/assertions avoid a second parser. Decimal backreferences,
  atomic lookahead/lookbehind and nullable quantifiers use quotas for work,
  register snapshots and explicit stacks. Dedicated regex_bt fuzzing and
  differential tests are included; no automatic jrs engine switch is introduced.

- Realm-local AsyncFunction constructor/prototype and dynamic async construction,
  sharing the existing bounded compiler, Promise jobs and Await machinery.
  Async forms use the correct prototype; constructor metadata, source text,
  bound/subclass/Reflect construction and default-parameter rejection are tested.
  Native Function ancestor enumeration no longer rejects its ordinary metadata.
  Cross-realm fallback, generators and full conformance remain open.

- In-place Number/Number arithmetic/comparison dispatch, with exact generic-path
  differential tests and unchanged fuel/stack/hook semantics. A reproducible
  three-workload benchmark script and raw before/after samples record median
  execution-time reductions of 9.6–15.3% on the development host. These are local
  interpreter microbenchmarks, not proof of competitive whole-runtime speed.

- Exact Function.prototype.toString source preservation for implemented function,
  arrow, method/accessor and class grammar. Shared original-source backing plus
  token-end ranges preserves comments and line endings without quadratic nested
  copies; output conversion remains quota/fuel bounded. Dynamic fragment source
  and closures survive GC/realm turns. toString itself now has mutable native
  Function metadata. Unsupported generator/private/Proxy syntax remains open.

- Bound function construction with iterative argument-group flattening,
  newTarget substitution and explicit script-constructor frames. bind captures
  the target prototype before metadata hooks and uses a mutable native Function.
  Symbol.hasInstance/default instanceof semantics now include custom handlers
  and bound delegation with shared fuel and GC roots. Object.prototype.constructor
  is supplied. Proxy/cross-realm/full conformance and speed acceptance remain open.

- Normal dynamic Function constructor with independently parsed parameter/body
  fragments, global environments, subclass construction, retained synthetic source
  and an embedding compilation-policy hook. Reflect.apply/construct use real VM
  invocation and bounded array-like arguments. Function prototype metadata and
  shared restricted accessors are added; deleted function properties stay deleted.
  Generator/async dynamic constructors, other Reflect methods and full conformance
  remain open; all code remains dependency-free.

- Independent `crates/utf16` bounded KMP search/code-point traversal and
  utf16_search fuzz target. jrs basic String indexing, searching, slicing,
  concat, repeat, padding, trimming and well-formed UTF-16 methods now use
  ordinary mutable Function objects, observable conversions and shared quotas.
  String split/replace share the linear search core; Arguments toString branding
  is corrected. Unicode case/normalization/Intl and full conformance remain open.

- Allocation-free `crates/math` binary64 power kernel and independent math_pow
  fuzz target, without libm or external dependencies. jrs Math.pow, **, **= and
  comma expressions now follow precedence/coercion rules; numeric left conversion
  errors precede right conversion hooks. All 56 original Math.pow variants pass;
  loading the original propertyHelper.js raises JSON passes to 272/330 variants.
  Transcendental rounding is implementation-approximated, not globally proven
  correctly rounded; full Test262/WPT and competitive speed remain open.

- jrs same-realm `$262.evalScript` and embedding callback for synchronous global
  Script execution. Nested Script frames preserve GC roots and completion
  boundaries, defer jobs and share fuel/frame/binding limits. Global declaration
  conflict precedence and global-arrow new.target validation are corrected.
  Object.prototype.propertyIsEnumerable/isPrototypeOf and inherited native
  constructor property lookup are implemented. Direct/indirect eval, multiple
  realms and complete Test262/WPT acceptance remain open.

- Dependency-free Test262 diagnostic runner with whole-checkout discovery,
  original harness caching, fresh realms, strict/non-strict/raw variants,
  phase-aware runtime negatives and async completion accounting. Missing
  modules/host capabilities and unproven parse negatives are not passes.
  Reusable compiled Script API and explicit test-host GC/ToString-print functions
  support it. RegExp implementation restrictions are fatal Unsupported errors,
  not SyntaxError. JSON methods now have ordinary mutable native Function
  identities; focused JSON Test262 results improve from 226 to 234 passing
  variants out of 330. Complete Test262/WPT and competitive speed remain open.

- jrs AbortController/AbortSignal, reason/throwIfAborted, static abort/any and
  onabort over the standalone event adapter. Source/dependent links are weak;
  observed pending dependents, callbacks and reasons are GC-protected. Abort
  algorithms remove listener IDs before trusted abort events. Two original WPT
  files add 27 subtests (selected combined run: 22 files / 167 subtests;
  prior documented total corrected by summing individual file reports).
  Timer tasks, Date and iframe-dependent abort tests remain failures. Full WPT
  and the newly required complete local Test262 suite remain unfulfilled.

- Independent dependency-free `crates/json` UTF-16 parser/quoting core, flat
  source-range arena and `json_codec` fuzz target. jrs now implements JSON
  parse/stringify with reviver source contexts, replacer/toJSON hooks, rawJSON
  branding, bounded streaming output and GC-safe traversal. The unchanged
  passive-listener WPT passes five subtests: selected acceptance is now
  20 files / 141 subtests, not full WPT. BigInt/Proxy and
  browser DOM/Window integration remain open.

- `jrs` call/constructor/super argument spread and array literal spread through
  the iterator protocol. Expanded arguments use the bounded VM operand stack;
  fixed-arity calls retain their original path. Await/GC, elisions, iterator
  failures and constructor lookup order have regression tests. The unchanged
  EventTarget-constructible WPT now passes all three subtests, bringing selected
  acceptance to 19 files / 135 subtests. Object spread and full WPT remain open.

- Independent `crates/event-target` listener/flag core and event_target fuzz model,
  plus opt-in jrs Event/CustomEvent/EventTarget/DOMException adapters. Per-phase
  ID snapshots, once/passive listeners, cancellation, reentry, callback objects,
  exception reporting and GC roots are tested. Five additional original DOM WPT
  files pass (21 subtests); selected combined acceptance is 18 files / 133 subtests.
  Window/tree event tests remain explicit failures; later
  entries above record spread, JSON and abort progress.

- `jrs` opt-in queueMicrotask host function, shared Promise FIFO scheduling,
  explicit Rust enqueue/checkpoint and separate host exception reporting.
  Array.concat supplies species/spreadability/hole semantics needed by the
  unchanged WPT callback harness. The selected WPT run now passes 13 files /
  112 subtests; ErrorEvents, MutationObservers and cross-realm microtask reporting
  remain failures, not acceptance passes. Host references are recorded under
  docs/whatwg; no external software dependency was introduced.

- `jrs` checked host-function and callback API: Realm can install explicit host
  capabilities, create/read/write objects and descriptors, perform fallible
  conversions and call retained JavaScript functions in later host turns.
  Ownership/generation/kind checks reject foreign or stale values; host-invalid
  return/throw values fail execution. Retention is bounded and indexed by handle,
  with explicit release. This is infrastructure for event hosts, not a browser.

- `jrs::Realm` persistent single-realm evaluation and CLI `--realm FILE...`.
  Independent scripts share globals, lexical bindings, closures, intrinsics and
  pending async continuations; each has its own compilation/declaration boundary
  and Promise checkpoint. Cumulative quotas and retained-result GC roots are
  explicit. The WPT shell runner no longer concatenates sources; the same twelve
  original files pass with separate script boundaries. Multi-realm browser host
  facilities and full WPT acceptance remain open.

- `jrs` generic Promise capabilities and Symbol.species selection for then/finally;
  resolve/reject/withResolvers/combinators support custom constructors and actual
  capability resolver functions. Resolver exceptions, getter order, repeated
  executor calls, iteration closing and GC roots are covered. All 12 selected
  original WPT Builtin tests pass (106 subtests). Expanded frame-document probes
  still fail on missing onload/document, so full WPT/browser acceptance is open.

- `jrs` class declarations/expressions, strict instance/static/computed methods,
  accessors, inheritance/default constructors, derived this initialization,
  new.target and super calls/property receivers. Home objects and shared derived
  this cells are traced, including arrow closures. Direct constructor calls use
  VM frames; super/native construction is reentry-bounded. The original WPT
  Promise-subclassing file now executes and passes its basic constructor test;
  the seven constructor/species-operation tests remain failures.

- `jrs` synchronous Symbol.iterator protocol, cached next/done/value processing,
  Array keys/values/entries and String iterators, and iterable arguments objects.
  Dedicated iterator cleanup handlers integrate IteratorClose with break, return,
  throw, binding patterns and nested finally. Promise combinators and WeakMap
  now consume user iterables; iterator records are traced through async suspension.
  Next failures, getter ordering, reentry, close errors, GC and fuel are tested.

- `jrs` Symbol values, registry, well-known symbols, wrappers, separate traced
  Symbol properties, descriptors/integrity operations and getOwnPropertySymbols.
  Symbol.toPrimitive and Symbol.toStringTag execute real inherited hooks;
  non-registered Symbol WeakMap keys use ephemeron GC. The original WeakMap WPT
  file now passes all 20 subtests, bringing the selected shell run to 11/12 files
  and 99 passing subtests. Class/Promise-subclassing and full WPT remain open.

- `jrs` WeakMap storage and methods with O(log n) identity lookup, array-entry
  construction, getOrInsert/Computed, a global entry quota and ephemeron GC.
  Key-indexed activation handles cyclic/indirect dependencies without repeated
  whole-heap scans; collector work consumes VM fuel. Generated reachability
  tests audit the collector. Original WPT WeakMap.prototype-properties advances
  to 19/20 passing subtests; Symbol.toStringTag remains an explicit gap.

- `jrs` primitive wrappers/prototypes for Boolean, Number and String; sloppy
  `this` boxing, primitive accessor receivers, virtual immutable UTF-16 string
  properties, boxed array-like operations, Math constants and regex split.
  The unchanged WPT Array.prototype.join-order file now passes 51 subtests;
  the selected 12-file shell run reaches 10 passing files / 79 passing subtests.
  Class/Promise-subclassing, WeakMap and full WPT/browser acceptance remain open.

- `jrs` selected WPT shell runner with original harness callbacks and strict
  failure/completion accounting; internal HTML extraction, no external library.
  At pinned WPT revision `7926f3ca1cd9f7f1df88db0bb0cee14f278a559b`, nine of
  twelve selected Builtin files pass; primitive prototypes, class syntax and
  WeakMap still fail the remaining files. This is not full WPT/browser acceptance.
  Single-character lookahead compiles to a bounded Thompson predicate without
  backtracking. Runtime additions include arguments mapping, apply/bind, Error
  intrinsics, UTF-16 split/replace, stable merge sort, and Object.create descriptor
  lists/Object.defineProperties. Regression tests cover callbacks, GC, ordering,
  failures and quotas; runtime compatibility and competitive speed remain open.

- `jrs` Promise jobs and async functions: synchronous executors, FIFO reactions,
  thenable adoption with a shared resolve/reject latch, explicit await frame
  suspension, async arrows/methods, rejection propagation and finally across
  suspension. Promise all/allSettled/race use the supported array/string
  iteration. Jobs, reactions and suspended memory share explicit quotas;
  collected suspended cycles release their quota. The host receives unhandled
  rejections after the checkpoint; the default policy fails the run.

- `jrs` frontend/runtime progression: untagged nested template literals,
  ordinary `instanceof`, default/rest parameters with parameter TDZ and
  separate default/body environments, switch/fallthrough, for-in enumeration,
  array/string for-of with nested array declaration patterns, and
  Object.entries/values. The original WPT harness now tokenizes and reaches
  the async-function parser gap; no WPT suite pass is claimed.

- `audhsos-regex` in its dedicated `crates/regex/` directory: prioritized
  Thompson NFA over UTF-16 code units, no backtracking fallback or external
  dependencies. Independent compile/match/capture limits, state-visit-bound
  tests and the `regex_nfa` fuzz target make the core separately auditable.
  `jrs` uses the core for its initial RegExp literals, exec/test, indices and
  string match/search adapter. Unsupported constructs fail explicitly;
  complete ECMAScript and WPT compatibility remain open.

- `jrs` (JavaScript Rust), an initial safe-Rust, dependency-free `no_std`
  plus `alloc` bytecode core and separate `jrs-cli` host. Bounded parsing,
  lexical slot resolution, UTF-16 primitive strings, arithmetic/control
  flow, TDZ and const checks, reusable programs and fuel-limited execution.
  `xtask jrs` runs the release executable; `xtask jrs-check` runs focused
  tests, strict lint and a no_std cross-check. Unit and CLI regression
  tests and the `jrs_source` fuzz target are included. This is not yet
  ECMA-262 conforming, integrated as an OS process, or WPT-compatible;
  `crates/jrs/README.md` records the missing features and acceptance status.
  The next increment adds ordinary/arrow functions, first-class native
  functions, closures, `var` hoisting and explicit call frames. Captured
  bindings use generation-checked handles in a safe mark/sweep heap;
  uncaptured locals remain frame-local. Per-iteration `let` bindings,
  shared fuel across calls, frame/heap quotas and cycle reclamation are tested.
  Ordinary object literals, UTF-16 properties, prototype inheritance, method
  receivers and lexical arrow `this` now use the tracing heap as well. Data
  descriptors and Object integrity operations have regression tests. The
  frontend's hard nesting cap is 48 to keep the expanded AST's recursive
  debug parser inside the host test stack. Arrays, accessors, object coercion,
  and WPT execution remain incomplete. `throw`/`catch`/`finally` now use
  explicit completion unwinding, including returns and loop exits, with
  pending values traced during collection and embedding limits non-catchable.
  The CLI binary no longer competes with the library for Rustdoc's `jrs/`
  output directory; its usage remains in its README and `--help`.
  Arrays now implement holes, exotic length/index handling, basic mutation,
  search/slice/join, and callback methods through private bytecode on the
  same fuel-limited VM. Object keys/names return arrays. `new` supports
  Array, Object and ordinary function constructors with prototype links and
  object return rules. Array methods still lack species, accessors and
  complete object coercion; no WPT suite success is claimed.
  Accessor literals/descriptors and ordinary object coercion now run hooks
  through a bounded native-reentry bridge with the real host and shared fuel.
  Descriptor conversion order, GC roots, getter exceptions and Math.max/min
  coercion/signed-zero cases are covered by regression tests. Symbol-based
  coercion and full WPT execution remain incomplete.

- Document 13, *The Network on the Machine*, and Phases 12 to 15 in the
  roadmap and the implementation plan. `driver-virtio-net` was the one
  thing document 12 left unscheduled that the system visibly lacks, and
  writing down what it needs turned up seven prerequisites, not one of
  them about networking: userland has no monotonic clock, no wait
  with a deadline, no source of entropy, no interrupt that is not an ISA
  line, and no way to reach a PCI device or to touch a memory-mapped
  register from safe code. Phase 12 is the three kernel capabilities —
  `clock_now`, `notification_wait_until` with a deadline list in
  `kernel-sched`, `random_bytes` over `RDSEED`, and `interrupt_create_msi`
  — Phase 13 is the `MCFG` table, the ECAM window through `system_info`,
  the crate `pci`, and the volatile accessor in `user-sys-x86_64`, Phase
  14 is the driver, the DMA region, `server-net` and the socket protocol
  with the end-to-end tests over QEMU's own network, and Phase 15 is step
  T8 of document 11, which has had a client and no transport since the
  TLS track finished. Decisions D-110 to D-121, catalog items 6.6.59 to
  6.6.65, and `docs/pcisig/README.md`, which holds no document because
  PCI-SIG publishes none this repository may keep, and records instead
  what takes the place of having one.
- Two fuzz targets, `scancode` and `mouse_packet`: no stream of bytes may
  panic either decoder, make it grow, or make it hand out a key the table
  does not have or a delta outside the nine bits a packet carries. Both ran
  for a minute without a finding.
- `driver-i8042`: the PS/2 controller, its initialization sequence, and the
  decoders of scancode set 2 and of the mouse packet. The crate depends on
  nothing and reaches the hardware only through a `Ports` trait, so the
  same logic serves the input server over the port system calls and the
  tests over a scripted controller.
- `server-input`: what the input server decides — who is subscribed, which
  decoder a byte belongs to, what is appended to whose ring, and which
  subscriber is dropped. Process watches detect client ends independently
  of the retained notification, which remains signalable after its client exits.
- The input server as a process, `app-input` as its first client, and the
  runner that types at the machine. The root task makes the ports of the
  PS/2 controller and the interrupt objects of its two lines and hands them
  to `server-input`, which brings the controller up, starts a second thread
  that drains it, and gives every client a ring of one page. `app-input`
  subscribes, waits on the notification the server signals, and writes one
  line per event; the end-to-end run injects a key sequence, a pointer path,
  and a button through the machine protocol and holds the lines against
  what it sent. The run without a graphics adapter does the same, because
  the i8042 is part of the machine whether it has a screen or not.
- The input protocol in `user-proto`: a subscription that hands the server
  a notification and receives a ring of one page, the sixteen-byte record a
  key or a pointer event is, and the two halves of that ring — the writer
  is the server and drops the newest event when the ring is full, the
  reader is the client and hears about a gap once. Beside it the client
  side of the keyboard: the modifier state, and the layouts `us` and `de`
  that turn a key code into a character.
- Two roles of the startup message, `AuxInterrupt` and `InputServer`
  (D-109). A driver of a controller with two lines is given the second
  interrupt object under `AuxInterrupt` the way it is given the first under
  `Interrupt`, and a program that listens is given the badged endpoint of
  the input server the way one that draws is given that of the display
  server. `user_rt::Startup` gains a field for each.
- `server-display` as a process and `app-paint` as its first client. The
  root task makes the framebuffer of `system_info` into a device memory
  object, hands it and the mode to the display server, and starts both; the
  server maps the framebuffer once and gives every client a memory object
  of its own to draw into. `app-paint` asks what the screen is, fills a
  rectangle, writes a line with the font of `gfx`, and presents. On the
  reference machine that is 1280 by 800 pixels in `bgrx8888`, and the
  picture QEMU takes of the screen carries the rectangle in its color, the
  text in white, and black around both.
- The runner looks at the screen. The xtask speaks the QEMU machine
  protocol over a Unix socket — greeting, `qmp_capabilities`, commands,
  answers, and the events between them — reads the picture `screendump`
  writes, and holds it against what `app-paint` said it drew: every pixel
  of the rectangle in its color, black around it, and the line of text
  against the glyph table of `gfx`, pixel for pixel. The JSON subset and
  the PPM reader it needs are its own, and both are tested on the host.
  `sh tools/xtask.sh test --e2e` also runs the whole system once more
  without a graphics adapter, where the kernel finds no framebuffer, the
  display server says there is no screen, and the run still ends by itself.
- The display protocol in `user-proto`: what the screen is, a surface to
  draw into and the memory object that backs it, a presentation of up to
  sixteen damaged rectangles, giving a surface up, and where the cursor is.
- `server-display`, what the display server decides: one surface per
  client, kept by the badge its messages arrive through, so a request that
  names another client's surface is refused before a pixel is read; a
  presentation that copies exactly the damaged rectangles; and the cursor,
  which is taken off the screen before a presentation and put back on
  afterwards, over the pixels it saved when it was drawn. The sprite is one
  bitmap of this project, and which of its pixels are the white body and
  which the black edge follows from the shape itself.
- The kernel keeps the framebuffer the loader described and the apertures
  the machine reported as device memory. `Platform` reports the first,
  `boot::run` prints it as an `[info]` line — `[info] framebuffer=absent`
  on a machine without one — and `system_info` grew from twenty result
  words to twenty-six, the last six being the physical start, length,
  width, height, stride, and format code of the framebuffer.
  `memory_create_device` now also refuses a range that lies in no aperture
  the machine reported, so the root task can make a memory object over the
  framebuffer and over nothing else.
- The startup message carries values as well as handles (D-103). A role
  now says whether its second word is a handle of the process's table or a
  number its parent tells it, `Writer::tell` writes one and `Given::value`
  reads it, and `Screen` packs the width, height, stride, and format of a
  framebuffer into the two words the roles `FramebufferGeometry` and
  `FramebufferLine` carry. The display server needs the mode the firmware
  set, and a mode is numbers: no capability describes it, and the call that
  reports it needs the root authority a display server must not hold.
- `gfx`, the framebuffer logic of the system: the two pixel formats of the
  Graphics Output Protocol and the colors in them, rectangles and a damage
  set of sixteen that merges what overlaps and collapses to its bounding
  rectangle when it is full, a surface over borrowed bytes with fill, blit,
  and clipping to what it holds, the project's own bitmap font of ninety-
  five glyphs at eight by sixteen pixels, and the presentation step that
  copies the damaged rectangles into anything that takes rows of pixels.
  The crate reaches no hardware: the same code draws into the framebuffer
  of the machine, into a back buffer, and into an array a host test owns.

- `fs-fat`, which is step F2 of document 12 and the last open step of any
  of its tracks (D-53, D-107). The FAT32 structural logic that was in the
  xtask now sits over a `BlockDevice` trait — one sector in, one sector
  out, nothing in the trait about where the bytes are — and holds the
  boot parameter block, the cluster chains, the directories in 8.3 form,
  and reading and writing a file at an offset. Nothing allocates; the
  largest thing on the stack is one sector. Every walk of a chain is
  bounded by the number of clusters the volume has, so a chain that
  points back into itself is an error and not a hang, and only the
  end-of-chain marker ends a walk successfully: a free cluster, the
  bad-cluster marker, and a number outside the table are each refused.
  Every write of a table entry reaches every copy of the table in the one
  call. The free count is counted from the table at `mount` rather than
  believed from the file system information sector, which `flush` writes
  back. A file carries a cursor, without which writing an eighty-megabyte
  image would be quadratic. Catalog 6.6.52, 60 tests, coverage 94.7
  percent of lines and 91.3 percent of branches.

### Changed

- The kernel's sweep for ended threads is O(1) where it was O(N) in the
  capacity of the thread pool, and it ran after every system call and
  every context switch. `Scheduler` counts the threads that have entered
  `Exited` — raised in the one place a thread's state changes, lowered
  when `reaper::clear` gives one back — and `reap` returns on that
  comparison when there is nothing to find, which is every call on a
  running machine. Beside it `Pool::iter` stops at the high-water mark,
  taking every walk of every pool in the kernel from O(N) in the capacity
  to O(H) in the number of objects ever allocated. The walk was some
  twenty-nine per cent of what the machine did under a moving pointer; a
  pointer packet now costs four to five milliseconds where it cost six to
  seven, and under an injected packet every ten milliseconds the machine
  is halted in nineteen samples of twenty, where it was halted in none
  (D-130).

- `driver-uart16550` sends in bursts. The transmitter is asked for THRE
  once per burst and not once per byte, because SLLS597E page 41 says the
  holding register "is actually a 16-byte FIFO" and page 37 says THRE is
  set when that FIFO is empty, which page 34 spends as "1 to 16 characters
  may be written". Whether the part has the FIFO is asked and not assumed:
  `init` reads the identification register after enabling it, and a part
  whose bits 6 and 7 stay clear gets one byte a THRE. `write_bytes` now
  answers how many bytes the controller took, and hands each burst to the
  register block as one run, which is what lets `server-console` spend one
  `ioport_write_string` on it. One pointer event on the reference machine
  fell from a hundred twenty-one system calls and sixteen milliseconds to
  thirty-one and six (D-129).

- D-124 states what decides whether a reference document is kept in this
  repository: whether it can be obtained, not whether its licence permits
  the copy. It supersedes D-117, whose rule for the crate `pci` it
  carries forward unchanged, and it puts the three cases in one place.
  Documents that may be redistributed — the RFCs, OASIS, the Consortium,
  Ecma — are kept and there is nothing further to state. Documents a body
  serves to anyone at no charge but does not licence for redistribution —
  the ITU Recommendations, CIPA's Exif — are kept as well, because the
  copy is what D-59 is for and no licence-respecting arrangement delivers
  it for those standards; the obligations are stated rather than assumed,
  so the files stay unmodified with their notices inside them, each such
  README quotes the restriction it stands against, and a copy goes if the
  body objects. Documents that cannot be obtained — the PCI Express Base
  and PCI Firmware specifications, which PCI-SIG releases to members or
  against payment — leave the provenance rule and the captured `q35`
  configuration space in their place.

  `docs/pcisig/README.md` now says what an attempt to obtain them found:
  the one PCI specification free to non-members is the *PCI Code and ID
  Assignment Specification*, which the crate does not cite and which is
  released through a form requiring a name, a company and an email
  address. It also records a condition that binds a reader with lawful
  access rather than the copy — PCI-SIG forbids the use of its
  specifications for building or training commercially available
  artificial-intelligence systems without prior written consent.

  It also records two vendor product guides that are free of charge and
  free of registration, and what each is good for. AMD's PG054 carries
  the type-0 and type-1 configuration space headers with every offset and
  the position of the MSI-X capability; Altera's document 683093 carries
  the sixteen-byte MSI-X table entry, the address arithmetic of the table
  and of the pending bit array, and the four-kilobyte alignment of the
  table base. What makes them worth recording is not the layouts but the
  citation: the Altera guide names the clause the layouts come from,
  section 6.8.2 of the PCI Local Bus Specification 3.0. D-40 requires a
  transcribed constant to name its document, revision and section, and
  this project does not cite a standard from memory; a document that
  prints the number turns a section number that could only have been
  guessed into one with a source behind it. They rank below the
  provenance rule and the captured `q35` configuration space and the
  README says so: they describe two implementations rather than the
  standard, two cores can agree and both depart from it, and PG054 states
  its compliance against revision 2.1 where the crate cites 6.0.

- A notification may carry more than one interrupt, each on a bit of its
  own (D-108). `interrupt_bind` refused a notification another interrupt
  already named, and `Notification::bound_interrupt` held that rule and
  nothing else; both are gone. The i8042 has one output buffer and two
  lines, so a driver that waited on two notifications would need two
  threads reading one buffer and racing each other for the byte in it.
- `memory_map` merges a mapping that continues one the process already
  holds instead of adding a region for every call (D-104). A full screen of
  1280 by 800 pixels is a thousand pages and no call maps more than
  sixty-four, so a mapping of one used to cost sixteen of the sixty-four
  regions a process may hold. A region is extended when the new range
  begins where it ends, names the same object, continues its offset, and
  carries the same permissions.
- A removal now says what became of the region it took a piece from, and
  the system call layer gives a reference to the backing object back only
  when the region is gone. Until now unmapping half a mapping gave back the
  reference of the whole one.

- The image writer of the xtask keeps no FAT32 structure of its own. What
  is left in `image/fat32.rs` is what belongs to the image rather than to
  the format: the partition as a block device, the choices a boot volume
  is made with, and the fixed moment every entry is stamped with, so that
  two runs with the same files still produce the same bytes. The reader
  its tests use is `fs-fat` reading back what `fs-fat` wrote, which is
  what catalog 6.6.52 asks for in place of the ad-hoc check 6.6.15 had;
  every other case of 6.6.15 is unchanged and still passes.

- The two documents the pass of 0.1.0 did not reach. 12 was written before
  the documentation tool existed and still said so: the tooling track had
  no step for it, the inventory of 12.4 counted track G as fuzz support and
  symbolization alone, and 12.11 kept DEFLATE on the list of what is
  deliberately not started, three commits after `audhsos-deflate` was
  written for the filter a PDF calls `FlateDecode`. Track G now has a step
  12.8.3 for the six crates, and 12.11 records DEFLATE as the third item to
  have left that list by gaining a consumer, with gzip staying on it. Two
  further statements of 12 that Phase 7 had overtaken: the allocator of
  `user-rt` and the encodings of `user-proto` are no longer work that may
  be pulled forward, because the phase wrote them; and `fs-fat` no longer
  waits for the boot image work of that phase, which is what left it the
  one open side track. 06 gained the catalog item 6.6.58 for the toolchain,
  which the track had been citing 6.6.53 for, and 08 8.21 now names both.

- 10.9.4 named the kernel's device-memory check `inside_device_memory`;
  the call Phase 9 built is `Environment::is_device_memory`. A document
  and the code disagreed, which is a bug by the convention of
  `docs/README.md`, and the document was the wrong one.
- Phase 10 review: shared input rings use atomic records and acquire/release
  sequence publication, with atomic overflow exchange. The memory server
  retires returned objects while foreign handles or mappings remain, using
  `memory_references` (45) before reclamation. Input subscriptions carry an
  INFO process handle and use process watches; `process_unwatch` (44) cancels
  watches and distinguishes delayed signals from the exit of a replacement
  subscriber. Every rejected request closes its received capabilities.
- Keyboard regression fixes: separate left/right modifier state, caps-lock
  repeat suppression, German AltGr characters, and validated Pause tails with
  recovery at the first mismatching byte. Host concurrency tests and QEMU
  lifecycle/isolation/handle-exhaustion regressions cover the fixes.

- The kernel no longer drops a device interrupt that arrives while the idle
  thread is choosing what to run next. The borrow of the machine is only
  ever held with interrupts off — every other holder is a trap handler, and
  an interrupt gate clears the flag for it — and the idle loop was the one
  place that held it otherwise. An interrupt that found the machine busy was
  dropped, and a device whose line is edge-triggered never raised that edge
  again: the keyboard or the mouse went quiet for the rest of the run.
- The kernel no longer stops the machine when the idle thread is entered
  from a trap. A switch saves the callee-saved registers and nothing else,
  so a thread that gives the processor up inside a system call hands it on
  with interrupts off; every thread but the idle one turns them back on by
  returning to user mode, and the idle one halts. It now turns them on
  before it halts. The console driver never showed it because one line of
  input needs one interrupt; the input server, which needs one per byte,
  stopped after the first.

- An object is held by one reference per region that names it, and now
  really is. A protection or an unmapping that split a region left two
  regions where one stood without taking a second reference, so unmapping
  them one by one gave back more references than were taken: the object
  could be freed while a mapping of it still stood, and the call that gave
  back the last one failed with `InvalidHandle`. Both splits now take the
  reference the new region holds.
- `memory_unmap` unmaps the pages the region table gave up, and not a
  fixed count of pages from the start of the request. A request that
  reaches over a gap between two mappings used to fail on the first page of
  the gap, and one that spans more mappings than the two pieces a call
  takes used to report every page as done and leave the regions of the rest
  behind, mapped nowhere and holding their references for ever.

- The coverage gate of `fuzz-support` no longer turns on thread
  scheduling. Whether the input in progress has outrun its limit was
  decided in the body of the watchdog thread, so whether that thread woke
  before the test binary ended decided whether the branch was covered: the
  branch gate of 86 percent was missed in two of seven measured runs
  (85.93 percent) and met in the other five (86.23 percent). The decision
  is now `outran` and `tick`, functions of three numbers the tests decide,
  and the thread only calls them.

## [0.1.0] - 2026-09-07

The first release. A capability-based microkernel that boots on QEMU `q35`
through the project's own UEFI loader, and a userland above it: a root task
that reads its programs out of the boot image, a name server, a memory
server, and a console driver at ring three that owns COM1 and answers the
interrupt of it. Nothing outside this repository is compiled into any of
it. Beside the kernel phases stand a TLS 1.3 client with the primitives it
needs, a sans-I/O network stack for both address families, and the tooling
that checks and documents the whole of it.

### Added

- What the two round trips of this system cost (D-101). `bench` is a test
  kernel like every other, and it measures from the one point a round trip
  passes through exactly once: the entry of the system call gate. The
  difference between two entries of the same call, made by a thread that
  does nothing else in between, is one round trip — a `thread_yield` with
  one runnable thread for the shorter figure, a call and its answer between
  two user threads for the longer one. `instructions::read_tsc` is the one
  `asm!` it needs, the `[bench]` line of 03 3.1.7 is what it writes, and
  08 8.10 records what it wrote.
- Three programs of `user-test-programs` for that measurement:
  `bench_yield`, `bench_caller`, and `bench_replier`, each a loop around
  one call and nothing else.
- A call hook in the support module of the kernel test images: what an
  image does at the entry of every system call a user thread makes. The
  measuring image is the only one that sets one; every other image pays a
  cell that is not there.

### Changed

- `int 0x80` stays the way into the kernel (D-102). D-15 left the `syscall`
  instruction to be decided in Phase 8 by measurement, and the measurement
  decides against it twice over: a call and its reply cost about eight
  times a bare entry and return, so the entry instruction is a small part
  of the work of an IPC; and the reference machine is an emulator whose
  counter steps by a thousand ticks, which is far above the tens of cycles
  that separate `int` from `syscall` on a processor. A second entry path
  with its own stack switch and three model-specific registers is not taken
  on evidence this machine cannot produce.
- Every document read against the code, and the differences fixed: the
  crate catalog of 05 5.2, which was missing `audhsos-deflate` and the five
  crates of the documentation tool and named three crates that do not exist
  yet without saying so; the repository layout of 05 5.1 and the xtask
  subcommands of 05 5.7; the allowlist of 04 4.3, which was missing
  `user-programs`; the HAL trait table of 03 3.2, which named five traits
  the code does not have and missed six it does; the userland table of
  02 2.10, which still had five crates that D-97 made binaries of one; the
  saved context of 02 2.5.1 and the boot step that starts the programs; the
  coverage thresholds, which stood at 90 and 85 in two documents and at 91
  and 86 in the policy table; the flat-binary claim of 07 7.2, which D-92
  had made false; the status lines of the roadmap and of `docs/README.md`;
  and the tooling track of 08 8.21, which had no step for the documentation
  tool that exists.
- The unsafe budgets of `kernel-hal-x86_64` (144 to 145 sites, 27 to 28
  assembly sites) and of `user-test-programs` (66 to 78), which is what the
  measurement costs (D-101). Every other budget is what the crate holds,
  to the site.

### Fixed

- A system call made by a user thread of a test image can no longer do
  nothing at all. `support::answer` read the memory and the machine out of
  their cells and answered `false` when either was already borrowed — no
  status in the caller's buffer, no object touched, no thread ended. The
  image's own thread holds those cells while it builds a process, and it
  is not inside a gate while it does: after `start_timer` it runs with
  interrupts on. A tick landing there switched the processor to a runnable
  user thread and left the cell borrowed by a thread that was no longer
  running, so that thread's `thread_exit` did nothing, it never gave the
  processor up, and the image never came back — sixty seconds of silence
  and no summary line, which is what the `ipc` image did about one run in
  six. `run_threads` now switches nobody while the thread that would leave
  holds either cell and lets the next tick try, which is what the tick
  hook of `preemption.rs` already did for the same reason; and a call that
  finds a cell borrowed says which one and stops the run rather than
  vanishing. The new `tick_window` image does the dangerous thing on
  purpose: without the fix it wedged in about three runs of four, with it
  none of 150.

- A connection that owes its `SYN` with `ACK` again sends it instead of
  waking its caller for ever. `poll_at` reported the mark
  `on_repeated_syn` sets, but `decide` read the mark only while this end's
  own `SYN` was still unacknowledged — and `SND.UNA` moves off `ISS` on an
  acknowledgment that reaches `SYN-RECEIVED` without completing the open.
  The caller was then told at every instant that there was work and handed
  nothing, which is a poll loop that never sleeps. `decide` asks about the
  mark beside that condition now, and a connection that has ended clears
  the marks it was carrying, so `poll_at` on a closed connection names no
  instant either. Found by the `tcp_segment` fuzz target once its
  assertion said what the design promises.

- The `tcp_segment` fuzz target asserts the invariant `net-tcp` has rather
  than one it never made. It required every open connection to name an
  instant, which is the converse of what 6.6.46 states and is false for
  four states: `LISTEN`, an idle `ESTABLISHED`, `CLOSE-WAIT` and
  `FIN-WAIT-2` have no timer running and owe none, since this crate has no
  keepalive (D-50) and no user timeout. What the target checks now is the
  promise itself — that `poll_at` names no instant at which `poll` would
  produce nothing — and that assertion found a real defect in its first
  minute.

- The `ipc` test image no longer wedges about one run in five. The
  interrupt test started the interval timer before it built the driver, so
  a tick could land while the image was halfway through making a process
  or a thread and hand the processor to a user thread an earlier test had
  left runnable. The image never got it back: the machine spun in that
  thread's system call and wrote nothing further, which reached the runner
  as a crash with no summary line. The timer starts last now, when the
  whole run is in place, which is the rule `preemption.rs` already stated
  for its own run.

- A cut line carries the mark it was documented to carry. `user_rt::Line`
  said a line that does not fit "is cut and says so", and `ELLIPSIS` stood
  public beside it as "the mark a cut line ends with" — and nothing ever
  wrote it. Only the program could tell, through `is_truncated`; whoever
  read the line could not. The last bytes of a cut line are the mark now,
  and a line with no room for one carries none, because three dots in place
  of the only three bytes there was room for say less than the bytes do.

- A capability that does not fit the startup message refuses the start of
  the child rather than disappearing. The root task staged eight pairs while
  its own constant said two hundred and forty, so a memory server given more
  than a handful of regions would have been started with most of them
  silently missing; this machine has one usable region, so nothing showed
  it. The array is now as long as the message, which is half its words in
  pairs.

- The badge of a fault handler travels with it. `process_set_fault_handler`
  kept the endpoint and dropped the badge of the capability that named it,
  so every fault arrived under badge zero and a root task serving five
  children could not tell whose fault it was. A fault is a message like
  every other: what the sender is known by is what says who it was.

- A memory object that comes back is recognized by the memory it covers. A
  handle that travels through a message is copied into the receiver's table
  under a new number, so the number a client returns is not the number the
  server handed out and the store found nothing under it. The store matches
  on the region, closes the second name once it has, and the client gives
  its own up when the release succeeds — without which the object keeps a
  reference nobody accounts for and can never be joined to its neighbours.
  A join the kernel refuses now leaves the two objects where they are: two
  free pieces side by side are no worse than one, only smaller, and a
  release that failed over it would be worse than both.

- A memory server with no region large enough says so. It answered
  `OutOfKernelMemory`, whose message is about the kernel reserve and which
  is a false statement in the mouth of a userland server. `OutOfMemory` is
  the twenty-sixth error of the interface.

- A bound interrupt line is armed (D-93). `interrupt_create` writes a masked
  redirection entry, because a line the plan routes but no notification
  names would assert into nothing; nothing unmasked it afterwards but
  `interrupt_ack`, which a driver reaches only after its first interrupt. A
  driver that bound its line and waited therefore waited forever. The
  binding is the moment the line has somewhere to go, and it is where the
  line is armed; from there the cycle of 2.7 runs as it is written.

- An answer consumes the reply handle with the reply object (D-93). 2.6 says
  `ipc_reply` consumes the reply object, and it did — but the handle that
  named it stayed in the server's table, pointing at a destroyed object and
  holding the reference that would have let the object go back to its pool.
  A server lost one handle and one object slot per call and stopped
  receiving after as many calls as its table has slots, which for the
  console driver is sixty-four. A second reply through the same handle now
  answers `InvalidHandle` rather than `InvalidState`: the capability is
  gone, not merely spent.

- What a child holds of a server is a capability with the child's badge on
  it. A server tells its clients apart by the badge of the capability a
  message came through, and a request that arrives without one names nobody
  — which is why the name server refused every registration and the memory
  server every allocation.

- The memory server maps and zeroes an object in windows and not whole. A
  region this machine hands it is hundreds of mebibytes, and an address
  space region that wide needs more page tables than the kernel reserve
  holds.

- A log line the kernel console carries says how many bytes of its last word
  belong to the line. `debug_log` reads the message area as bytes and takes
  that count out of the label; the writer had been sending a protocol field
  instead, so every line arrived with its length word in front of it.

- The linker scripts of the userland put every section on a page of its own.
  Two segments in one page would need one set of permissions for both.

- The device interrupt handler of the kernel binary acknowledges at the local
  APIC before it signals the notification, not after. 2.7 gives the three
  steps in one order — mask the line at the I/O APIC, end the interrupt at the
  local APIC, then signal — and the binary had the last two the wrong way
  round. Nothing of Phase 6 could observe it, because that image starts no
  user thread and therefore signals nobody; the test kernel its images share
  had the order right from the start. What the wrong order costs is a wake-up
  that runs a driver with the interrupt still unacknowledged at the local
  APIC, which delays every later interrupt of that priority class until the
  handler returns.

- The scheduler asks the transition table before it takes a thread out of
  its run queue. It did it the other way round in the four operations that
  take a thread off the processor, and for two of them that was wrong: the
  table has a row out of `Ready` for `Suspend` and for `Exit`, but none for
  `Fault` and none for the four block events, because only a running thread
  can fault or block. A ready thread handed to `fault` was therefore taken
  out of its queue and then refused — left `Ready` and in no queue, which
  is the one thing the scheduler says can never be true of a thread, and
  which `pick_next` can never find again. The caller saw an error and had
  every reason to believe nothing had happened.

  The four bodies were identical and are now one, `leaves_the_processor`,
  which applies the event first and dequeues afterwards. Nothing can be
  left half done that way: `dequeue` fails only for a thread the pool does
  not hold, and the apply has just held it. An operation the table refuses
  now changes nothing at all — not the state, not a queue, not the time
  slice. `kernel_syscall::fault::stop` no longer has to check the state
  itself.


### Changed

- Phase 7 is implemented, and the roadmap says so. 8.9 stood at
  `in progress` while every deliverable it names was in the tree: the
  userland crates, the three servers and the three applications, the root
  task the kernel starts from an ELF of the boot image, the boot image with
  its archive, and the handover of COM1. The full check passes over it,
  end-to-end run included, and the two parsers the phase adds a target for
  fuzz for a minute each without a finding. A status line is what a reader
  goes by, so it is part of the phase and not a note beside it.

- Every program of the userland is a binary of one crate rather than a
  crate of its own (D-97). Five manifests, five policy entries and five
  unsafe budgets for a few hundred lines of loop each buy nothing that the
  three logic crates beneath them do not already buy; 05 5.1 still drew the
  old shape.

- `user-test-programs` rises from 65 to 66 unsafe sites for the one of
  `every_wrapper` (D-98), and three budgets rise and a fourth opens (D-96): `kernel-hal-x86_64`
  to 144 for the read of the root task out of the boot image,
  `audhsos-kernel` to 31 for the bring-up of that task, `user-sys-x86_64`
  to 21 for the gate over a thread's IPC buffer, and `user-programs` at 18
  with no assembly at all. R4 asks for an entry whenever a budget rises,
  and this phase had raised three without one.

- The register entries of this phase moved from D-87 to D-93 up to D-89 to
  D-95, main having taken D-87 and D-88 for the network work while the
  branch was open. Commit subjects written before the merge name the old
  numbers; the register and every document name the new ones.

- The two register entries of the virtio work moved from D-89 and D-90 to
  D-99 and D-100. The Phase 7 branch was open first and had already taken
  D-89 to D-98 when `virtio-queue` landed on main, so the later work is the
  work that moves. The commit subject and body of `feat(virtio)` name the
  old numbers; the register and every document name the new ones.

- The root task is an ELF and no longer a flat binary (D-92). A flat image
  says nothing about which of its pages may be written and which may be
  executed, so either the whole program is writable and executable or it
  cannot hold a variable. The kernel reads it through `audhsos-elf`, which
  it already carries for the loader, and maps every segment with the
  permissions its header names.

- The forty-two system call wrappers of `user-sys-x86_64` are written out
  one by one rather than generated from the table (D-92). What a wrapper
  does with the buffer is the whole of the seam between a program and the
  kernel, and a reader who cannot see it cannot check it. A constant
  assertion holds the list of them to the table: `COVERED` names every call
  the gate is meant to cover, `Syscall::ALL` names every call there is, and
  a build fails when the two differ in length or in order. It caught the
  missing wrapper for `memory_merge` the hour that call was added. It does
  not prove that a method exists for each entry or that each passes the
  entry it belongs to; that half is proved by running them (D-98).

- The kernel owns COM1 until the userland drives it, and the handover and
  not a feature flag decides who writes. The first read or write of one of
  its ports through an `IoPortRange` capability makes the kernel give the
  line up; after that it writes nothing, `debug_log` included. The handover
  is the access and not the creation of the capability, because the root
  task creates the range itself and logs through the kernel until the driver
  it hands it to touches a register. A panic or a fault of the kernel takes
  the line back, because after it nothing else writes. So `debug-uart` stays
  in both profiles: there is no silent window while the first servers come
  up, and no interleaving once the driver runs.

- A page writes what has changed and not what is already true, which takes
  two fifths off every document. It was one text object per run of text —
  `BT`, the face, a matrix, the text, `ET` — for runs whose middle is three
  characters long: fifty bytes of operators for thirteen of prose. A page
  now keeps what the stream is set to and writes the difference:

  - One text object holds a page of prose, closed by whatever needs the pen
    back — a path, a rule, or the end of the page, which `Document::push`
    sees to.
  - The face is named only when it changes.
  - A run that begins exactly where the last one ended says nothing about
    its place: showing text moves the pen by the width of what was shown,
    and that is the width this crate measured the line with. The one
    exception is a run set in Symbol, whose advances are a table filled in
    by hand here; what follows one of those names its place outright rather
    than trusting it.
  - A run that begins the next line at the distance the stream is already
    set to is shown by `'`, the operator that means *next line, then this*.
    A paragraph is therefore one `TL` and then one string per line, which
    is as close to a paragraph as PDF gets: the format has no operator for
    one, because line breaking is the layout's decision and the file
    records where each line came to rest.
  - Anything else moves by `Td` from the last line, and only the first run
    of a text object names a matrix.
  - A grey is written with the operator that takes one number rather than
    the one that takes three.

  The ECMAScript specification goes from 10.5 to 6.6 megabytes and the
  whole of `target/pdf/` from 18.4 to 11.9; the content streams of the
  specification go from 9.8 to 5.9, of which 2.1 is now the text itself.
  The streams are still uncompressed ASCII a reader can page through —
  that is the point of them — and they are shorter to read as well: a line
  of the file is a line of the page.

- `doc-pdf` gains paths and a sixth font, and text stops being one string.
  A path is a list of moves, lines, and cubic curves, filled by either
  winding rule, stroked with a width and a dash pattern, or both; that is
  what a figure needs and no more, and the drawing of one lives in `doc-svg`.
  The sixth font is Symbol, and it is there for what the other five have no
  glyph for: a character outside `WinAnsiEncoding` is now written in Symbol
  if Symbol has it, as the letters it is read as if it has such a reading,
  and as a question mark only if it is neither. A combining mark is dropped,
  since nothing here can place one. So a line goes onto a page as the runs
  its characters need, each in its own font, with the width of the run before
  it putting the next one in the right place — and the line breaker measures
  the same way, so what it counts is what the page will hold.

  For the ECMAScript specification that is the difference between 1656
  question marks and seven. The double-struck `F` of its numeric operations
  reads as `F`, `ℝ` and `ℤ` as `R` and `Z`, and the infinity sign, the
  relations, and the Greek letters are set in Symbol. What is left is two
  Hangul syllables, a syllable block, and four Latin letters carrying marks
  Latin-1 has no place for.

  The object number the pages start at is now derived from how many fonts
  there are, with a test holding it to the length of `Font::ALL`. It was a
  constant, and the sixth font would have taken the number the first page
  already had — two objects with one number, which a viewer resolves by
  taking whichever the cross-reference table points at and quietly loses the
  other. A second test now says that no two objects of a written document
  share a number.

- A picture is part of the document model: `Inline::Image` carries the file
  it is in and what it says it shows, rather than a link with `[image: …]`
  already written into its text. Both parsers produce it, and what becomes of
  it is the renderer's to decide — which is what lets the same document say
  a picture in one place and draw it in another.

- D-86: four unsafe budgets rise, and a process and a thread each hold one
  reference to themselves. The budgets are `kernel-hal-x86_64` (129 to 142
  unsafe, 24 to 27 `asm!`, for the three port widths that were missing and
  the six methods that reach them), `audhsos-kernel` (26 to 27, for the
  buffer a forwarded interrupt writes), `user-sys-x86_64` (11 to 13, for the
  call that hands out both return words), and `user-test-programs` (17 to 65,
  for the five new programs). The reference model is the second half: a handle
  is a reference and the last one destroys what it names, except for a process
  and a thread, which end when they are killed and when the reaper has given
  back what they held. The reaper is the reason — it needs the `Thread` object
  after the last handle to the thread has closed, to find the kernel stack and
  the buffer to give back.

- The documents follow the code of Phase 6. 2.3.4 gains the reference a
  process and a thread hold to themselves: a process ends when it is killed
  and a thread when the kernel has given back what it held, whatever handle
  still names either of them, so closing the last handle to a running thread
  does not end it and the handles that named one afterwards name nothing.
  That is the one place where 2.3.2's "closing the last handle to an object
  destroys the object" does not hold, and 2.3.2 now says where to look. 2.8's
  row for `system_info` names what it actually reports, the framebuffer
  description being Phase 9's.

  In 5.2 the dependency columns of `kernel-ipc`, `kernel-syscall`, and
  `audhsos-kernel` say what the manifests do, and 4.3 says what the test
  programs use `unsafe` for now that they write into a page they share with
  the test. In the plan, 10.6 says what the implementation settled: where the
  operations of `WaitQueue` live, why `Queue` has three variants and carries
  a badge, what `transfer` takes and why, the two questions the environment
  passes on to the architecture layer, and the buffer `fault::deliver` is
  handed.

### Added

- `docs/oasis/`, the reference documents of a second standards body, kept
  the way `docs/rfc/` keeps the first (D-100). It holds the virtio
  specification, version 1.4, Committee Specification 01 of 8 April 2026 —
  a Committee Specification and not an OASIS Standard, because the last
  version of this specification to become one is 1.1 of 2019 and citing a
  document two versions behind what devices are built against would be
  worse than naming the stage plainly.

  The copy did not come from the document's own address. A content
  delivery network in front of it rewrites every address in the front
  matter with a key it draws afresh for each response, so two fetches a
  second apart differ in 144 lines and a checksum of either records
  nothing a later reader could check. It came from the archive the same
  directory publishes, which is served as a file and was byte-identical
  across two fetches; the README records the checksum of the archive and
  of the file taken out of it, so the copy can be checked against its
  source.

  Reading the crate back against it found one rule wrong and two
  descriptions wrong. `Queue::add` had refused every buffer until
  `DRIVER_OK`; section 3.1.1 populates virtqueues in step 7 and sets
  `DRIVER_OK` in step 8, so a receive queue is filled before the device
  is live and a queue that waited would refuse the one thing that step
  exists for. Buffers now go in from `FEATURES_OK` on, as does settling
  the interrupt flag; what still waits for `DRIVER_OK` is the
  notification, which section 3.1.1 forbids earlier in as many words, and
  the used ring, which section 2.1.2 forbids the device to have written
  earlier.

  `QueueError::CorruptChain` said the descriptors of a torn chain are not
  given back. They are: the walk frees each descriptor it reaches and
  stops at the step that makes no sense, so what it reached is back and
  only what lay behind the bad step is lost. The test that claimed
  otherwise was named for a state it never checked and now checks the
  real one. And zeroing the used ring before the device is told where it
  is had been described as the caller's tidiness; section 2.7.10.1 makes
  it the driver's requirement.

  The length a used element reports is now checked. It is the one number
  the device writes that a caller uses as a length, and it went through
  unexamined; the walk that frees a chain now adds up the lengths of its
  device-writable descriptors and refuses a report above that sum. A
  device may report fewer bytes than it wrote — section 2.7.8.2 permits
  it, because a device that failed part way may not know how far it got,
  and reporting too few is what keeps a driver from handing out memory
  that was never overwritten — but it cannot have written into room it
  was never given, so a report above the sum is a number no failure case
  explains. The chain is freed and the element consumed either way, so
  only the number is refused and the queue does not stall on it.

  `Queue` is no longer `Copy`. It is the record of which descriptors are
  out, and two records of one table would each believe the descriptors
  the other handed out are free — the one mistake the free set exists to
  make impossible.

  Every constant of `virtio-queue` was read back against it and every one
  agreed. The crate now names the section beside each group: the layout
  and alignments from 2.7, the descriptor and its flags from 2.7.5, the
  rings from 2.7.6 and 2.7.8, the notification flags from 2.7.7 and
  2.7.10, the seven steps of adding a chain from 2.7.13, the status bits
  from 2.1, the sequence from 3.1.1, and the feature bits from section 6.

- `virtio-queue`, the split virtqueue of virtio 1.x and the device
  initialization state machine, with no device access in the crate (F1 of
  8.20, D-52, D-99). The `QueueMemory` trait hands over three byte regions
  and the layout stays here, because the layout is what the specification
  fixes and what a test can pin down; `DeviceRegisters` hands over the
  status and the sixty-four feature bits, the window they arrive through
  being the transport's business and not this crate's.

  The free descriptors are a `BitSet` in the queue rather than a list
  threaded through the `next` fields of the descriptor table, which is
  where the classic implementation keeps it. The device cannot write that
  table, but it writes the used ring, and a used element naming a
  descriptor that is already free is exactly what would tear a free list
  living in shared memory; here it is one bit test and a refusal. The same
  bit is what bounds the chain walk, so the walk needs no step counter:
  every step frees one descriptor that was in use, there are at most
  `size` of those, and a step onto one that is already free is refused.

  `QueueMemory` carries a `barrier` beside its three accessors. The ring
  entry has to reach the device before the index that publishes it, and
  the used index before the element it names; what that ordering costs is
  the adapter's business, so the default does nothing, but leaving the
  method out would have left the crate correct on a host and wrong on a
  machine.

  A used index is believed only as far as the driver has chains
  outstanding. Sixteen bits that wrap give no way to tell a backwards move
  from a forward jump, so both are one comparison against the number of
  chains that are out. A region is measured where it is used, so that
  every refusal names the byte it wanted; the descriptor table is the
  exception, measured before the first descriptor is taken, so that a
  short table costs none.

  A chain keeps the order its buffers were given in, and that order has
  one rule: everything the device reads comes before everything it
  writes. A slice that breaks it is refused rather than sorted, because
  the order of the buffers is the order of the bytes and sorting them
  would answer a different request than the one asked.

  Three features are refused by name at negotiation and not masked away —
  `INDIRECT_DESC`, `EVENT_IDX`, and `RING_PACKED` — so a driver that asks
  for one learns it at the call rather than at the first descriptor.
  `VERSION_1` is required and a device without it is failed. A feature the
  driver wanted and the device does not offer is neither: the accepted set
  comes back, and whether the device is usable without it is the driver's
  judgement.

  Catalog 6.6.51, whose ring item said the available index wraps while the
  queue size is not a power-of-two divisor of 2^16. There is no such size:
  a legal size is a power of two no larger than 32768 and divides 2^16
  always. The item now says what the wrap has to show, which is that the
  driver's index, the published index and the ring slot stay in step
  across it, and the entry gained the cases the crate answers that it had
  not named.

- The system runs end to end, and the run ends itself (D-94). `app-hello`
  looks the console up, greets, reads a line back, says it again, and then
  reports `Finished` to the process that started it; the root task, when
  every child that reports has reported, takes the port of the exit device
  through its `SystemControl` and writes to it. The kernel cannot end the
  machine any more — once the root task runs it only answers calls — so the
  end of a run comes from the userland or not at all.

  What carries the report is an eleventh role of the startup message,
  `Parent`: a capability to the endpoint the kernel sends this process's
  faults to, badged with what the parent knows the child by. One endpoint
  therefore carries both kinds of news about a child, told apart by the
  label, and a parent hears of a program that finished and of one that broke
  in the same place.

- The test image `wrappers` runs every wrapper of the gate against the
  table it claims to cover (D-98). `every_wrapper` calls all forty-two
  methods in table order with a handle that names nothing, so every call is
  refused and none waits for a partner; the kernel writes down the number
  each arrived under, which is the number the wrapper wrote. A swapped
  pair, a wrapper the program forgot, and a call added to the table without
  one all fail there. Nothing in the system could find any of the three
  before: the constant assertion beside the wrappers holds a list of values
  to the table and cannot see the methods, and the kernel's argument-count
  check passes two calls of the same arity.

- `sh tools/xtask.sh test --e2e` boots the real system, waits for each
  server to say it started, types a line into the machine while it runs, and
  insists the line comes back and that the machine then ends by itself. It
  is the tenth step of `check`. `--release` runs the same from the release
  profile, which is not a formality: the release build is fast enough to
  reach a resource limit the debug build never reached, which is how the
  reply handle leak below was found.

- `app-checks` and `app-faulter`, the two programs the end-to-end items of
  6.6.22 need. The first asks the servers the questions the catalog asks — a
  lookup of a name nobody registered, memory used, given back and asked for
  again, a request no machine can meet — and writes each answer on the
  console while `app-hello` writes its own lines, which is the interleaving
  case. The second writes to a page nothing has mapped, so that the run has
  a client which breaks and the root task has a fault to report. Each of the
  three defects above was found by one of them.

- The five programs of the userland: the root task, the name server, the
  console driver, the memory server, and the application. Each is a thin
  loop around a logic crate — receive, decode, ask the policy, encode, send
  — and what is only here is the part that needs a capability or a pointer.

  The root task reads the archive out of the boot image and starts the four
  others in order. The memory server comes first, out of one region the root
  task keeps back for exactly that; everything after it is asked of the
  memory server, so the boot of the system is the first three tests of it.
  The console driver runs two threads, because a thread of this kernel waits
  on one thing: one waits on the endpoint and owns the controller, the other
  waits on the interrupt and sends the byte it took to the first under a
  badge of its own. Nothing is held by both, so nothing needs a lock.

- `thread_create` takes the page for the thread's IPC buffer (D-91). The
  fifth argument was reserved and had to be zero; it is now a memory object
  of one page, and zero still means the kernel takes a frame out of its own
  reserve. Without it the root task cannot do what 2.10 has always required
  of it — write the startup message into the buffer of the child before the
  child runs — because the kernel allocated that frame and the parent held
  nothing that named it. A child would then hold capabilities it could not
  tell apart.

- The kernel starts the root task. Steps 12 to 14 of the boot sequence have
  been in 2.9 since it was written and in the implementation plan nowhere:
  the boot image becomes a memory object, a process is built with the root
  task's segments mapped from `ROOT_TASK_BASE`, a stack of sixteen pages
  below it with
  an unmapped page between, a kernel stack, an IPC buffer, and the handles it
  starts with — system control, itself, the boot image, and one memory object
  per free region of memory — and then the startup message that says which
  handle is which.

  What knows nothing of a processor is `kernel_core::root`, host-tested over
  the doubles the memory tests already use. What is left is `task.rs` in the
  kernel binary: the frame a new thread returns through, the switch of the
  stacks, the idle thread on the boot stack, and the loop the kernel becomes
  — switch to whatever the scheduler picked, halt when there is nothing.

  Two things follow from there being a user thread at last. The trap handler
  now tells a fault of the kernel from a fault of a user thread: the first
  ends the machine, the second becomes a message to the fault handler of that
  process. And the device interrupt handler gains the switch that 2.7 asks
  for as its third step, which the binary could not do while it had nobody to
  switch to.

- `server-console`, what the console driver does with the controller and
  with the bytes that arrive on it: a write that reports how far it came,
  and a ring for what came in until a client asks for it. The controller is
  `driver-uart16550` over its `Registers` trait, so the tests use the
  recording implementation that crate already had, and nothing here makes a
  system call.

  The ring drops the oldest byte when it is full and counts what it dropped.
  For a console that is the right end to lose: what a person is typing now
  is what they will look for on the screen, and a count is something a
  client can act on where a silently missing byte is not.

  `Uart16550::registers` is new beside `into_registers`, for a caller that
  has to reach a register the crate has no method for.

- `server-memory`, the allocation policy of the memory server, and
  `server-name`, the registry behind the name server. Neither makes a system
  call: the memory policy reaches the kernel through the `Pages` trait — map,
  zero, unmap, split, merge — and through nothing else, so the whole of it
  runs on the host against the recording double catalog item 6.6.23 asks
  for. The zeroing is a thing a test watches happen, in the order it
  happens: one pass over exactly the range of the object, before the handle
  goes out and again the moment it comes back.

  The free list holds whole objects sorted by physical address; a request is
  served from the first that can hold it at the alignment it asks for, and
  what lies before and behind is split off and stays free. A release joins
  the object to the neighbours it touches, which is what `memory_merge` is
  for and what keeps the store from grinding itself down.

  `Handle::MAX` is new in `audhsos-abi`: the widest handle there is, so that
  code which must name a handle in a `const` can.

- `memory_merge`, a forty-second system call: one memory object out of two
  that lie side by side. The two must be in that order, agree in kind and
  cache policy, carry the same rights, and be held by the caller and by
  nothing else — a mapping is a reference, and an object that something maps
  may not be dissolved under it. The lower one grows to cover both, the
  upper one ceases to exist, and its kernel object goes back to the quota.

  This supersedes the clause of D-12 that had objects split and never
  merged, and what forced it is not a test. An object that can only become
  smaller means a memory server that hands memory out and takes it back
  grinds its objects down to single pages and can never serve a large
  request again: fragmentation with no floor under it. Catalog item 6.6.23
  had asked since it was written that two released neighbours be handed out
  as one, and with a kernel that only splits, that is unsatisfiable (D-90).

  The const assertion in `user-sys-x86_64` earned its keep on the first
  build after the table grew: it named the missing wrapper before anything
  else could.

- `user-loader`: the ustar reader for the boot archive, a ustar writer
  beside it, and `plan`, which says what of a user ELF has to be mapped
  where. Both are parsers over borrowed bytes with no system call in them,
  so both run on the host and under the fuzzer.

  The reader is strict where a loader has to be: an archive is input the
  root task did not write, so a name that is absolute or that walks upwards
  through `..` is refused where it is read; a header whose checksum does not
  match is refused; and the walk ends at the first entry that does not read,
  because the next header is found by the size field of this one.

  `plan` adds to the ELF reader only what is about user space — the bounds,
  and two segments that share a page once rounded, which the format allows
  and a loader that maps pages cannot. It answers with a plan and not an
  action, so all of it is testable without a capability in sight.

  New fuzz target `tar`, with its own seed corpus. It found one thing on its
  first run, in the target rather than in the reader: a search stops at its
  match, so it can succeed over an archive whose later headers are broken,
  and the assertion that the two must agree was wrong. That input is in the
  corpus as `find-stops-before-a-broken-header`.

- `user-proto`, the messages the servers speak: the name protocol, the
  console protocol, and the memory protocol, each a type with `encode` and
  `decode` and no system call in it. A label carries the version in its high
  sixteen bits, the protocol in the next sixteen, and the message in the
  low sixteen, so a server refuses a version it does not speak before it
  reads a word — and the version is read before the protocol, so a client of
  a later release is told which of the two it is.

  Every reply begins with a status word, zero or the code of an error of the
  interface, and carries its payload only behind a status that says the
  request succeeded: a failed lookup carries no endpoint, a failed
  allocation no memory object. Catalog item 6.6.56 is new and covers them;
  12.9 had asked for it before the encodings could be written.

- The gate, in `user-sys-x86_64`: the address of a thread's IPC buffer and
  the forty-one system calls as methods with names, types, and `Result`. A
  wrapper writes the call number and its arguments into the buffer, executes
  `int 0x80`, and turns the status word into an error or a value; a handle
  comes back as the typed handle of its object kind. The assembly is
  unchanged — one `int 0x80`, as it has been since Phase 5.

  The address belongs to the thread and not to the process: the buffer of
  the thread in slot `n` lies `n` pages below `IPC_BUFFER_TOP`, so a process
  with two threads has two of them. A gate is therefore a value a thread
  carries, and never a global — there is no thread-local storage in this
  system to put one in, and a single global would be a silent corruption the
  moment `server-console` starts its second thread.

  The wrappers are written out one by one rather than expanded from the call
  table. What holds them to it is `COVERED`, a list of the calls the gate
  has a method for, checked against `Syscall::ALL` in a const assertion: a
  call added to the table and forgotten here fails the build, and so does a
  wrapper for a call the table no longer has.

  `program!` is the entry point that goes with it. It builds the gate,
  reads the startup message out of the buffer before the first call
  overwrites it, and hands `main` both. The older `entry!` stays for the
  programs of the kernel test images, which make calls on purpose that no
  typed wrapper would let them make.

- `user-rt`, the part of a user program that needs no machine: the nine
  typed handles the system calls take, the heap, the message area of the IPC
  buffer, the startup message as named fields, and a line of text in a fixed
  number of bytes. The crate makes no system call and knows no instruction,
  so all of it runs on the host under test and under the coverage gate.

  The heap is one free list with first fit and coalescing on release, and
  not the size classes 10.7.2 sketched: 6.6.12 requires that two released
  neighbours become one block large enough for their sum, and a class list
  hands back two blocks of the class they came from however they lie in
  memory. A release names only its offset, because a table of live blocks
  remembers the length — which also lets the allocator refuse a release of
  something it never handed out. Both tables are const generics, so a
  program that allocates twice does not carry the tables of one that
  allocates ten thousand times.

- The startup message, in `audhsos-abi::startup`. A process that has just been
  created finds it in the IPC buffer of its first thread, and it says which
  handle of its table holds which role: a handle is a number, and nothing else
  tells a new program that entry two is the name server and not the memory
  server. Whoever created the process writes it — the kernel for the root
  task, the root task for every other process.

  It is a list of pairs, role and handle, and not a list of fixed positions,
  because the processes of this system are given different things: the root
  task receives one memory object per free region of memory, of which there
  are as many as the machine has, and an application receives two endpoints
  and nothing else. A reader takes the roles it knows and passes over the
  rest, so a role added later reaches an older program as nothing at all
  rather than as a shifted field. The ten roles are a table macro beside
  `error_codes!` and `object_types!`, so name, code, and lookup come from one
  place. The label spells `STARTUP` and lies below the range the kernel keeps
  for itself, which a const assertion holds to.

- `audhsos-deflate`, the compressed data format of RFC 1951 in the wrapper
  of RFC 1950 — what a PDF calls `FlateDecode` and what a PNG carries in its
  image chunks. It compresses, and it reads back what it or anybody else
  wrote. Nothing allocates: the caller gives the buffer the result goes into
  and the table the compressor finds runs with, and the functions answer how
  many bytes they wrote.

  Compressing is one pass and one decision per position: is there a run of at
  least three bytes seen before within the last thirty-two kilobytes? The
  longest one found is written as a length and a distance, and everything
  else is written as the byte it is. What makes that quick is the one table
  kept — for every three bytes, where they were last seen, and a chain back
  through every earlier place with the same three, walked a hundred and
  twenty-eight steps at most. The codes are the fixed ones the format names,
  so no table goes into the stream; a block carrying its own would be perhaps
  a third smaller again and is a second algorithm, for another day. An input
  that will not compress is carried unchanged in blocks that say so, so the
  result is never more than a few bytes longer than what went in.

  Reading is the whole format, including the block kind this crate never
  writes. That is what makes the tests worth something: streams from another
  compressor — one with a code table of its own, one that carries its bytes,
  one in the zlib wrapper — must read back as the sentence they were made
  from, and everything this crate writes must read back as what went in,
  which two property tests say over six hundred bytes of anything and over
  eight hundred bytes of what actually repeats.

  `docpdf --compress` turns it on for the written documents. The
  specification goes from 6.62 to 2.50 megabytes and the whole of
  `target/pdf/` from 13.1 to 6.2; without the flag the streams stay the plain
  operators they were, which is what makes a page readable with `less` when
  something has gone wrong with it.

- RFC 1950 and RFC 1951 under `docs/rfc/`, and the *Portable Network Graphics
  (PNG) Specification (Third Edition)* under a new `docs/w3c/`, each fetched
  twice and recorded with its checksum. The first two are what the compressor
  implements; the third states the part PNG adds and they do not — the
  filters that replace a row of pixels by its differences from a neighbour,
  which is also where the predictors of a PDF Flate stream come from. The new
  directory is the same arrangement as `docs/ecma/`, and `docpdf` files what
  is in it under `spec/` like the rest: 116 pages of it.

- `doc-svg`, and with it the figures of a document, drawn. It reads an SVG
  into the marks a PDF page is made of: paths — the shapes, every command of
  a path but the elliptical arc, the transforms, the fills and strokes with
  their widths, dashes, and winding rule — and lines of text in the standard
  fourteen fonts, with their family, size, weight, and anchor. The stylesheet
  an SVG carries is read too, because a diagram written with `class="box"`
  says nothing about its own colour otherwise; so is the marker at the end of
  a stroke, which is what makes an arrow an arrow. `docpdf` draws a picture
  that stands alone on its line, as wide as the measure and never wider than
  the picture was made, centred; a picture inside a sentence is said instead,
  and so is one whose file is missing or holds something the crate cannot
  draw.

  Two things it does without. There is no floating-point number: a length is
  a whole number of thousandths of a user unit, the way a length in `doc-pdf`
  is a whole number of thousandths of a point, so two runs on two machines
  draw the same figure to the same thousandth. And there is no trigonometry:
  a `rotate` by name is read as the nearest quarter turn, and the rotation
  that points a marker along its line needs no angle at all, because the
  direction of the line is the rotation — for a unit vector `(dx, dy)` the
  matrix `[dx dy -dy dx]` turns the marker exactly that far. The unit vector
  needs one square root, and that one is an integer square root of an
  integer.

  The markup comes from `doc-html`, whose tokenizer and tree are now public
  for it: an SVG is XML, and tags, attributes, text, and a tree are all an
  SVG reader needs of a parser. What stayed private is everything that knows
  what an element *means*, which is HTML's alone. The seven figures of the
  ECMAScript specification come out as 1055 pages of PDF still does, with the
  prototype diagrams and the module graphs drawn in place of the lines that
  named them.

- `doc-html`, and with it a third kind of document this repository can turn
  into a PDF. It is an HTML parser that produces the blocks and inline
  runs `doc-markdown` produces, so everything below it — the layout, the page
  breaking, the outline, the link table — is the same code for both. `docpdf`
  gains a `spec/` section for what comes out, and every HTML document under
  `docs/` is filed there: `docs/ecma/ecma262.html` becomes
  `target/pdf/spec/ecma262.pdf`, a thousand pages written in a third of a
  second.

  One rule carries the crate: an element the tables do not name is read as
  though it were not there, and its children take its place. A page made of
  custom elements therefore comes out as a document rather than as a list of
  tags nobody wrote a case for, and the tables stay short enough to read.
  What they say is that an element is dropped with everything in it, stands
  on its own line, is set in a face of its own inside a line, or is none of
  those. An element that carries the class `inline` is read in a line
  whatever its name would otherwise mean, which is how an equation written
  between two halves of a sentence stops cutting the sentence in three.

  The `emu-` elements of ecmarkup are named in those tables, because a custom
  element has no display of its own once its stylesheet is gone and this
  repository holds a seven-megabyte document written in them. Without the
  names, a grammar production, its `::`, and each of its right-hand sides
  would come out as one paragraph with everything in it. With them, a
  production is a block of fixed-pitch lines and `emu-alg` is the ordered
  list it already was.

  An `img` becomes an image run carrying the file it names and what it says
  it shows. What becomes of that is the renderer's: `docpdf` draws a picture
  that stands alone on its line and says `[image: …]` for one inside a
  sentence.

- ECMA-262 under `docs/ecma/`, the ECMAScript language specification as
  `https://tc39.es/ecma262/` served it on 2026-09-07, with the seven images it
  names beside it under `docs/ecma/img/`. Everything was fetched twice and is
  recorded with its checksum. That URL is the editor's draft rather than a
  numbered edition — the most recent yearly snapshot plus every finished
  proposal, moving whenever one lands — so the file is the citable thing and
  the link is not: these bytes are the draft of 2 September 2026, the
  eighteenth edition in progress.

  What is kept is the contents of the page's `<div id="spec-container">`: the
  specification from its title to the last line of the copyright annex, and
  none of the website around it — no menu, no search box, no shortcut help,
  no stylesheets, no scripts. Three things are added and nothing else is
  changed: a minimal `html`, `head`, and `body` so the fragment is a document
  with its encoding declared, a `title`, and a comment stating the source and
  these changes, which is the notice Ecma's licence asks for. The image links
  are the relative `img/…` paths the document already carries, so they now
  resolve to the copies stored here and the file reaches no network at all.

  The directory is new because the document is not an RFC, and it is the same
  arrangement D-59 records for `docs/rfc/`: nothing compiled, linked, or read
  at run time, rule R8 untouched. Nothing in the workspace implements the
  standard yet.

- Two user threads that meet, and a driver at ring three. Five new programs
  under `user-test-programs`: `ipc_client` and `ipc_server`, which are a call
  and a reply with a badge, four words, and a handle to a memory object both
  processes end up mapping; `fault_handler`, which receives the fault messages
  of another process and either answers, repairs, or ends it;
  `write_unmapped`, whose fault a handler can do something about; and
  `notification_waiter`, which takes ISA line zero, binds it to a bit of a
  notification, programs the interval timer through a range of I/O ports, and
  waits for the bit.

  The interval timer and not the local APIC timer: that one is the kernel's
  own, it carries a vector of its own, and the vector plan gives it no global
  system interrupt, so no interrupt object can name it. ISA line zero reaches
  the I/O APIC through the interrupt source override the tables carry, and
  programming it is three port writes — which makes the one program cover the
  interrupt path, the port path, and the notification path from ring three.

  `tests/ipc.rs` reads what the pair left: the badge, the words, the handle
  that names the same memory in both processes, a message of no words, one of
  the widest payload, one word too many, a receive that refuses to wait, a
  sender killed while it waited, and an endpoint destroyed under a waiter. The
  two queues of one endpoint cannot both hold a waiter at once — whichever
  side arrives second meets the first — so the QEMU test shows them one at a
  time and the host test of `kernel-ipc` shows them together.
  `tests/isolation.rs` gains the fault handler: the message with the reserved
  label, the kind, and the address; a reply that resumes the thread into the
  instruction it faulted on, where it faults again; a handler that gives up
  and ends the process; and one that maps a page at the address the fault
  named, answers, and lets the thread run on.

  A program that has more to report than two return words hold writes into a
  page the kernel shares with it: its own message area is where the messages
  of the test are, and a log kept there would be overwritten by the very
  message it is about.

- The twenty-one calls the system call table was still missing, which
  completes it: `process_set_fault_handler`, `endpoint_create`,
  `endpoint_badge`, the six endpoint operations, the four notification
  operations, the three interrupt operations, the three port operations,
  `memory_create_device`, and `system_info`. `kernel_syscall::calls::
  UNIMPLEMENTED` is empty, and no call of the interface answers
  `Unsupported` any more.

  `Environment` grows the seam to a second buffer — `with_buffer`, which
  reaches the IPC buffer of a frame — beside the port, interrupt, memory-map
  and firmware questions the new calls ask. `Reply` grows `blocked`, which is
  what a call whose caller has no result yet leaves: the dispatcher writes
  neither the status word nor the return words, and the thread that
  completes the rendezvous writes them into the buffer of the thread it
  wakes. It also grows the words of a result that does not fit into two
  return words, which go into the message area of the caller's own buffer
  with label zero and handle count zero: `system_info` reports twenty and
  says so in its first return word, and `thread_info` reports the three of a
  fault beside the state and the kind.

  A handle is now a reference. `handle_close` and the close of a dying
  process's list release it, `handle_duplicate`, `process_install_handle`,
  and the handle installation of a transfer take one, and when the last one
  goes the object is destroyed — which for an endpoint, a notification, and a
  reply object wakes everyone who waited (D-75). A process and a thread each
  hold one reference to themselves besides, because a process ends when it is
  killed and a thread when the reaper has given back what it held, whatever
  handle still names it; `Pool::force_release` is what those two do.

  `fault::deliver` builds the fault message in the faulting thread's own
  buffer — the reserved label of its kind, the address, the instruction
  pointer, and the error code — and performs a `call` on the fault handler
  endpoint of its process. The thread is then blocked as any caller is, and
  the reply resumes it at the instruction it faulted on. A process with no
  handler, a handler endpoint that is gone, and a reply pool with no slot
  left all end the same way, in `Faulted`. `Exception::fault` in
  `kernel-core` is the mapping from vector to kind, and
  `KernelEnvironment` gains the devices of the machine and the ACPI pointer
  the bring-up read.

  In QEMU, `every_syscall` walks the whole table: every call answers exactly
  one error, and every call whose success a single thread can observe answers
  a success as well. The six endpoint calls whose success is a rendezvous are
  the exception — a thread that sends with nobody receiving waits for ever —
  and the `ipc` image covers those.

- The two hardware seams the system call layer of Phase 6 needs.
  `kernel-hal-api` gains `paging::FrameBytes`, which reaches a frame as
  bytes — the seam a second IPC buffer is read and written through — with
  the double `MemoryFrameBytes` and the implementation of the physical
  window. And it gains `device::Devices`, one bound over
  `InterruptController` and `PortAccess`, because the four calls that need
  them are four calls of one table and the kernel environment carries what
  they need in one field; the double is `RecordingDevices` over the two that
  exist. The feature `port-io` stops being unused: `kernel-hal-x86_64`
  enables it.

  In the adapter, `Ports` is the `PortAccess` implementation and
  `DeviceAccess` joins it with the interrupt controller. `instructions`
  gains `read_port_u16`, `write_port_u16`, and `read_port_u32` beside the
  three it had, which are three new `asm!` sites; the budgets rise with
  them.

- The crate `kernel-ipc` at `crates/kernel/ipc`, layer 3: the rendezvous
  state machine over the object pools and the scheduler. Endpoints with a
  queue of senders and one of receivers, reply objects, notifications,
  message transfer, interrupt delivery, and what a destroyed object owes the
  threads that waited on it.

  Every endpoint operation is two steps, because a message moves through two
  IPC buffers and nothing in this crate reaches a frame or an address space.
  The first step finds the peer or queues the caller; the caller then copies;
  the second step says what became of the two threads. Between the two steps
  the endpoint holds neither of them, which is what makes a refused copy
  leave nothing behind — and `undo_meeting` puts the peer back at the front
  of its own priority, where the meeting took it from, because nothing runs
  between the meeting and the copy.

  `transfer` is the one function that moves a message, and its order is what
  makes a refused message change nothing: the header is validated first,
  then every handle is resolved in the sender's list and checked for
  `TRANSFER`, and only then are the words copied and the handles installed.
  A handle without that right therefore fails before any other handle of the
  same message is installed. Installation stops when the receiver's list is
  full: the message is delivered, the receiver's handle count says how many
  arrived, and its status word carries `PARTIAL`, which is the error flag of
  2.6.2 and not an error. The reserved label range is checked at the entry
  of `ipc_send` and `ipc_call` and not here, because the fault message the
  kernel builds carries such a label by construction.

  Every operation returns an `Outcome`: whether the caller blocks, its
  status and return words when it does not, which thread became ready and
  what goes into its buffer, and whether the caller should switch. A
  destroyed object returns `Waiters`, which hands out the threads it left one
  at a time — there can be as many of them as the machine has threads, and
  each needs its own buffer written (D-75).

  Two things the writing settled. `WaitQueue` keeps its operations in
  `kernel-objects`, beside the pool its links thread through, because a
  method has to live in the crate that defines the type and the queue is a
  field of `Endpoint`; `kernel-ipc` is the rendezvous that uses it.  And a
  thread queued as a sender has to say what it asked for, because whichever
  side arrives second completes the meeting: `Queue` therefore has three
  variants, `Senders` and `Callers` in the senders queue and `Receivers` in
  the other, and a cancellation treats the first two alike.

- One row in the transition table of `kernel-sched`: `BlockedSend` plus
  `BlockReply` is `BlockedReply`. It is the only transition from one blocked
  state to another, and it is the queued caller of `ipc_call`, which waited
  for a receiver and waits for the answer once one has taken its message —
  without ever having been ready in between, which is what makes the send
  and the wait of a call atomic from the receiver's point of view.

- The six object structures of Phase 6 in `kernel-objects`: `Endpoint` with
  a queue of senders and one of receivers, `Reply`, `Notification`,
  `Interrupt`, `IoPortRange`, and `SystemControl`, which holds nothing and
  therefore has no pool — a capability to it is the whole of the right to
  create interrupts, port ranges, and device memory. Their five pools take
  their sizes from `config` directly rather than becoming parameters of
  `Objects`: together they stay under 200 KiB against the 1.2 MiB the four
  parameterized pools reach, so a host test can still hold a machine with
  all of them at full size, and the signature of everything that touches
  the machine stays four parameters wide instead of nine.

  A `Thread` now carries two link pairs. The run queues of `kernel-sched`
  use `queue_links`, the wait queues use `wait_links`, and a thread is in
  at most one of the two at a time, because a thread in a run queue is
  `Ready` and a thread in a wait queue is blocked. They are separate
  fields because `Scheduler::dequeue` corrects the head, the tail, and the
  ready bitmap of a run queue after it unlinks: handed a thread whose
  links pointed into an endpoint queue it would splice that queue and
  leave the endpoint naming a thread that is no longer in it. Beside the
  links the thread carries `wait`, which names what it waits on so that a
  cancellation finds the queue without searching every endpoint, and
  `fault`, which is what `thread_info` and a fault message report.

  `WaitQueue` orders by priority and then by arrival: a thread goes behind
  the last thread of a priority at least its own, so the walk is bounded by
  the length of the queue and no second structure carries the order. The
  position is fixed at that moment; a later `thread_set_priority` does not
  move a thread that already waits. The queue lives beside the pool its
  links thread through and not in `kernel-ipc`, because its operations need
  that pool.

  `Objects` gains `retain`, `destroy`, and `capacities`. `destroy` is the
  one place a reference count of zero turns into the destruction of an
  object; what destruction owes the threads that waited travels back to the
  caller in `Destroyed`, because waking a thread needs the scheduler and
  writing its status word needs its IPC buffer. `counts` reports nine
  numbers rather than four, the eight pools and the handle arena, which is
  what `system_info` will report. `HandleArena::close_all` becomes
  `close_next`, so that every entry a dying process held passes through the
  caller's release path one at a time: a count is not enough once a handle
  is a reference.

- The label range the kernel keeps for its own messages, in
  `audhsos_abi::ipc_buffer`: `KERNEL_LABEL_BASE` is the first reserved
  label, `FAULT_LABEL_BASE` is the same value, and the label of a fault
  message is that base plus the code of its `FaultKind`, so the six kinds
  occupy the first six labels and 250 are left for the kernel messages of
  later phases. `is_kernel_label`, `fault_label`, `fault_kind_of`, and
  `Message::is_kernel_label` read it. The range is reserved rather than
  merely documented because `ipc_send` and `ipc_call` refuse such a label
  before anything is copied; the check is at their entry and not in the
  transfer, which exists to carry the one message that has to have one.

  Beside it two smaller pieces the phase needs: `Error::Cancelled`, which
  is what a thread finds in its status word when `thread_suspend` took it
  out of a wait queue, and `layout::MAX_RESULT_WORDS`, the width of a
  system call result that does not fit into two return words and goes into
  the message area of the caller's own buffer instead.

- The fuzz target `rsa` and three real chains, step R6 of the RSA track,
  which is the end of it.

  The target builds a key and a signature out of the same input and
  verifies one against the other under whichever of the six schemes the
  first byte names. Nothing in it asserts that a signature verifies — a
  random string almost never is one, and asserting that it is not would be
  asserting that the fuzzer is unlucky. What it asserts is that a key that
  parses reads back as the key it was built from, and what it watches for
  is time: everything it reaches is bounded before it runs, so a
  verification that took long would be a bound that is missing. The corpus
  holds a valid signature under each of the six schemes, the eight
  malformed encodings the unit tests refuse, and two inputs that are not a
  key at all.

  `tools/tls-probe` reaches `www.ietf.org`, `www.rust-lang.org`, and
  `www.bbc.co.uk` — the three chains section 11.15 named as the cost of
  the omission. They do not exercise the same thing.
  `www.rust-lang.org` is RSA the whole way, a 2048-bit leaf under a
  2048-bit intermediate under the 4096-bit `ISRG Root X1`.
  `www.bbc.co.uk` is the same shape under `GlobalSign Root R46` with a
  `sha384WithRSAEncryption` link in it. `www.ietf.org` serves an ECDSA
  chain whose root is cross-signed with RSA, so the same host verifies
  through RSA under `ISRG Root X1` and through P-384 under
  `ISRG Root X2` — two anchors, two algorithms, one connection.

  The default anchor changes from `GTS Root R4` to `GTS Root R1`, because
  Google moved `*.google.de` from a P-384 root to an RSA one while this
  work was going on. The probe's own default host stopped verifying
  without a line of its code changing, which is the plainest argument for
  this whole track there is. `GTS Root R4` stays in `anchors/` for the
  record, `ISRG Root X2` joins it as the P-384 anchor that a live chain
  still reaches, and each of the five is recorded with its fingerprint and
  the trust store it was taken from.

- `audhsos-tls` offers and honours the RSA signature schemes, step R5 of
  the RSA track, and the seam section 11.11 named as open is closed.

  Six code points join `signature_algorithms` in the `ClientHello`, so it
  now carries nine. The three `rsa_pss_rsae_*` are accepted in a
  `CertificateVerify` over an RSA key. The three `rsa_pkcs1_*` are
  refused there, by an arm of their own so that the refusal is visible
  rather than a fall-through — RFC 8446 section 4.2.3 gives those code
  points exactly one meaning, that a certificate may be signed that way,
  and forbids them in a handshake signature (D-82). Offering what one
  refuses is not a contradiction here: the offer is about the chain, the
  refusal is about the signature the server makes itself, and both
  directions have a test.

  `MAX_SPKI` goes from 128 to 550, which is what an RSA-4096 subject
  public key information occupies — fifteen for the algorithm identifier,
  five hundred and twenty-six for the inner sequence of two integers, five
  for the bit string, four for the outer sequence. The 160-byte buffer
  that holds the signed content does not change: the transcript hash is
  the cipher suite's, which is SHA-256 or SHA-384 and never SHA-512,
  however the signature is hashed.

  The replay of RFC 8448 now checks the server's signature. It did not
  before, and the reason was that the trace signs with
  `rsa_pss_rsae_sha256`. The `CertificateVerify` of the simple 1-RTT
  handshake verifies through `crypto-rsa` under the key section 2 of that
  document prints, against the transcript this crate computes, and fails
  against a transcript one bit different. The key is a thousand and
  twenty-four bits, below what a certificate may carry (D-79), so the
  chain around the signature stays stubbed and the signature inside it
  does not. The whole path is walked in the state-machine test instead,
  twice: against a server with a two-thousand-and-forty-eight-bit RSA
  chain and against one at four thousand and ninety-six.

  `audhsos-tls` gained no dependency for any of this. The crate table of
  section 11.3 said it would take `crypto-rsa`; a handshake signature is
  verified the way a certificate signature is, through
  `SubjectPublicKey::verify`, so the edge that carries RSA into the client
  is the one to `audhsos-x509` that was already there. The table is
  corrected.

- `audhsos-x509` reads and verifies RSA, step R4 of the RSA track. `oid`
  gains `rsaEncryption`, the three `sha*WithRSAEncryption` arcs,
  `id-RSASSA-PSS`, `id-mgf1`, and the three hash identifiers, each with
  the section that assigns it.

  `SignatureAlgorithm::parse` had one rule for every algorithm — it
  called `finish` on the identifier's fields and so demanded the
  parameters be absent — and now has a rule apiece. Absence stays the
  only right answer for ECDSA and Ed25519. For the three RSA identifiers
  NULL and absent are both right, which is what RFC 4055, section 5
  says and what the old rule got wrong. `id-RSASSA-PSS` is a third rule:
  its parameters are required, and only the three sets that pair a hash
  with MGF1 over that same hash and a salt as long as its output are read
  (D-81). A set with a salt of another length, a mask over another hash,
  an unknown hash, or a mask function that is not MGF1 is refused.

  `SubjectPublicKey` gains an `Rsa` variant holding the modulus and the
  exponent as borrowed slices, parsed from the inner `RSAPublicKey` of
  RFC 3279, section 2.3.1. The DER reader needed nothing new for it:
  `read_integer` already strips the leading zero of a positive integer
  and refuses a negative one. `check_usable` applies the size bound of
  D-79 — two thousand and forty-eight to four thousand and ninety-six
  bits — which is what makes an out-of-range anchor a refusal rather than
  a path that reaches nothing, and it is here rather than in `crypto-rsa`
  for the reason that decision gives.

  The builder gains RSA keys over the fixed pairs of D-83, and three
  sizes stop fitting: `MAX_CERTIFICATE` goes from a kibibyte to two,
  `TestKey::public_key` from a 97-byte array to a 526-byte one, and the
  signature buffers from 128 bytes to 512. Two key pairs, of two thousand
  and forty-eight and four thousand and ninety-six bits, join the test
  sources with the `openssl genrsa` invocation that made them.

- `crypto-rsa` gains MGF1 and EMSA-PSS-VERIFY, step R3 of the RSA track.
  RFC 8017, appendix B.2.1 is the mask and section 9.1.2 is the
  verification, with three of that section's parameters fixed rather than
  read: the mask uses the same hash that made the digest, the salt is as
  long as that hash's output, and the trailer is `0xBC`. That is what
  RFC 8446 fixes for the three `rsa_pss_rsae_*` schemes, which are the
  only PSS this client offers (D-81). The salt length in particular is
  not recovered from the position of the separator, because a verifier
  that recovered it would accept a salt of any length.

  Each of the five inconsistencies section 9.1.2 names has a test, and
  each is a block laid out by hand and then signed with a private
  exponent, so what verification meets is a signature that recovers
  exactly the block the test meant: a trailer that is not `0xBC`, a
  leftmost bit set where `emBits` says there is none, padding before the
  separator that is not zero, a separator that is not `0x01`, a salt one
  byte short and one byte long, and a recovered salt that `H` was not
  computed over.

  A two-thousand-and-forty-eight-bit key pair joins the test sources for
  the one case the RFC 8448 key cannot carry: PSS with SHA-512 needs a
  hundred and thirty bytes of encoding and that key has a hundred and
  twenty-eight. It was made once outside this repository with
  `openssl genrsa 2048` and is recorded with the command that made it,
  which is the arrangement D-83 sets out.

- `crypto-rsa`, step R2 of the RSA track: the public key with the bounds
  that belong to the primitive, and PKCS #1 v1.5 verification. The key
  takes a modulus that is odd, has its top bit set, and is no wider than
  the arithmetic allows, and an exponent that is odd and at least three.
  It does not take the lower bound on the key size: that is a rule about
  certificates and belongs where certificates are judged (D-79). One test
  in the file says so by name — the thousand-and-twenty-four-bit key of
  RFC 8448, section 2 is accepted here, and no chain will ever carry it.

  The encoding is built and compared, never parsed (D-80). The three
  `DigestInfo` prefixes are the byte strings RFC 8017, section 9.2 note 1
  writes out, each with that citation beside it, and a test checks the
  block this crate builds against them field by field. What the choice
  buys is the eight refusals underneath it, each of them an encoded
  message a decoding verifier would accept, signed with the private
  exponent of that key so the arithmetic recovers it exactly: a padding
  of seven `0xff` bytes, a `DigestInfo` moved into the block, bytes after
  the digest, a separator overwritten, a first byte that is not `0x00`, a
  second that is not `0x01`, a `DigestInfo` whose `SEQUENCE` carries an
  indefinite length — which PKCS #1 v1.5 allows and this crate refuses,
  the incompatibility D-80 states — and Bleichenbacher's forgery against
  an exponent of three, which is not signed at all but is the integer cube
  root of a block with a short padding and a long tail.

  Verification has one error for every way it can fail. Which way it was
  is exactly what the sender would like to know.

  Signing is behind `test-signing` and is one call into `pow_wide` with
  the private exponent. No key is generated (D-83).

- `crypto-bignum`, step R1 of the RSA track: limb arithmetic over slices,
  and a `Modulus` that arrives at run time. `crypto-ec` kept its four
  `Params` implementations, whose modulus, inverse, and conversion
  constant are known when the code is compiled, and gave up the three
  operations underneath them — `montgomery`, `add_limbs`, and `subtract`,
  which already took their modulus as an argument. Those now live in the
  new crate over `&[u64]` rather than `[u64; N]`, together with the
  comparison the in-place shape of the other two needs, and `crypto-ec`
  imports them. Its P-256 and P-384 suites are what says the move changed
  nothing: they pass unaltered.

  What is new above them is `Modulus`, which derives at run time what
  `Params` writes down. `n0inv` is `-m^-1` modulo `2^64` by Hensel
  doubling — an odd modulus is its own inverse modulo eight, so five steps
  carry three correct bits past sixty-four — and `R2` is `2^(128*used)` by
  that many modular doublings, eight thousand one hundred and ninety-two
  of them for a four-thousand-and-ninety-six-bit key, paid once. One width
  is held and the used count decides every loop bound (D-78), so a
  two-thousand-and-forty-eight-bit key costs a
  two-thousand-and-forty-eight-bit multiplication and a
  four-thousand-and-ninety-six-bit frame.

  `pow` is left-to-right square-and-multiply and is not constant time; the
  crate documentation states that as the design and says what holds it up,
  which is the boundary rather than the code — no secret enters this
  crate. The exponentiation has two doors: `pow` takes the exponent as a
  `u64`, which is what verification needs, and `pow_wide` takes it as
  bytes, which is what signing a test certificate with a private exponent
  needs. Section 11.15.2 records the second one, which the plan implied in
  prose and left out of its sketch.

  The tests are a schoolbook reference in the test module — quadratic
  multiplication, binary long division, no Montgomery form anywhere — and
  properties against it at one thousand and twenty-four,
  two thousand and forty-eight, three thousand and seventy-two, and four
  thousand and ninety-six bits. The round trip of catalog 6.6.55 signs
  with the private exponent of the key RFC 8448, section 2 prints and
  verifies with its public one.

- `net-http`, the HTTP/1.1 client (D8, 12.6.11). A request written into
  the caller's buffer with every field checked before a byte of it goes
  down: a value carrying a carriage return is a value that ends its field
  and begins another, so a client that writes one has let whoever supplied
  it write a header of its own choosing. `Host` and `Content-Length` come
  from the fields of the request and never from the caller's header list,
  because RFC 9112, section 3.2 has one `Host` in a message and a second
  length is a second framing.

  The response decoder takes at most one line of the head per call. That
  is what keeps a byte of the body from ever being copied into the buffer
  the head is assembled in, and it is what makes a response split at any
  boundary decode to what the whole of it decodes to — which is a property
  test over every split there is, not a hope.

  Framing is decided once, in the order of RFC 9112, section 6.3, and
  where that list leaves two readings this client takes neither. Point 3
  lets a recipient prefer `Transfer-Encoding` over `Content-Length` and
  says in the same paragraph that such a message ought to be handled as an
  error; this one does the latter, because a preference rule is a second
  reading with a tie-breaker rather than one reading, and two readings of
  one message is the whole of request smuggling. Two `Content-Length`
  fields that disagree go the same way; two that agree are the value they
  agree on. The obsolete line folding of section 5.2 is refused although
  that section has a user agent unfold it, for the same reason: a folded
  value is a value whose length is not its line's length.

  What is left is four framings and no ambiguity — no body, chunked, a
  declared length, and a body that ends at the close, which is why the
  caller has to say when it did. Redirects are reported with their
  location and never followed (D-88). Catalog 6.6.49, fuzz target
  `http_response`.

- `net-stack`, the facade (D9, 12.6.12). One interface, one `poll`, one
  `poll_at`, and under them every other crate of the track: frames and
  ARP, both internet layers with their shared reassembler and their two
  `ICMP`s, UDP sockets and TCP connections, address configuration by DHCP
  and by router advertisement with duplicate address detection, and the
  resolver. A server process is a loop around `poll` and nothing else.

  The frames that have been written wait in a queue in memory the caller
  supplied, and the layers are asked for new work only when that queue is
  empty. That is what makes a transmit buffer of one frame enough:
  nothing is produced while there is a backlog, so nothing is lost and
  nothing overtakes anything. One received frame can make several go
  out — an answer to it, and the datagram that was waiting for the
  neighbor it just taught the cache about, cut into as many pieces as the
  MTU needs — and a driver with a full ring can take none of them at that
  moment.

  A handle is an index and the generation of the slot it names. A bare
  index is a handle that comes back to life — the socket is closed, the
  slot is used again, and a caller holding the old number is reading
  somebody else's socket with no error anywhere — and the answer is the
  kernel's. A slot that has been through every generation hands out no
  more handles, which costs one slot of the table and is the only answer
  that keeps the guarantee.

  Two limits are the caller's and the rest are this host's. Sockets and
  connections are what an application sizes; routes, neighbors, held
  datagrams, reassembly buffers and prefixes are properties of a host with
  one interface, whatever runs on it, so they are constants that say what
  they are rather than five more numbers in a type.

  Neighbor Discovery does not go through either sender, and the reason is
  the hop limit: RFC 4861, section 7.1 requires 255 and that is the whole
  of what makes the protocol link-local, so a message written with the
  default is one every receiver is right to throw away. It needs no route
  and no neighbor resolved either — which is fortunate, because resolving
  one is what it is for. The address configuration client is the same case
  for the same reason: a host with no address has no route.

  Connecting to a list of addresses and connecting to a name are two
  operations. `connect_to_any` tries a list in the order it is given,
  moving on when a candidate times out or is reset; `connect_to_name`
  resolves, orders what came back by RFC 6724, and hands that list to the
  same loop. They are not raced: Happy Eyeballs is a policy about how much
  of somebody's network to spend on a guess and belongs above a stack. The
  policy table of RFC 6724 is written over IPv6 prefixes with IPv4
  standing in as the mapped range, which D-69 refuses outright, so that
  one row is read as the row of the IPv4 family rather than by forming an
  address the rest of the stack would reject (D-88). Catalog 6.6.50.

- RFC 6724, RFC 9110, and RFC 9112 join the reference documents under
  `docs/rfc/`, each fetched twice and recorded with its checksum. They are
  what D8 and D9 read: the address selection, the HTTP semantics, and the
  HTTP/1.1 message syntax. The README gains a section for the first and
  one for the other two.

  Three passages are why the files are here rather than a summary of them.
  RFC 9112, section 6.3 is an ordered list of eight rules where the order
  is the whole of the meaning, and its third rule states the error this
  client makes of a double framing in the same words this changelog does.
  RFC 6724, section 3.1 says an IPv4 private address has *global* scope,
  which is the opposite of what a reader guesses. And its policy table
  turned out to be unusable as written for this system: it keys IPv4 by
  the mapped range D-69 refuses, so what the row means here had to be read
  out of the document rather than assumed.

- `net-dns`, the message format of RFC 1035 and a stub resolver over it
  (D7, 12.6.9). A name is read with compression and written without it,
  and the read is bounded three times over — only the last of the three
  being about the bytes that arrived. A compression pointer must point
  strictly backwards, so the walk provably moves towards the front of the
  message and can never return to where it has been; the number of jumps
  is bounded besides, because a chain of pointers that yields no label is
  work no encoder asks for; and the name being assembled is bounded at the
  255 bytes of RFC 1035, section 2.3.4, which is what a message trying to
  be expensive runs into first. A pointer loop needs a pointer forwards
  somewhere in it, so the first bound catches every loop there is and the
  other two are what keep an expensive name from being merely legal.

  A decoded name is a value of its own and not a borrow. It cannot be one:
  a compressed name is not contiguous in the bytes it arrived in. And it
  must not be one: the resolver holds the name it is asking across the
  datagrams it asks in, by which time the message is gone. `A`, `AAAA` and
  `CNAME` are decoded, every other type and every class but `IN` is
  carried as the bytes of its body and stepped over, and comparison
  ignores ASCII case as section 2.3.3 requires.

  The resolver asks both types at once, each with its own transaction id,
  its own attempt counter and its own place in the server rotation, under
  one deadline, so a family that never answers costs its own attempts and
  nothing more. A response is believed only when four things agree — the
  source address is one of this resolver's servers, the source port is 53,
  the id is the one that went out, and the question section is the
  question that was asked — and the id is kept across retries, because a
  fresh one per retry makes every answer that is merely late unusable and
  leaves an attacker the same window. An alias chain is followed inside
  the answer it arrived in, and where it ends at a name that answer
  carries no address for, that name is asked on its own under the same
  deadline and the same budget of eight links (D-87). A response longer
  than the 512 bytes RFC 1035, section 4.2.1 allows a server that was told
  of no larger buffer is not read at all. Catalog 6.6.47, fuzz target
  `dns_message`.

- `net-dhcp`, the client of RFC 2131 (D7, 12.6.10). IPv4 only: six states,
  the four messages between them, the negative acknowledgment that returns
  the machine to the start, and the lease timers — T1 renewal by unicast
  to the server that granted the lease, T2 rebinding by broadcast, and an
  expiry that takes the address away. The backoff before a lease is the
  one section 4.1 asks for, four seconds doubled to sixty-four with a
  uniform second either way; after it, the rule of section 4.4.5 takes
  over, half of what is left until the next deadline and never below
  sixty.

  The BROADCAST flag is set until the address stands. RFC 2131,
  section 4.1 has that flag for exactly one deadlock, and states it in the
  words of a document that had watched it happen: a host that cannot
  accept an IP datagram addressed to an address it has not configured
  cannot be told the address it is being given. With the flag set the
  server answers to 255.255.255.255, the wildcard socket on port 68 takes
  it, and no layer below has to know about an address this host does not
  yet have; from the bound state on the flag is clear, because by then a
  unicast reply arrives. It costs two broadcast frames per lease.

  Options are read strictly: padding skipped, the end marker required, an
  unknown option stepped over, and one whose length reaches past the block
  an error rather than a short read. A subnet mask whose bits do not run
  together is refused, because it is no prefix and a route from it would
  be a guess; so is an address no host can hold — the unspecified one, the
  limited broadcast, a multicast group, a loopback address — and so is an
  acknowledgment with no mask, no lease time or no server identifier. In
  each case the request stands and is asked again, and `Lease::from_reply`
  is public so that which of them it was is a question a caller can ask
  rather than something the client swallows. The first offer that carries
  a server identifier wins, because collecting offers would need a timer
  and a policy for a choice this system has no basis to make (D-87).

  Both crates write a complete UDP datagram into the caller's buffer and
  name the two addresses it was written for, which is D-84 one layer up,
  and both take a response as the payload with the address and port it
  arrived from — the three things a receive record of `net-udp` carries.
  In both, the attempt counter and the backoff move only once the datagram
  is in that buffer, so a buffer with no room for one costs nothing.
  Catalog 6.6.48.

- RFC 1035, RFC 3596, RFC 2131, and RFC 2132 join the reference documents
  under `docs/rfc/`, each fetched twice and recorded with its checksum.
  They are what D7 reads: the DNS message and its compression, the `AAAA`
  record, the DHCP protocol, and the option catalog. The README gains a
  section for each pair.

  Two passages are the reason the files are here rather than a summary of
  them. RFC 1035, section 4.1.4 says a pointer replaces "a list of labels
  at the end of a domain name" — the end, which is what makes a pointer
  the last thing in a name and what says the name goes on where the
  pointer stood and not where it pointed; a reader who has only the
  picture of the two-octet form gets that wrong. And RFC 2131,
  section 4.1 states the deadlock the BROADCAST flag exists for as a fact
  about implementations of the day, which is what turns the flag from an
  option into the answer to a question this client would otherwise have
  had to guess at.

- RFC 8017, RFC 4055, RFC 5756, and RFC 3279 join the reference documents
  under `docs/rfc/`, each fetched twice and recorded with its checksum.
  They are what RSA verification reads: PKCS #1 for the primitive and both
  encodings, the two X.509 documents that name the algorithms and their
  parameters, and RFC 3279 section 2.3.1 for `rsaEncryption` and
  `RSAPublicKey`. The README gains a section for the four and a second for
  what was read and left out, and the RFC 3279 entry under *What P-384
  does not need* is corrected: it was kept out because RFC 5480 restates
  `ECDSA-Sig-Value`, and that reason says nothing about the RSA key, which
  no later document restates.

  Nothing is implemented yet. The documents are here so that the plan can
  cite sections rather than recollection — among them one correction the
  plan needed: RFC 4055 section 5 requires the parameters of
  `sha256WithRSAEncryption` and its two siblings to be NULL and requires
  an implementation to accept them absent as well, so the parser has to
  take both forms and not, as first written down, only the present one.

- RFC 2313, PKCS #1 version 1.5, joins the reference documents, fetched
  twice and recorded with its checksum. It was listed as not needed, and
  as an implementation reference it still is not: RFC 8017 delegates
  nothing to it and names it only informatively. It is here because D-80
  refuses a `DigestInfo` that is BER but not DER, and that refusal is a
  claim about this document. From the source the claim is sharper than
  from RFC 8017's summary of it. Version 1.5 does not merely permit the
  looser encoding: its sections 10.2.3 and 10.2.4 define verification as a
  BER decode followed by a digest comparison, so the two specifications
  describe two different operations. The refusal is a deliberate
  incompatibility and section 11.15.1 now says so. The document also
  settles what could until now only be inferred — it carries no table of
  `DigestInfo` prefixes, indeed no byte string at all, so the constants of
  RFC 8017 section 9.2 note 1 have one source and not two.

- RSA verification is planned rather than deferred: section 11.15 of
  document 11, decisions D-77 to D-83, catalog section 6.6.55, and steps
  R1 to R6 in the roadmap and in the order of work. Nothing is
  implemented.

  Two things the planning turned up are worth naming here, because both
  contradict what was written down before. `crypto-ec::montgomery` cannot
  serve an RSA modulus as it stands: it is generic over the limb count,
  which is what section 11.2 said, but its `Params` carries the modulus
  and the conversion constants as associated constants, and a certificate
  brings its modulus at run time. The arithmetic therefore moves to a
  crate of its own (D-77), keeping the three free functions that already
  take a modulus as an argument. And the RSA key printed in RFC 8448
  section 2 is 1024 bits, not 2048 as this changelog's previous entry and
  the reference README first said: it is below what a certificate may
  carry (D-79), which makes it a vector for the primitive and never a
  chain. Section 11.2, section 11.11, and the reference README are
  corrected accordingly.

- The model-test runner refuses a run that reached nothing.
  `ModelTest::required` names the states a run's sequences have to arrive
  at and `ModelTest::reached` reads back what the model arrived at; a run
  in which every sequence passed and one of those names was never reached
  fails as `ModelFailure::Vacuous`. That is the one way a model test
  rots — the generator drifts, or the component grows a state the
  operations no longer reach — and until now reaching nothing looked
  exactly like reaching everything and finding no fault. Both hooks
  default to nothing, so the seven existing model tests are unchanged.

- A model test of the neighbor cache under Neighbor Discovery
  (catalog 6.6.54): one neighbor, the five states of RFC 4861,
  section 7.3.2 and the schedule of its section 10 written beside the
  cache rather than out of it, driven by generated sequences of packets,
  advertisements, solicitations, waits, and polls. It names all eleven
  states and events it must arrive at, and a second run against a model
  with the stale-to-delay transition removed shows that a regression
  there is found and shrunk to a handful of operations.

- Every system call of this kernel, made from ring three.
  `tests/syscalls.rs` runs `every_syscall`, a program that walks the whole
  table and writes down a pair per call — the number and the status word —
  so the tests read the log rather than the order the program went in.
  Sixty answers to forty-one calls: each of the twenty this phase
  implements answered a success once and an error once, and each of the
  twenty-one it leaves to Phase 6 answered exactly the refusal the table
  of the interface asks for — `Unsupported` where the call is reachable,
  `WrongObjectType` where its first argument names an object type of a
  later phase. The host tests reach every path of every call with a
  recording double; what this shows is that a user thread reaches them at
  all.

- `net-udp`, the first transport of the network stack (D5, 12.6.7). The
  datagram of RFC 768 under the checksum rule of each family: over IPv4 a
  zero means the sender computed none and the datagram is taken as it is,
  over IPv6 a zero is a datagram to discard, because RFC 8200,
  section 8.1 took away the header checksum that used to catch a
  corrupted address underneath it. A sum that comes out zero goes on the
  wire as all ones in both, so that the omitted form keeps a spelling of
  its own. The length field is what a reader believes: bytes behind it are
  padding a link layer left standing and are cut away, and a length that
  reaches past what arrived is an error — the checksum covers exactly what
  the field claims, so the two always agree.

  A fixed table of sockets above it. A socket bound to one of this host's
  addresses takes only what named that address; one bound to none takes
  everything that reaches its port, broadcast and multicast included,
  which is the form a DHCP client needs before it has an address at all.
  A port is held once, whichever address holds it. An ephemeral port is
  drawn from the dynamic range of RFC 6335, which is exactly `2^14` ports
  wide, so the low fourteen bits of two random bytes name one without the
  bias a remainder would introduce; a port already taken is answered by
  drawing again rather than by walking to the next one, as RFC 6056,
  section 3.3.1 asks, because a port beside a taken one is a port an
  observer who saw the first can guess (D-51).

  The receive ring lies in memory the caller supplied and holds
  self-describing records — the two addresses the datagram arrived
  between, the port it came from, and the payload. A record that no longer
  fits behind the last begins at the front of the buffer instead of being
  cut in two, so a payload always comes back as one slice, and one limit
  governs the whole ring instead of a slot size that is wrong for every
  datagram but one. A full ring drops the newest and counts it, and a
  datagram that would not fit an empty ring is refused at entry.

  The crate sends nothing, and therefore depends on no internet layer at
  all: it writes a datagram for a pair of addresses and reports a datagram
  for a port nobody holds as such. Which of the two senders carries the
  one out, and whether RFC 1122, section 3.2.2 allows an ICMP error for
  the other, are decisions of layers that hold the header fields those
  rules are about (D-84). Catalog 6.6.45.

- `net-tcp`, the state machine of RFC 9293 (D6, 12.6.8). The eleven
  states, active and passive open, and the sequence arithmetic every one
  of their decisions rests on — a comparison of distances on a circle of
  `2^32` and never of magnitudes, so that the wrap at the top of the range
  costs nothing and the one case the relation cannot decide is the one a
  window of 65535 bytes cannot produce.

  The two windows are byte rings the caller supplied. A segment that
  arrives out of order is written straight to its place in the receive
  ring, because its sequence number says where that place is, and a short
  list of ranges remembers which parts have arrived; when the gap in front
  of them closes the ranges grow together and the bytes are readable
  without having been copied a second time. A segment's payload on the way
  out is a borrow into the send ring and never a copy, which is why a run
  stops at the physical end of the buffer rather than wrapping around it:
  the cost is one short segment per wrap, and what it buys is that a
  retransmission is the same borrow again.

  The retransmission timer is RFC 6298 with Karn's rule — a segment sent
  twice yields no measurement, and the backoff it earned stands until an
  unambiguous one arrives — and the attempts are counted per segment as
  RFC 1122, section 4.2.3.5 counts them, so a connection that loses one
  segment in each of nine rounds is not a connection that gives up.
  Congestion control is Reno of RFC 5681: slow start, congestion
  avoidance, and a fast recovery in which the third duplicate
  acknowledgment sends the one segment the duplicates point at and not
  everything behind it. Acknowledgments are delayed to the second
  full-sized segment or half a second, whichever comes first, and never
  delayed for a segment that opens a gap, fills one, or arrives at a
  window this end had closed. A closed window is probed by one byte that
  does not count as sent, so the next probe carries the same byte again.

  Resets follow RFC 5961: a reset is believed only at the exact number
  expected, and one merely inside the window draws an acknowledgment,
  which costs a blind attacker the sequence number as well as the window.
  A `SYN` inside the window of an open connection is answered and never
  acted on.

  Two send pointers are kept apart, and both distinctions are ones that
  leave two ends answering each other for ever when they are not made. A
  segment that carries nothing carries the highest number ever sent and
  not the number to send next, which a retransmission timeout has wound
  back; and an acknowledgment is judged against that same highest number,
  so that an acknowledgment of everything that went out before the rewind
  is good news rather than a segment to argue with (D-85).

  Above it a connection table: a segment finds its connection by the
  four-tuple, failing that the connection listening on its destination
  port, and failing that a reset — which is the processing of state
  `CLOSED` and belongs here, because which numbers that reset carries is
  decided by header fields nothing above this crate reads.

  Ninety-nine tests and a model test. The model runs two instances of the
  machine back to back over a link that delays, duplicates, reorders, and
  drops, under a generated schedule, and holds that both streams arrive
  whole and in order, that both ends reach `CLOSED`, and that neither ever
  sends a segment at an instant at which it said it had nothing to say.
  Nothing sleeps: a sixty-second `TIME-WAIT` and a one-second timeout both
  pass in microseconds of wall clock. Fuzz target `tcp_segment` drives the
  parser, its option list, and the state machine behind them.
  Catalog 6.6.46.

- RFC 9293 under `docs/rfc/`, which is TCP in one document: the seven
  memos that amended RFC 793 over forty years, folded back into the text
  the state machine of section 3.3.2, the segment-arrives procedure of
  section 3.10.7, and the acceptance test of section 3.4 are read from.

### Changed

- Miri runs the tests of the modules that hold `unsafe`, not every test of
  the crates around them (D-76). `MIRI_TARGETS` carries a test-name filter
  per crate: `audhsos-sync` runs whole, being two `unsafe` sites and the
  cell around them, and `fuzz-support` runs `tests::counters` and
  `tests::sancov`, which test its two files that hold `unsafe`. Everything
  else in that crate — the mutators, the corpus, the pool, the dictionary,
  the options, the generator — is safe Rust that `test --host` and the
  coverage gate already cover, and interpreting it bought nothing.

  What it cost was the check. `tests::mutate` reached the same global as
  `tests::sancov` through `sancov::with_trace`, over sixty thousand
  mutation rounds, and that one module was nearly the whole of the step:
  `miri` went from 243 seconds to 4, and the full check from just over six
  minutes to two. The filters are held to the code by
  `unsafe_budget::miri_gaps`, which reads every product file of a filtered
  crate and fails the step when one holds `unsafe` and no filter names its
  module, naming the filter that would close it — so `unsafe` cannot
  appear in a new module and quietly leave Miri's reach.

- A kernel stack is eight pages, not four, and `Pool::release` no longer
  hands the object back (D-73). Both come out of one measurement, taken
  when the system call tests first made `process_create` from ring three
  and the machine answered with a double fault at the guard page: the
  deepest path from the system call gate carries a `Process` — four
  kilobytes of region table and thread slots — through three frames in a
  row of the object pool, and measured 33 KiB in the unoptimized build the
  tests run. `Pool::release` returning the value was two of those frames
  and bought nobody anything; it now returns whether the last reference is
  gone, which leaves the deepest path at 23 KiB. A thread therefore costs
  nine frames of the reserve instead of five.

- `net-ipv6`, the IPv6 half of the network stack (D4, 12.6.6). The header
  of RFC 8200 and its extension header chain, walked to the upper layer
  over hop-by-hop options, routing, fragment, and destination options and
  bounded twice — eight headers and 512 bytes — because a chain is a
  linked list an attacker writes. `ICMPv6` of RFC 4443 with the echo pair
  and the three errors, summed over the pseudo-header of both addresses,
  which is the one difference from `ICMPv4` a checksum routine has to
  know. Neighbor Discovery of RFC 4861 to the solicited-node group,
  writing into the neighbor cache of `net-eth` rather than keeping a
  second one, with the hop limit of 255 checked before anything else.
  Stateless address configuration of RFC 4862 from a router
  advertisement, with the prefix, the router, the lifetimes, the link
  MTU, and the recursive DNS servers of RFC 8106, and duplicate address
  detection before an address is used. A held address cannot be expired
  by one advertisement: the floor of RFC 4862, section 5.5.3 (e) is what
  stands between a forged valid lifetime of a second and a host that is
  taken off the network by a single packet. Path MTU discovery of RFC 8201 in
  the send path and not beside it: the sender asks the estimate table for
  every packet, so a packet larger than the path is one this crate cannot
  write. And the send path itself, which cuts a datagram through the
  fragment header, addresses a multicast group by the arithmetic of
  RFC 2464, and asks the same routing table and the same neighbor cache
  `net-ip` does.

- The fuzz target `ipv6`, which drives four parsers: the packet with its
  chain walk, the `ICMPv6` message, the Neighbor Discovery message with
  its option walk, and the reassembler. It exists for the chain, which is
  the one part of this format a byte stream can drive in circles. Its
  seeds are named in words, one per shape a test cites.

- `net_eth::on_conflict`, which is the half of RFC 4861, section 7.2.5 I
  the cache could not make for itself: a neighbor advertisement without
  the override bit leaves a disagreeing hardware address alone and takes
  a `Reachable` entry to `Stale` all the same, so a contradicted mapping
  is checked before the next packet rather than trusted for the rest of
  the reachable time.

- `net_eth::multicast_hardware`, the mapping of RFC 2464, section 7 from
  an IPv6 multicast group to the Ethernet address it is reached at. It is
  arithmetic and not a table, so a solicitation reaches a station this
  host has never heard of without any membership list to keep in step.

- `net_ip::Piece` and `Fragments::with_header`, which are what made the
  reassembly buffers and the fragmentation arithmetic serve both families
  instead of one (D-69). A piece is what either header describes once the
  family-specific part has been read; the header length in front of it is
  an argument, twenty bytes for IPv4 and forty-eight for IPv6.

- RFC 2464, RFC 4443, RFC 4862, RFC 8106, and RFC 8201 under `docs/rfc/`,
  each fetched twice with the two fetches compared, with their bytes,
  their SHA-256, their line count, and what each is kept for (D-59).

- D-72: what the IPv6 half leaves out and why — no redirects, no
  temporary addresses of RFC 4941, no jumbograms, and a flow label
  written as zero.

- Two threads of equal priority take turns, and a thread of higher
  priority takes the processor. `tests/concurrency.rs` runs two threads of
  one process over a page they share: they take alternate tickets from a
  counter in that page, which is what a run queue that hands the processor
  to the thread that has waited longest does. `tests/preemption.rs` starts
  the timer and runs `spin`, a program that makes no system call at all:
  two of them at one priority both get the processor again and again, and
  one of them at a low priority is displaced by a thread of a higher one
  that becomes ready. The kernel writes down which thread the timer found
  running, one entry per turn, and that log is the evidence.

- `two_threads` and `spin`, the two user programs those tests run, and the
  timer, the turn log, and the tick hook the shared test kernel needed for
  them.

### Changed

- The reassembly buffers of `net-ip` are keyed by an `IpAddr` pair and a
  thirty-two bit identification, so that `net-ipv6` uses them rather than
  keeping a second set. `Assembled::Reassembled` no longer carries a copy
  of the first fragment's header: the caller holds the piece that
  completed the datagram, the fields reassembly is keyed on are equal in
  every piece by definition, and the ones that are not are read by no
  layer above. That removed a twenty-byte copy per buffer and the flag
  that said whether it had happened.

### Fixed

- The `ipv4` fuzz target is built with the coverage instrumentation the
  engine steers by. Every other target had its entry in the release
  profile of `fuzz/Cargo.toml` and this one did not, so the fuzzer was
  steering by the coverage of the crates under test alone and not by the
  target's own branches.

- A page table is emptied where it lies (D-70). `PageTable::clear` writes
  the empty entry into every slot in place; assigning `PageTable::default()`
  to a table reached through the physical window made a build without
  optimization materialize the four-kilobyte value on the stack, more than
  once: `Mapper::walk` carried a twenty-kilobyte frame and
  `kernel_half::free_subtree` one per level of its recursion. A kernel
  stack is sixteen kilobytes, so any system call that mapped or unmapped
  anything ran off the end of it. The concurrency tests found it, because
  they are the first in which the reaper runs on the kernel stack of a user
  thread and not on the boot stack; the machine answered with a double
  fault at the guard page.

- One switch per call to the switch loop of the test kernel. Asking the
  scheduler a second time before returning takes the processor away from
  the thread that has just got it, and two threads of equal priority trade
  it back and forth without either of them reaching user mode again.

- A user thread that faults stops, and the machine runs on. The trap
  report carries the code segment of the frame, so the kernel can tell a
  fault at ring zero from a fault at ring three: the first ends the
  machine, the second ends one thread. `kernel_syscall::fault::stop` is
  where that thread stops — `ThreadState::Faulted`, keeping its kernel
  stack, its buffer, and its pool slot, so that whoever created it can
  look at it and either resume it or kill it. Phase 6 puts the fault
  handler endpoint above it; the state stays what a fault nobody took ends
  in.

- `tests/isolation.rs`: the two programs that go looking for the boundary.
  `read_kernel_memory` reads an address of the kernel half, which its
  page tables carry but not for ring three, and takes a page fault;
  `hlt_in_user` runs an instruction only ring zero may, and takes a
  general protection fault. Both threads stop in `Faulted`, keep what they
  hold, and a thread started afterwards runs and ends in the same machine.
  Five tests, and the second fault is handled as readily as the first.

- `tests/support`: the kernel the Phase 5 test images share — the memory
  bring-up, the machine, a process built by hand, the switch into ring
  three, the system call gate, and the trap handler. `tests/user.rs` and
  `tests/isolation.rs` differ in what they watch, not in what they run on.

- The first user thread of this system runs. `tests/user.rs` builds a
  process by hand — an address space carrying the kernel half, a flat
  program mapped read and execute at `0x40_0000`, a stack, an IPC buffer —
  writes the frame onto the kernel stack of a thread, and switches into
  ring three. The thread writes a mark into its own buffer, gives up the
  processor with `thread_yield`, gets it back, and ends itself with
  `thread_exit`; the kernel clears away what it held. Two tests watch it.

- `user-sys-x86_64` and `user-test-programs`: what a user program needs
  from the machine, and one binary per scenario. `sh tools/xtask.sh
  build-user-tests` turns each into a flat binary under `target/user-tests`
  and checks the base address of the linker script against its own; the
  QEMU tests build them first and tell the kernels where they are.

- The address of its IPC buffer is what the kernel hands a thread in its
  first argument register: the buffer cannot be asked for, because asking
  needs it. The buffers of a process are the top pages of its address
  space (`ipc_buffer_address`), the kernel maps one when a thread is
  created, and the frame the trampoline returns through carries the
  address in a word of its own.

- `Scheduler::adopt`, which is how the kernel tells the scheduler that the
  processor is already running a thread — the idle thread of the bring-up
  is the kernel itself, and the first switch needs somewhere to write its
  context.

- `kernel-syscall`: the entry point of the system call interface and the
  twenty calls of this phase. The checks run in the order 2.8 documents —
  number, argument count, handle, object type, rights, arguments, quota —
  and a test for each pair holds that the first failing check is the one
  reported. The argument count is checked without a count in the buffer:
  the words above what the call reads must be zero, which is what a caller
  built against another version of the table looks like.

- `Environment`, the one trait the calls reach everything through that is
  not an object: address spaces, mappings, kernel stacks, frames, and the
  debug console. The kernel implements it over its memory bring-up; the
  tests implement it with a recorder, which is what makes every error path
  of every call reachable on the host. Ninety-four tests do that, and each
  one that expects a refusal also holds that no frame and no kernel stack
  was left behind.

- `reaper::reap` gives back what a thread that has ended held. The tests
  found that `process_kill` and `thread_exit` returned the kernel stack of
  the very thread that was standing on it while the kernel wrote its
  answer: the stack would have gone back into the reserve and been handed
  out again under a running handler. A thread that ends now keeps its
  stack, its IPC buffer, and its slot until the kernel has switched away
  from it, and the state `Exited` is the whole record of what is left to
  clear away.

- `net-ip`, step D3 of track D: the IPv4 header of RFC 791, fragmentation
  and reassembly, `ICMPv4` of RFC 792 under the restrictions of RFC 1122,
  the routing table both families share, and the send path that joins them
  to the neighbor cache of `net-eth`.
- Options are located and skipped, never interpreted. This host originates
  none and needs none to read a datagram, and a parser that understood them
  would be reading a field an attacker writes. An ICMP error quotes a header
  and eight bytes, so the total length that header declares is longer than
  what arrived: `Quoted::parse` reads it where `Datagram::parse` correctly
  refuses to, which is what lets a transport fail a connection fast instead
  of timing out.
- An overlapping fragment discards the whole datagram. RFC 791 leaves the
  case open, and every answer but discarding lets a packet filter be walked
  past — a first fragment shows one transport header and a second overwrites
  it. A duplicate that agrees byte for byte is dropped instead and costs
  nothing.
- Generating an ICMP error goes through the five restrictions of RFC 1122,
  section 3.2.2, which the memo says take precedence over every other reason
  to send one, and a token bucket bounds what is left; it refills at a steady
  rate and keeps the remainder, so the rate does not drift.
- The routing table holds IPv4 and IPv6 together with longest-prefix match
  and no metric, since a host with one interface has nothing to weigh. The
  send path takes an `IpAddr` pair and is the signature both families will
  use; it carries IPv4 today, because the header it writes is the IPv4 one,
  and `net-ipv6` will write its own and ask this same table and cache.
- The fuzz target `ipv4` drives four parsers, because a byte stream reaches
  each of them by a different door: the datagram, the quoted header an error
  carries, the `ICMPv4` message behind the payload, and the reassembler,
  which is the one with state. Twenty million inputs in twenty-five seconds
  found no crash; the seed corpus is nine named datagrams and the fuzzer's
  own findings stay out of the repository, as they do for every other
  target.
- RFC 791, RFC 792, and RFC 1122 join the reference documents under
  `docs/rfc/`, each fetched twice and recorded with its checksum.

- `net-eth`, step D2 of track D: Ethernet II frames over RFC 894, ARP over
  RFC 826, and the neighbor cache both families share. Reception is a filter
  and not a parse — a frame that is short, oversized, addressed elsewhere,
  or of a type no layer here reads is dropped and not reported, because a
  link carries other stations' traffic and a stack that reported each piece
  of it would report nothing worth reading. The destination filter takes any
  multicast group rather than the ones this station joined: the groups
  follow from the addresses an IPv6 host holds, which this layer does not
  know, so membership is checked one layer up.
- The neighbor cache is one cache for IPv4 and IPv6, keyed by `IpAddr`, with
  the five states and the schedule of RFC 4861 (D-69). It says *ask again
  for this address, now, here or on the link* and the caller writes whichever
  packet that family takes, so ARP is a user of the cache and not its owner.
  One packet waits per neighbor and a second replaces it rather than
  queueing, since the first is what a retransmission produces again. Two
  boundaries are stated where they are done: the reachable time is not drawn
  at random as RFC 4861, section 6.3.2 asks, because the crate takes no
  randomness; and `Reachable` is the only state an unsolicited claim cannot
  change, which is the whole of the resistance to a stolen mapping that a
  link layer can offer.
- RFC 826, RFC 894, and RFC 4861 join the reference documents under
  `docs/rfc/`, each fetched twice and recorded with its checksum.

- The system call table of `audhsos-abi`: one `syscalls!` macro over the
  forty-one calls that derives the enum, the number lookup, the name, the
  argument count, and what the first argument names — nothing, a handle of
  any type, or a handle of one object type. The kernel dispatcher and the
  userland wrappers of Phase 7 are built from this table and from nothing
  else. There is no `dispatch!` helper the plan named: a `match` over an
  exhaustive enum is already checked for completeness, and a macro around
  it would only make the errors worse.

- The IPC buffer of `audhsos-abi`: the fixed offsets of the page a thread
  and the kernel exchange everything through, with `Buffer` and `BufferMut`
  over `[u8; 4096]`. Every accessor stays inside the page, so a buffer
  whose fields hold arbitrary bytes is readable without a panic; an index
  past an area reads `None` and writes nothing. The status word carries the
  error code in its low half, where zero is success, and partial progress
  in bit 32, because partial progress is a success and cannot be an error
  code while a caller still reads one word.

- `ThreadState`, `FaultKind`, and `Fault` in `audhsos-abi`, and the error
  codes `InvalidState` and `NotRunnable`. Every code is non-zero, so a
  return word that was never written names no state and no fault.

- `Preset<T>` in `audhsos-sync`: a cell whose value is there from the
  start, without an initialization step, without the `Option` of
  `Global<T>`, and with a `const` constructor (D-66). A `static` whose
  value is all zeros reaches the `.bss` and never travels over a stack,
  which is what the object pools of the kernel need: `Global::init` takes
  its value by move, and the pools are larger than the boot stack.

- The kernel objects in `kernel-objects`: the handle arena of the whole
  machine with the owner check a shared arena needs (D-58), `Process` with
  its page-table root and region table (D-65), `Thread` with the kernel
  stack pointer as its whole saved context (D-67), and `MemoryObject`. The
  pools and the arena are `const`-constructible and all zeros when empty
  (D-66): a generation counts up when a slot is handed out rather than
  starting at one, and the free list is implicit through a high-water mark,
  while released slots keep the first-in first-out order the catalog asks
  for.

- `Objects` holds every pool and the arena, parameterized by its four sizes
  so that a test can keep a machine of a handful of slots on its stack; the
  kernel uses the alias `MachineObjects`, which measures 1 224 280 bytes.
  A test that built one with `Box::new` overflowed its two-mebibyte stack,
  which is the failure D-66 predicts for the boot stack one level down.
  `kernel_core::machine::MACHINE` is the `Preset` cell that holds it beside
  the scheduler.

- `kernel-sched`: thirty-two priority queues threaded through the thread
  entries, a bitmap of the priorities that hold someone, time slices, and
  the state transition table. Every legal transition is one row, and every
  one of the hundred and thirty pairs of state and event the table does not
  name is an error rather than a panic.

- IPv6 is in the first network version beside IPv4 (D-69), which supersedes
  the first clause of D-50. The decision was taken now rather than after D8
  because the layers above the wire would otherwise bake `Ipv4Addr` into
  eight crates and their tests: they carry `IpAddr` and `IpCidr` instead,
  and the transports, the resolver, and the facade are written once. Two
  consequences are recorded with it — the neighbor cache of `net-eth` is one
  cache for both families, keyed by `IpAddr` and holding the states of
  RFC 4861, because Neighbor Discovery is `ICMPv6` and drives it from above
  where ARP drives it from beside; and IPv6 configures itself from a router
  advertisement with SLAAC and RFC 8106, so there is no DHCPv6. Track D
  gains `net-ipv6` as step D4 with catalog item 6.6.54, and the steps after
  it move up by one.
- `net-wire` carries both families accordingly. `Ipv6Addr` reads and writes
  the canonical text of RFC 5952, section 4 — leading zeros suppressed, `::`
  used to its maximum and never for a single zero group, the leftmost of two
  equal runs, lower case — and refuses every other spelling RFC 4291
  permits, the dotted form of an IPv4-mapped address included, since
  `::ffff:1.2.3.4` and `::ffff:102:304` would otherwise be two texts for one
  address. `Ipv6Addr::solicited_node` derives the multicast group of
  RFC 4291, section 2.7.1. `IpAddr`, `IpCidr`, and `IpVersion` are the
  family-agnostic types; there is no mapped form, and a pair of addresses
  that is not one family is `MixedFamilies` rather than a conversion.
- The checksum gained the IPv6 pseudo-header of RFC 8200, section 8.1: two
  128-bit addresses, a 32-bit upper-layer length, and the upper-layer
  protocol, which is not the packet's next-header field when an extension
  header stands between them. `transport` dispatches on the family.
  `Protocol` gained `ICMPV6` and the four extension header numbers, and
  `has_pseudo_header` knows that `ICMPv6` sums over one where `ICMPv4` does
  not — RFC 4443, section 2.3 changed that, and it is the difference that
  would otherwise be found by a wrong checksum on the wire.
- RFC 4291, RFC 5952, and RFC 8200 join the reference documents under
  `docs/rfc/`, each fetched twice and recorded with its checksum.

- `net-wire`, the first step of track D and the layer every network crate
  above it rests on. `MacAddr`, `Ipv4Addr`, `Ipv4Cidr`, and `Port` have one
  canonical text each in both directions, so `010.0.0.1` is refused rather
  than read two ways and a prefix length above 32 is an error rather than a
  mask of all ones (D-68). `EtherType` and `Protocol` are wrappers over the
  number on the wire and not enumerations, which is what lets `net-eth` drop
  an unregistered frame quietly instead of failing to parse it. `Reader` and
  `Writer` either take exactly what was asked for or take nothing and leave
  the position where it was, so a truncated frame stops a parser instead of
  unwinding it, and `Writer::patch_u16` puts a checksum back into the field
  it was computed around.
- The internet checksum of RFC 1071, with the pseudo-header form UDP and TCP
  need. The accumulator carries the end-around carry at every word instead
  of deferring it as the memo recommends, so it provably stays inside
  sixteen bits and every addition is a checked one; and it holds the odd
  byte a call ended on, so a pseudo-header, a header, and a payload may
  arrive in three calls without an odd length shifting the words of the next
  (D-68). The vectors are the worked example of RFC 1071, section 3 —
  including its last table, which splits the same eight bytes across an odd
  boundary and is what checks the held byte.
- RFC 1071 joins the reference documents under `docs/rfc/` on the
  arrangement of D-59, fetched twice and recorded with its checksum. RFC 791,
  RFC 768, and RFC 9293 each state this checksum and give no numbers for it;
  the memo is where the worked example is.

- `xtask check --quiet`, and with it a quiet mode of the whole xtask. A run
  keeps one line per step, `lint: ok` to `fuzz --regression: ok`, and the
  output of a step reaches the terminal only when that step fails, where it
  arrives whole and preceded by the command line that produced it. The full
  check writes 3314 lines warm and eleven under `--quiet`; the long form is
  worth watching and worth nothing in a log or in the context of an agent.
  What a run prints is now decided in one place (`out`): progress goes
  through `note!`, which a quiet run drops, and everything that explains a
  failure stays a plain `eprintln!`, which it never touches. `Cmd::run`
  reads a child's streams instead of inheriting them while the xtask is
  quiet, and prints them if the child fails.

- The fuzzing engine of this project, in `fuzz-support`, ported from
  libFuzzer (D-63). Apple's clang carries no libFuzzer runtime, so
  `-Clink-arg=-fsanitize=fuzzer` failed at the link step and no target
  could be fuzzed on the machine this system is written on; what a runtime
  would have supplied is now Rust in this workspace. `sancov` holds the
  callbacks the compiler emits calls to and `counters` the ranges it
  registers; above them are the thirteen mutations and how one is drawn,
  the table of the values the target was last seen comparing against, the
  bucketing of counters into features, a corpus in which a feature belongs
  to the smallest input that reaches it, the value profile, the loop, the
  merge, and the shrink. The command line is libFuzzer's, so what is
  written down about running a target still holds, and a flag this engine
  has not is refused by name rather than ignored. On the `der` target it
  runs 1.25 million inputs a second, which is what libFuzzer reached on
  the same target on the same machine.
- The port is a derived work of Apache-2.0 code, so the eight files that
  carry one name both licences in their header, `NOTICE` at the root
  records what was ported and from where, and the SPDX check knows the
  second header form and which files may use it (`policy::PORTED_FILES`).
- The `unsafe` of a fuzz target is gone. The engine is called from Rust,
  so nothing above `sancov` and `counters` sees a pointer and a length,
  and the macro that writes a target's entry points is safe code.

- The repository is ready for the worktree sessions of a coding agent: a
  session branches from the local `HEAD`, which `.claude/settings.json`
  states because nothing here is pushed, and writes a whole further
  checkout under `.claude/worktrees/`. `.gitignore` keeps that checkout
  and the permissions of one machine out of the index, and `.claude` joins
  the directories the checks never descend into. Without the exclusion the
  walker judges the copy of a ported file by the path it has in the
  worktree, which is not the path `PORTED_FILES` names, and the SPDX check
  fails on a file that is correct.
- `crypto-ec` gains ECDSA over P-384, which is what a chain that ends at a
  P-384 root takes. `p384::PublicKey::from_sec1` reads the uncompressed
  point of ninety-seven bytes, `verify` checks a signature against a
  digest of any width up to the order, and `sign` behind `test-signing` is
  deterministic per RFC 6979 over SHA-384. The constants are RFC 5903,
  section 3.2, and RFC 5114, section 2.7, states them independently and
  agrees. The vectors are RFC 6979, appendix A.2.6 — the ten signatures of
  two messages under five hashes — and RFC 5903, appendix 8.2, whose two
  key pairs and shared point are three scalar multiplications the tests
  did not compute.
- `crypto-ec` grows two modules the two ECDSA curves share:
  `montgomery` is the modular arithmetic, generic over the number of
  limbs, and `jacobian` is the group law of a short Weierstrass curve
  whose `a` is minus three. `p256` and `p384` are now the constants and
  the ECDSA on top of them. P-256 is unchanged in behaviour: the same RFC
  6979 vectors pass over the shared code. An element carries the width of
  its encoding as a parameter, and a width that does not match its limbs
  fails to compile.
- `audhsos-x509` reads and verifies P-384 keys: `oid::SECP384R1`,
  `SubjectPublicKey::EcdsaP384`, and the pairings of that key with
  `ecdsa-with-SHA256` and `ecdsa-with-SHA384`. The curve named in the
  algorithm and the width of the point must agree, so a P-384 identifier
  over a P-256 point is a bad key rather than either curve. The test
  certificate builder gains `TestKey::EcdsaP384Sha384`, so a whole chain
  of that curve is one the test suites build rather than vendor; the TLS
  client is driven through a handshake over such a chain.
- `audhsos-x509`: `TrustAnchor::from_certificate` reads the subject and the
  key out of a certificate and stops there. The certificate's own
  signature is never verified, which is what lets a root that reaches a
  system only as a cross-signed certificate serve as an anchor: the
  `GTS Root R4` in Google's chain is signed by GlobalSign with RSA, and
  `Certificate::parse` refused it for an algorithm nothing would have
  looked at. The key is checked for being one this crate can verify with,
  so an unusable anchor is refused while the caller still holds the file
  rather than becoming a path that reaches nothing. Decision D-62.
- `tools/tls-probe`: a host program that drives the sans-I/O client over a
  real socket, so that the stack is answered by a server instead of by a
  recording. It opens TCP, runs the handshake, and speaks enough HTTP/1.1
  to show a status line and a body. Everything above the socket is this
  repository's code; the host supplies the socket, the wall clock, and
  `/dev/urandom` under `crypto-rng`. It is a workspace of its own, like
  `fuzz/`, because it is the only crate in the tree that links `std`. Its
  anchor is `GTS Root R4`, taken from the host's own trust store: the full
  chain for `google.de` verifies, the P-384 signature on the intermediate
  included. What a run still does not prove is that the anchor is one the
  world trusts, there being no root program yet; the README of the probe
  writes that down, with the negative cases that show the checks are real.
- `kernel-acpi` (Phase 4): the ACPI tables the kernel needs to find its
  interrupt controllers, parsed in safe Rust. `parse_rsdp` reads the root
  pointer of revision zero or two with both of its checksums;
  `SdtHeader::parse` reads and checks the header every table starts with;
  `RootTable` walks the RSDT or the XSDT, four-byte entries or eight-byte
  ones as the signature says; `madt::parse` reads the multiple APIC
  description table into fixed capacities of four I/O APICs and sixteen
  interrupt source overrides. An entry of length zero is an error, because
  a walk that accepted one would never end; an entry that leaves the table
  is an error; more I/O APICs than the kernel holds are an error and not a
  truncation; an entry of a type the parser does not read is skipped by
  its length.
- `kernel-acpi`: `Madt::route_isa` answers where an ISA line goes and how
  it is taken, which is the one piece of interrupt routing that is logic
  rather than register writes, and is therefore tested on the host.
- `kernel-x86-tables` gains the register blocks of the two APICs and the
  encoding of a redirection entry, the write sequence that moves the two
  legacy controllers out of the way and masks them, and the vector plan:
  exceptions `0..=31`, legacy controllers `0x20..=0x2F`, timer `0x30`,
  I/O APIC lines `0x40 + gsi`, system call `0x80`, spurious `0xFF`.
  `kernel-hal-x86_64::vectors` is that module, so that the plan is one
  table with host tests behind it.
- `kernel-hal-x86_64::acpi` finds the tables of the machine through the
  physical window and hands their bytes to the parsers. No range is read
  before it has been checked against the memory the firmware reported, so
  a root pointer that names nothing makes the kernel report rather than
  fault.
- `kernel-hal-x86_64::apic`: `LocalApic` and `IoApic` over their register
  windows, one volatile access per `unsafe` block, and `Apics`, which
  implements both `InterruptController` and `Timer`. A line is routed
  masked, and the routing resolves ISA lines through the overrides of the
  table. `Apics::line_state` reads a redirection entry back out of the
  hardware, so a test can assert what the I/O APIC took rather than what
  the kernel meant to write.
- `kernel-hal-x86_64::timer`: the local APIC timer measured once against
  channel two of the interval timer, ten milliseconds with a bounded poll,
  then programmed periodic at `TICKS_PER_SECOND`. Every poll is bounded, so
  a machine whose channel two does not run reports instead of hanging.
- `kernel-hal-x86_64::interrupts`: the bring-up that reads the tables, maps
  the two register windows through a mapping the kernel supplies, quiets
  the legacy controllers, turns the local APIC on, and masks every I/O APIC
  line. `acknowledge` sends the end-of-interrupt, and sends none for the
  spurious vector, which is the one that expects none.
- `kernel-hal-x86_64::instructions`: `rdmsr` and `wrmsr`, and
  `InterruptGuard`, which turns interrupts off for as long as a borrow of
  kernel state lasts and back on afterwards if they were on. This is the
  guard the safety policy names in 4.6.
- `kernel-hal-x86_64::traps` gains a handler for every device vector of the
  plan and a second registration point, `set_interrupt_handler`: a device
  interrupt carries its vector and nothing else, which is not what a trap
  report carries.
- `kernel-hal-x86_64::testing::raise_interrupt` raises a vector from
  software, with the vector as an inline constant. The interrupt tests
  therefore assert what they mean to assert instead of asserting that a
  handler is installed.
- `kernel-core::tick` counts a timer tick and gives the scheduler its turn,
  which is nothing until Phase 5. There are two tick counts: the adapter
  counts what the hardware delivered, because `Timer::ticks` is the
  adapter's method and the adapter may not depend on `kernel-core`, and
  `KernelState` counts what the kernel processed. `KernelState` gains the counts of ticks,
  of device interrupts, and of spurious interrupts, and `with_state` hands
  the state out the way `with_memory` hands out the memory.
- `kernel-core::memory`: `KernelMemory::map_device` maps a device register
  window into the physical window, uncached, and registers it as a region
  of kind `Device`. The window the loader builds covers memory, because it
  is sized from the memory map; an aperture above it is the kernel's own to
  map, at the address the window rule gives it.
- The kernel image brings the interrupt hardware up, starts the timer, and
  waits for its first ticks before it reports that the boot is complete.
- QEMU test image `interrupts`: the tables name the hardware and the unit
  is on; a second tick arrives after the end-of-interrupt; the tick counter
  grows while the kernel does nothing; a masked timer delivers nothing and
  unmasking starts it again; a vector raised from software reaches the
  handler of that vector, for `0x30`, `0x40`, and `0xFF`; a routed line
  carries the vector and the wiring the table names, comes up masked,
  follows `mask` and `unmask`, and refuses a second routing. Catalog
  6.6.11, the APIC items of 6.6.16, and the interrupt items of 6.6.21.
- Fuzz target `madt` over the ACPI parsers, with fifteen seeds. The target
  reads the bytes twice: as they are, so that signature, length, and
  checksum are exercised, and once with those three repaired, so that the
  fuzzer reaches the walk over the entries without having to guess a
  checksum.

- `audhsos-collections` (track E3): `ArrayVec`, `RingBuffer`, `BitSet`,
  `IndexList` with its `Link`, and `IndexMap`. Fixed capacity, no
  allocation, no `unsafe`, and no panic: a `push` that does not fit
  returns `Err(Full)` and every accessor returns an `Option`, so nothing
  here can abort a system call or a packet. Track E is complete, and track
  D is unblocked from D1.
- `audhsos-collections`: `IndexList` holds no values. It holds a head, a
  tail, a length, and an identifier, while the links live in a slice of
  `Link` the caller keeps beside its own array — which is what a run queue
  over a fixed array of threads is, and what an endpoint wait queue over
  the same array is (D-48). Several lists may run over one slice, one per
  priority, and a `Link` records which list its node is in, so a node
  handed to the wrong list is refused instead of being stolen from the
  right one.
- `audhsos-collections`: `BitSet` is parameterised by its number of 64-bit
  words rather than by its number of bits, because `[u64; BITS.div_ceil(64)]`
  is an expression over a const parameter and stable Rust cannot size an
  array with one. The alternative was an incomplete language feature in
  the crate every other crate rests on. `BitSet::BITS` reports the size and
  every operation is checked against it.
- `audhsos-collections`: the owning containers store `Option<T>`, which
  costs one discriminant per slot and buys the right to hold a `T` with no
  default without a line of `unsafe`. The price is that there is no
  `as_slice`, and it is stated in the crate documentation rather than left
  to be discovered.
- Catalog 6.6.41 gains the further items of `IndexList` and `BitSet`, the
  requirement that every owning container carry a value that is neither
  `Copy` nor `Default`, and the note that the model generators reach
  beyond the container as well as inside it.

- `audhsos-encoding` (track E2): strict Base64 of RFC 4648, hex, and PEM of
  RFC 7468, each writing into a buffer the caller owns and answering how
  many bytes it wrote. Nothing allocates and nothing panics. Strict means
  one sequence of bytes has one text: Base64 refuses whitespace, a missing
  or excessive pad, a pad anywhere but at the end, and a final quantum
  whose unused bits are not zero.
- `audhsos-encoding`: PEM in the strict form. The end line must name the
  label of the begin line, every body line but the last is exactly 64
  characters, only the last may carry a pad, and nothing but line
  terminators may follow the end line. Explanatory text before the begin
  line is skipped, which RFC 7468 permits and a certificate file with a
  preamble needs. A block decodes into two borrows: the label into the
  input, the bytes into the caller's buffer.
- `audhsos-encoding`: a text with no end line reports the missing line and
  not the length of a body line. The body is located before it is read, so
  the rule for the last body line is applied only to a block that has one.
- `fuzz/pem`: the target track E owed, with a corpus of twelve texts — a
  block, a preamble, `CRLF` terminators, and the eight shapes that are
  refused. It asserts what strictness means: an accepted block re-encodes
  to a text that decodes to the same bytes, and a Base64 text the decoder
  accepts re-encodes to exactly itself.
- Catalog 6.6.40 gains the two non-canonical quanta by name, the split
  between a length error and a character error, the PEM rules that were
  not in the first list, and the check that the generator of near-valid
  blocks reaches both an accepted and a refused text.

- `audhsos-time` (track E1): `CivilTime`, `UnixTime`, `Instant`, and
  `Duration`, and the integer calendar that joins the first two. The rule
  is the proleptic Gregorian one over the years 0 to 9999, which is the
  range a `GeneralizedTime` can write down; the arithmetic is March-based,
  so a year ends with its leap day and the day of the year needs no month
  table. Every intermediate value is bounded by the year range the module
  validates before it computes, and a result outside the range is an error
  rather than a wrap.
- `audhsos-time`: the crate reads no clock. Time enters every interface as
  a parameter, which is what lets a sixty-second backoff be exercised in
  microseconds of wall clock. An `Instant` counts microseconds from an
  origin the caller chooses, and its `Add` saturates, because a timer that
  saturates fires late while one that wraps fires immediately and forever.
- `audhsos-time`: generators of all four types behind the feature
  `test-strategies`, for track D and `fs-fat`.
- Catalog 6.6.39 gains the day-by-day walk of the calendar, the ends of the
  range, the resolution of a `UnixTime`, and the items of the generators.
  Every day from 1601-01-01 to 9999-12-31 round-trips and is the successor
  of the day before it.

- `audhsos-symbols` (track G2): an address to a function, a file, and a
  line. The symbol table gives the function, the DWARF line program of
  version 4 or 5 gives the file and the line. The state machine runs once
  per lookup and keeps only the row it needs, so the crate allocates
  nothing and borrows everything from the bytes it was handed. No inline
  frames and no call-frame information, and therefore no stack unwinding.
- `audhsos-elf`: the section header table, which the loader does not read
  and a symbolizer cannot do without. `sections()` needs the magic, the
  class, and the byte order and nothing about segments, so a file without
  a loadable segment still yields its sections.
- `audhsos-symbols`: `demangle` writes a Rust symbol name back readable,
  in the `v0` scheme of RFC 2603 and the legacy `_ZN` scheme, straight
  into a formatter and therefore without allocating. Generic arguments are
  dropped and a name the parser does not understand is written unchanged.
  Every one of the 1002 symbols of the kernel image reads back.
- `xtask`: `symbolize <elf> <address>...` answers by hand, and a QEMU run
  that fails now resolves every address of the kernel half in its serial
  output against the image it ran. A file that cannot be read or carries
  no symbols produces nothing, because the report is a comment on a run
  that already failed.
- Catalog 6.6.53 gains the section header table items, the forms and the
  odd opcodes of a line program, and the items of the xtask.

- `fuzz-support` (track G1): the `LLVMFuzzerTestOneInput` entry glue, the
  `fuzz_target!` macro that writes it once, and the corpus replay. The one
  `unsafe` of the project's fuzzing turns the fuzzer's pointer and length
  into a slice and answers the empty slice for a length of zero or a null
  pointer; Miri covers it.
- `fuzz/`: a workspace of its own with the targets whose parsers exist,
  `elf`, `boot_image_header`, and `boot_info`, each with a seed corpus
  under `fuzz/corpus/`. A target built with the coverage instrumentation
  and `--cfg fuzzing` is a libFuzzer binary; the same source built without
  them replays a corpus and needs no fuzzer runtime.
- `xtask`: the directories the checks never descend into are a table in
  `policy.rs`, where D-24 puts a policy, instead of a constant of the
  file walker. `research`, which holds source of other projects kept to be
  read, joins `target` and `.git`: that source carries the license headers
  of those projects and not this one, and a check of this project has no
  business in it.
- `xtask`: `fuzz --regression` replays the stored corpus of every target
  and is the tenth step of `check`. `fuzz` itself now passes the corpus
  directory to the fuzzer and uses the coverage instrumentation flags
  rather than `-Zsanitizer=fuzzer`, which rustc does not accept: the
  libFuzzer runtime comes from the platform's clang, and a machine without
  it fails at the link step.

- `audhsos-abi`: `KERNEL_STACKS_BASE`, `KERNEL_STACK_PAGES`,
  `KERNEL_STACK_SLOT_PAGES`, `KERNEL_STACK_SLOTS`, and
  `MAX_PHYS_WINDOW_BYTES`.
- `kernel-mm`: the kernel stack pool. A slot is one unmapped guard page
  followed by four mapped pages; an allocation that runs out of frames
  leaves no slot taken and no page mapped. `NoFrames`, a frame source for
  a walk that creates no table, and `Mapper::frames_mut`.
- `kernel-core`: `config`, the number of each kind of kernel object and
  the size of the fixed tables of the kernel address space; `memory`, the
  bring-up. It takes the reserve out of the normalized map in the size the
  boot image header asks for, adopts the loader's page tables by walking
  the kernel image, the physical window, the boot stack, and the boot
  information page into a kernel region table, drops the loader's identity
  mapping without giving a frame back, and stores the result in the
  `MEMORY` cell.
- `kernel-hal-x86_64`: `PhysicalWindow` with `frame_bytes_mut`, which
  replaces `WindowAccess`; `active_root` and `activate` beside `LocalTlb`;
  and `memory`, the walk of the active tables through the window that the
  bring-up and the boot information page need.
- `audhsos-kernel`: the kernel takes its memory over after the boot report
  and reports the reserve, the regions of its address space, and the
  identity mapping it dropped. Three test kernels, `memory`,
  `memory_fault`, and `kernel_stack`, cover the memory and kernel stack
  items of catalog 6.6.21.
- `kernel-core`: `KernelMemory::allocate_stack` and `release_stack`, which
  build the mapper out of the root frame and the reserve and drive the
  stack pool.
- `kernel-hal-x86_64`: `testing::write_byte`, the write a test image needs
  to show that a page it mapped carries what it wrote and that a guard
  page faults.
- Catalog 6.6.21 gains the kernel stack items and the boot information
  address item.
- Plan 10.5.0: what the kernel reserve carries and what the kernel image
  carries, with the arithmetic behind D-57.
- Planning documents and the decision register under `docs/`.
- `docs/11-cryptography-and-tls.md`: the design and implementation plan
  for the TLS 1.3 client track (constant-time primitives, hashes and
  HKDF, AEADs, elliptic curves, random generator, DER, X.509, the sans-I/O
  protocol crate), its test catalog entries 6.6.30 to 6.6.38, its roadmap
  track 8.17, and decisions D-36 to D-44.
- `docs/12-parallel-work.md`: the design and implementation plan for the
  work that runs beside the kernel phases — the admission test for
  parallel work, the sans-I/O network stack (`net-wire`, `net-eth`,
  `net-ip`, `net-udp`, `net-tcp`, `net-dns`, `net-dhcp`, `net-http`,
  `net-stack`), the shared foundations (`audhsos-time`,
  `audhsos-encoding`, `audhsos-collections`), the device logic without
  devices (`virtio-queue`, `fs-fat`), the tooling (`fuzz-support`,
  `audhsos-symbols`), the phase work that may be pulled forward, and the
  capacity rule; its test catalog entries 6.6.39 to 6.6.53, its roadmap
  tracks 8.18 to 8.22, and decisions D-45 to D-54.
- `crypto-ct`: `Choice`, constant-time comparison, selection, exchange and
  copy, `Secret<N>` with a best-effort erase on drop.
- `crypto-hash`: SHA-256, SHA-384, SHA-512, HMAC, and HKDF, against the
  vectors of FIPS 180-4, RFC 4231, and RFC 5869.
- `crypto-aead`: `ChaCha20`, `Poly1305`, and the `ChaCha20-Poly1305`
  authenticated cipher of RFC 8439, sealing and opening in place, with
  verification before decryption.
- `crypto-aead`: AES-128 and AES-256 bitsliced over four blocks without a
  lookup table, table-free GHASH, and AES-128-GCM and AES-256-GCM, against
  the published test cases of the mode.
- `crypto-ec`: the field of `2^255 - 19` and X25519 with a constant-time
  Montgomery ladder, against the vectors of RFC 7748.
- `crypto-ec`: Ed25519 verification and deterministic signing behind
  `test-signing`, with strict canonicality and small-order checks, against
  the vectors of RFC 8032.
- `crypto-ec`: P-256 with Montgomery arithmetic for both moduli, Jacobian
  point arithmetic, ECDSA verification, and deterministic signing per
  RFC 6979 behind `test-signing`.
- `crypto-rng`: the `Entropy` and `Rng` traits, a `ChaCha20` generator that
  rekeys after every request and mixes fresh material into its key when it
  reseeds, and the doubles the protocol tests will need.
- `audhsos-der`: a strict, zero-copy reader for the distinguished encoding
  rules, with bounded nesting and one encoding per value. Its time
  conversion waits on `audhsos-time` (D-46); section 11.14 of document 11
  lists that seam and the others.
- `audhsos-x509`: certificate parsing and signature verification, chain
  validation against caller-supplied trust anchors, and RFC 6125 name
  matching, with a builder behind `test-certificates` that writes and signs
  the certificates the tests use.
- `audhsos-tls`: the record layer, the record protection, the key schedule
  of RFC 8446 section 7.1, and the handshake transcript.
- `audhsos-tls`: the wire codec and the handshake messages, read against
  the server side of the trace of RFC 8448.
- `audhsos-tls`: the client state machine, the alerts, and the sans-I/O
  interface. The handshake of RFC 8448 is reproduced, and a whole
  connection runs against a server built in the tests.
- Fuzz targets `der`, `x509`, `tls_record`, and `tls_handshake`, the four
  that catalog 6.6.35 to 6.6.38 requires of track C. Beyond "no input may
  panic" each one carries an invariant: a DER value is shorter than what
  it was read from, a parsed certificate is a view of its input and
  verifies against no empty trust store, a record's length is its header
  and its body and what this crate seals it opens again, and no handshake
  reader hands back more than the message it was given. The corpora start
  from the trace of RFC 8448 and from certificates the builder writes.

- `docs/rfc/`: the standards this system implements, verbatim, with their
  source and checksum recorded (D-59). RFC 8448, whose trace is the test
  the TLS client must reproduce; and the four documents P-384 takes — RFC
  5903 for the curve parameters, RFC 5480 for the `secp384r1` identifier
  and the uncompressed point encoding, RFC 5758 for `ecdsa-with-SHA384`,
  and RFC 6979 appendix A.2.6 for the signature vectors, which is the
  table one curve up from the A.2.5 the P-256 tests already read. The
  index says what each document contributes, and which ones were read and
  left out.
- Decision D-56: the key exchange of the TLS client is `x25519` alone.
- Workspace foundation: pinned toolchain, workspace lint set, SPDX headers,
  license, CI workflow.
- `audhsos-abi`: error codes, rights, object types, handles, layout
  constants.
- `kernel-types`: physical and virtual addresses, frames, pages, ranges,
  alignment.
- `kernel-hal-api`: hardware abstraction traits with test doubles.
- `audhsos-sync`: the `Global<T>` cell for global state.
- `test-support`: property-test engine with integrated shrinking and
  model-test runner.
- Unit tests live in `src/tests/` so that coverage measures product code
  only.
- `xtask`: `lint`, `check-layering`, `check-deps`, `unsafe-budget`,
  `test`, `coverage`, `miri`, `doc`, `check`.
- `audhsos-abi`: boot image header and boot information structure with
  validating parsers and writers, and generators behind the feature
  `test-strategies`.
- `kernel-objects`: fixed-capacity object pool with generation-checked ids,
  reference counts, and first-in-first-out slot reuse; quotas.
- `kernel-mm`: memory map normalization, kernel reserve selection, bitmap
  frame allocator, `x86_64` page-table entries behind an
  architecture-neutral trait, the mapper over the HAL traits with bounded
  range operations, and the region table of an address space.
- `kernel-types`: `PhysFrame::ZERO` and `PhysFrameRange::EMPTY`.
- `kernel-hal-api`: `MemoryFrameAccess::with_lazy_tables`, which
  materializes a page table on the first modifying access to a frame of a
  declared memory range.
- `audhsos-elf`: validating ELF64 parser with an image builder behind the
  feature `test-strategies`.
- `driver-uart16550`: register logic of the 16550 serial controller with a
  recording register double behind the feature `test-doubles`.
- `kernel-x86-tables`: encoding and decoding of the global descriptor
  table, the interrupt descriptor table, and the task state segment.
- `audhsos-uefi`: layouts, status codes, and identifiers of the UEFI
  interfaces the loader uses, the memory map reader that honors the
  firmware's stride, the conversion into boot regions, and UTF-16
  encoding; the Graphics Output Protocol structures, `LocateProtocol`, and
  the conversion of a graphics mode into a framebuffer description.
- `audhsos-abi`: the boot information carries the framebuffer the firmware
  set up. The fixed part grows to 136 bytes; the version stays 1.
- `xtask`: the disk image writer with its own CRC-32, GUID partition
  table, and FAT32 file system, the boot image writer, and the `image`
  subcommand; the policy table names the target every crate is built for,
  and the host commands skip the crates that are not built for the host.
- `kernel-core`: the boot report, the trap report, and the cell holding the
  global kernel state.
- `kernel-test-harness`: the test runner of a kernel image and the serial
  line protocol it writes.
- `kernel-hal-api`: a mutable reference to a debug console or an exit
  device is one, so that the kernel can hand one out without giving it
  away.
- `kernel-hal-x86_64`: the first adapter crate. Privileged instruction
  wrappers, the descriptor tables, the trap handlers, the boot information
  as a `Platform`, the serial debug console, the exit device, and page
  table memory through the physical window.
- `audhsos-kernel`: the kernel image with its linker script, the entry the
  loader jumps to, and the panic handler.
- `audhsos-abi`: `BOOT_STACK_TOP`, `BOOT_STACK_PAGES`, and
  `BOOT_INFO_VADDR`.
- `xtask`: the `build` subcommand, and a check that the constants the
  linker scripts repeat agree with the ABI.
- `boot-uefi-x86_64`: the loader. It reads the kernel and the boot image
  from the boot volume, places the kernel image in one physical range,
  builds the physical memory window, an identity mapping, the kernel
  segments, the boot stack, and the boot information page with the
  kernel's own mapper, writes the boot information from the memory map it
  reads last, and enters the kernel.
- `xtask`: `qemu-runner`, `run`, and `test --qemu`. The runner wraps a
  test kernel into a disk image, runs the reference machine with a time
  limit, reads the serial protocol, and maps the exit status; `test
  --qemu` runs every test kernel and the three images the loader has to
  reject; `check` runs it last.
- `kernel-hal-x86_64`: `testing`, what a kernel test image needs: the
  harness over the debug console and the exit device, the `test_kernel!`
  macro that writes the entry point and the panic handler once, the trap
  hook a test image registers, and the instructions that raise the
  exceptions the trap tests expect.
- `audhsos-kernel`: ten test kernels under `tests/`: boot, console,
  descriptors, breakpoint, divide error, invalid opcode, general
  protection, page fault, the double fault of a kernel stack overflow, and
  a panic in an image that expects one.
- `audhsos-abi`: the boot stack is 64 pages, not 16. An unoptimized test
  image needs more than 64 KiB before it reaches the harness.
- CI installs QEMU and the UEFI firmware and names the firmware the
  distribution installed, so that `check` can run `test --qemu`.
- Planning for graphics output and input devices: roadmap Phases 9 to 11,
  decisions D-29 to D-33, catalog sections 6.6.24 to 6.6.29, and the
  framebuffer fields of the boot information structure in the documents.

### Changed

- The range operations of the memory calls walk the iterators of
  `PageRange` and `PhysFrameRange` instead of adding to a page number per
  step, which removes six branches that could not be taken, and `frame_at`
  no longer checks an alignment its caller has already checked.
- `Thread` carries the entry point and the user stack it starts on, because
  the frame the first switch returns through is synthesized when the thread
  starts and not when it is created. `Pool` gained `iter` and `ids`.

- The object counts moved from `kernel-core::config` to
  `kernel-objects::config`, so that the structure holding the pools can name
  its own sizes; `kernel-core::config` re-exports them and keeps the numbers
  of the memory bring-up. `THREADS_PER_PROCESS` and `REGIONS_PER_PROCESS`
  are in `audhsos-abi`, because a process sees both when an operation is
  refused.
- `CachePolicy` moved from `kernel_mm::page_table` to `kernel-types`: the
  policy belongs to the memory and not to the table that maps it, and a
  memory object reaches it there without depending on the page tables. The
  old path stays as a re-export. `kernel-objects` in turn depends on
  `kernel-mm`, because `Process` holds the real region table.

- The address space of a process lives in the `Process` object as a
  page-table root and a region table; there is no address-space object, no
  pool for one, and no `AddressSpaceId` (D-65). Plan 10.5.2 named an id it
  defined nowhere. The kernel half is shared by copying the two page-map
  level four entries the kernel occupies, 256 for the window and 511 for
  the stacks, the boot information page, and the image; a kernel stack
  allocated later changes only tables below entry 511 and needs no second
  copy. Loading a root becomes the HAL trait `AddressSpaceControl` with a
  double, and the kernel loads one only when the incoming thread belongs to
  another process.
- An empty object pool is all zeros and its constructor is `const`, so the
  pools reach the `.bss` without passing through the boot stack (D-66). A
  `Pool<MemoryObject, 4096>` is around 230 KiB and the handle arena 512 KiB
  against a boot stack of 256 KiB, and `Global::init` takes its value by
  move. The generation of a slot now counts up in `allocate`, the free list
  is implicit through a high-water mark, `RegionTable` carries `kernel:
  bool` instead of `user: bool`, and `audhsos-sync` gains a
  `const`-initialized cell without the `Option` that `Global` has.
- The saved machine context of a thread is one word, the kernel stack
  pointer, and `Thread.context` is a `VirtAddr` (D-67). `kernel-objects`
  keeps its dependencies, and no type parameter for the machine context
  travels through the pools, the scheduler, the dispatcher, and
  `kernel-core`. The HAL trait writes the synthesized frame into the kernel
  stack as a slice of `u64` values, which is host-testable.
- The catalog marks where a phase boundary runs through an item, the way
  6.6.21 already did for the privileged instruction in user mode. The
  isolation item becomes two: a fault stops the thread in `Faulted` and
  leaves the system running, which Phase 5 carries, and the fault handler
  endpoint receives the message, which is marked from Phase 6. The system
  call items of 6.6.21 and 6.6.9 ask for a success and a failure test per
  call the phase implements, and for `Unsupported` from every call it does
  not.
- Phase 5 implements twenty of the forty-one system calls, and the plan and
  the roadmap name them instead of describing them as groups.
  `process_set_fault_handler` moves to Phase 6, where it belongs: it is a
  process call by name and an IPC call by nature, because the endpoint it
  names is a Phase 6 object.
- Roadmap 8.6 carries the status line every finished phase carries.
- The documents name the wrapper scripts under `tools/` where they named
  rustup's Cargo proxy: `sh tools/xtask.sh <subcommand>`, and
  `sh tools/xtask-check.sh` for the full check (D-64, amending D-35). The
  scripts put `~/.cargo/bin` in front of the `PATH`, so the proxy finds the
  pinned nightly and not MacPorts' `rustc`, and they are tracked, so a
  worktree session has them. 07 section 7.5 holds what they do and the rule
  for the mentions that still read `cargo xtask <subcommand>`: those are
  what CI runs and what a subcommand is called. README, `CONTRIBUTING.md`,
  `CLAUDE.md`, and the acceptance criteria of 08 and 10 name the scripts.

- `xtask fuzz` no longer links a runtime from the platform's clang, and
  the coverage instrumentation moved out of `RUSTFLAGS` into per-package
  settings in `fuzz/Cargo.toml`, with `fuzz/.cargo/config.toml` turning on
  the Cargo feature that allows them. The instrumentation now goes on the
  code under test and the targets and not on the engine that measures it,
  which is worth about three runs in four: on the `der` target the engine
  was the greater part of the counters that were cleared and read for
  every input, and none of them ever said anything about the input.

- `audhsos-der` no longer defines a time type. `Timestamp` is gone;
  `read_time`, `from_utc_time`, and `from_generalized_time` yield the
  `CivilTime` of `audhsos-time`, which closes the seam decision D-46
  opened. The parser kept the syntax — the form RFC 5280 allows, the
  digits, the `Z` suffix, the two-digit year window — and gave up the field
  ranges to the calendar. A day is now checked against the true length of
  its month, so the thirty-first of April and the twenty-ninth of February
  of a year that is not leap are refused where the old check against
  thirty-one let them through.
- `audhsos-x509` and `audhsos-tls` take the type from its owner:
  `Certificate::not_before` and `not_after`, the `now` of `verify_chain`,
  and the `now` of `ClientConfig` are a `CivilTime`. No signature changed
  shape, because the fields and their order did not.
- Section 11.14 loses the first of its four seams. What remains missing is
  not a conversion but a clock: no crate of this project reads one, so the
  value still enters from outside.

### Fixed

- `reap` no longer asks the scheduler which thread is running. A thread
  that ends leaves the processor in the same breath, so `current` is
  already empty when `thread_exit` returns — and the sweep then gave back
  the kernel stack the system call was standing on and took its pages out
  of the tables. The machine answered with a double fault in
  `Mapper::walk`. The caller now says which thread it is standing on: the
  caller of a system call, or the thread the kernel has just switched to.

- A subcommand that takes no option no longer ignores one. `lint`,
  `check-layering`, `check-deps`, `unsafe-budget`, `coverage`, `miri`,
  `doc`, and `check` read their arguments through one check that refuses
  what it does not know, as `run`, `build`, and the others already did.
  `check --quiet` before the option existed ran the whole check and
  reported success for a run nobody had asked for, and a typo did the same.

- `tools/cargo.sh` follows the other two wrappers: it `exec`s Cargo instead
  of running it, and leaves standard error where it was rather than folding
  it into standard output. Its exit status was already Cargo's, since a
  redirection is not a pipe. 07 section 7.5 names all three scripts.

- The wrapper scripts under `tools/` report what a run did. Both ended in
  `… 2>&1 | tail -60`, and a pipeline in `sh` exits with the status of its
  last command, so `sh tools/xtask-check.sh` returned zero however the
  check went: `&&` after it ran, and a red check could be committed. Each
  script now `exec`s Cargo, so output and exit status are the xtask's own.
  The pager and the colors stay off; nothing else is added, and shortening
  the output is the caller's business, which is where the status survives
  it.

- `audhsos-tls`: an alert from the peer was reported as
  `the record was not expected here`, and answered with one. Every alert
  but `close_notify` became `UnexpectedMessage`, which says the wrong
  thing — a server's `handshake_failure` is a message the client asked
  for — and then `fail` wrote `unexpected_message` back into a connection
  the peer had already closed, which RFC 8446 section 6.2 forbids: both
  sides close at once on a fatal alert. `TlsError::PeerAlert` now carries
  the code the peer sent, named where this client knows the name, and
  `Alert::for_error` answers `None` for it, which is what stops the reply.
  Seven bytes went back during a handshake and twenty-four after one; now
  none do.
- `audhsos-tls`: the signature scheme of a `CertificateVerify` was read for
  its hash and not for its curve. RFC 8446 section 4.2.3 has an ECDSA code
  point name both, and this client offers `ecdsa_secp384r1_sha384`
  (0x0503); a server could present a P-256 certificate, sign with it over a
  SHA-384 digest, and label the result 0x0503, and the handshake completed.
  Nothing was forged by it — the signature still had to verify under the
  leaf's real key, and the leaf still had to pass the path check — but the
  client was not holding a peer to the scheme it named. The scheme and the
  key now have to be the pair the code point stands for, and a mismatch is
  `illegal_parameter`. X.509 is unchanged and must be: `ecdsa-with-SHA384`
  binds no curve there, and certificates are signed that way. The constants
  are renamed `ECDSA_SECP256R1_SHA256` and `ECDSA_SECP384R1_SHA384`, the
  second of which was documented as `ecdsa_secp256r1_sha384` — a scheme
  that does not exist, which is where the confusion sat. Decision D-61.
- `audhsos-tls`: a `Certificate` message was refused whole when any entry
  in it failed to parse. RFC 8446 section 4.4.2 makes the entries behind
  the leaf an aid to path building and allows ones that belong to no path,
  and a server that sends its own root sends a certificate this client
  cannot read: Google Trust Services puts a P-384 root above a P-256
  chain, and `crypto-ec` has P-256 and Ed25519. Every such server was
  unreachable. An entry that does not parse is now passed over. The leaf
  still has to parse, and the path still has to reach an anchor through
  signatures that verify, so nothing a path check decided has changed.
- `audhsos-tls`: the alert that ends a connection went out under the
  handshake keys, and those are dropped the moment the application keys
  exist, so after the handshake it was written in the clear and the server
  could not read why its peer had gone. It now uses the keys of the epoch
  the connection has reached.
- `audhsos-tls`: the `change_cipher_spec` record of middlebox
  compatibility mode was accepted anywhere and whatever it carried. RFC
  8446 section 5 closes its window with the peer's `Finished` and allows
  it one value, and both are enforced.
- `audhsos-tls`: the sequence number is spent before its nonce is used
  rather than after, so that no path can hand the same nonce out twice.
  The last record of an epoch is still written; every call after it is
  refused.

- Plan 10.4 said that raising an interrupt vector from software was "not
  possible without asm" and settled for a weaker assertion about the
  spurious vector. That was written before `kernel-hal-x86_64::testing`
  existed, which now holds four `asm!` sites of its own and is allowlisted
  for them. The section says what the test is to assert, carries the
  `int` with the vector as an inline constant that the pinned toolchain
  accepts, and 4.5 lists the site.

- `kernel-hal-x86_64`: the boot information page was reported as a memory
  region with its virtual address, which `PhysAddr::new` rejects, so the
  region was silently dropped and no boot report ever showed a
  `boot-info` line. The entry point now walks the loader's tables for
  `BOOT_INFO_VADDR` and reports the frame that walk names.

### Changed

- The object pools live in the `.bss` of the kernel image, not in the
  kernel reserve (D-57): a `Pool<T, N>` is a typed array, and putting one
  into raw frames would need `unsafe` in a logic crate. Document 2.4.1 said
  the reserve holds them and is corrected. The reserve holds page tables,
  kernel stacks, and the IPC buffers of threads.
- The handle slots of the machine are one shared arena of `HANDLE_ENTRIES`
  (16384) and `HANDLES_PER_PROCESS` (4096) is the ceiling the quota
  enforces against it, not memory set aside per process (D-58). This
  supersedes the handle part of D-57: 1024 handles were too few for
  `server-memory`, which holds one handle per memory object it hands out
  and can therefore reach `MEMORY_OBJECTS`, and 4096 inside every `Process`
  would have been 8 MiB of `.bss` for the one process that needs them.
  Plan 10.5.2 describes the arena, and 2.3.2 is worded for it.
- `THREADS` and `KERNEL_STACKS` are 256 and `KERNEL_STACK_SLOTS` follows
  them, because every thread costs five frames of the reserve and 1024 of
  them would need 5120 against the 4048 the reference machine has.
  `PROCESSES` is 64 and `HANDLES_PER_PROCESS` is 1024, because the handle
  table lives in the `Process` object and 256 tables of `1 << 16` entries
  would be 512 MiB of `.bss`. The reference machine keeps its 256 MiB.
- `kernel-hal-x86_64::WindowAccess` becomes `PhysicalWindow` in a module
  of its own and gains the byte access the IPC buffers and the boot image
  header need; `paging` keeps the lookaside buffer and the page-table
  root.
- The kernel binary carries `kernel-hal-api`, `kernel-mm`, and
  `kernel-types` as dev-dependencies for its test kernels; the kernel
  image itself keeps its three dependencies.
- `UnixTime` moves out of `audhsos-der` into the new `audhsos-time`
  crate, and the trust-anchor PEM decoding into `audhsos-encoding`
  (D-46, D-47); document 11 is amended accordingly.
- The crate catalog, the repository layout, the layering rules, and the
  duplication table of document 5 list the crates of document 12; the
  shared-crate list of layering rule 4 gains the three foundations.
- The roadmap and the document index state the status of track C as
  implemented through step T2, which the crates already were.
