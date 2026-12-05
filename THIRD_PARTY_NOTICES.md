# Third-party components

The project's own code is licensed under the MIT License. Dependencies have
their own licenses and notices, which accompany their respective sources. The
complete list of versions is recorded in `Cargo.lock`. To inspect the licenses
of installed dependencies, run `cargo metadata --locked --format-version 1`.

Direct dependencies include Axum, Clap, hidapi-rs, rusqlite, Serde, and Tokio.
The resolved dependency tree for macOS also includes components under MIT,
Apache-2.0, BSD-3-Clause, Zlib, Unicode-3.0, and Unlicense, depending on the
option available for each package. For example, `matchit` declares MIT **and**
BSD-3-Clause. When distributing a binary, include the applicable license texts
and notices for the entire resolved dependency tree, as well as notices for the
Rust standard library.

`hidapi-rs` uses the HIDAPI C library, which offers a BSD license option. The
notice for that option is reproduced below. The `bundled` feature of `rusqlite`
compiles SQLite, which its authors have dedicated to the public domain. See
[SQLite Copyright](https://sqlite.org/copyright.html).

The Linux `cypress_m8` driver and NUT `sms_ser` driver were consulted as
technical references and are GPL-licensed. The project's implementation was
written in Rust for the observed protocol. Consulted sources are recorded in
`docs/protocolo.md`.

## HIDAPI C — BSD option

Copyright (c) 2010, Alan Ott, Signal 11 Software
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright notice,
      this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of Signal 11 Software nor the names of its
      contributors may be used to endorse or promote products derived from
      this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
