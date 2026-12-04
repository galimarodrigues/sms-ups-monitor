# Componentes de terceiros

O código próprio deste projeto está sob a licença MIT. Dependências têm suas
próprias licenças e avisos, que acompanham suas respectivas fontes. A lista
completa de versões é registrada em `Cargo.lock`. Para inspecionar as licenças
das dependências instaladas, execute `cargo metadata --locked --format-version 1`.

As dependências diretas incluem Axum, Clap, hidapi-rs, rusqlite, Serde e Tokio.
A árvore resolvida para macOS também inclui componentes sob MIT, Apache-2.0,
BSD-3-Clause, Zlib, Unicode-3.0 e Unlicense, conforme a opção disponível em cada
pacote. `matchit`, por exemplo, declara MIT **e** BSD-3-Clause. Ao distribuir
um binário, inclua os textos e avisos aplicáveis de toda a árvore resolvida,
bem como os avisos da biblioteca padrão Rust.

O `hidapi-rs` usa a biblioteca C HIDAPI, que oferece uma opção de licença BSD.
O aviso desta opção é reproduzido abaixo. O recurso `bundled` de `rusqlite`
compila SQLite, cujos autores o dedicaram ao domínio público. Consulte
[SQLite Copyright](https://sqlite.org/copyright.html).

O driver Linux `cypress_m8` e o driver NUT `sms_ser` foram consultados como
referências técnicas e possuem licenças GPL. A implementação do projeto foi
escrita em Rust para o protocolo observado e as fontes consultadas estão
registradas em `docs/protocolo.md`.

## HIDAPI C — opção BSD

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
