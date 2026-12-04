# Monitor do Nobreak SMS

Monitor local de um **SMS Manager Net4+ Expert 1400 VA (µSM1400BI Expert)**
conectado por USB ao macOS em Apple Silicon. O coletor é escrito em Rust e
mostra as leituras em uma interface web local ou em uma janela de aplicativo
macOS. O histórico é armazenado em SQLite no computador.

Este projeto é independente do SMS PowerView. O protocolo foi investigado com
um equipamento real. Veja os quadros capturados, as referências e os limites
em [docs/protocolo.md](docs/protocolo.md).

## O que o monitor mostra

- Tensão de entrada e de saída, frequência de saída e temperatura informada.
- Indicação de bateria e carga de saída reportadas pelo nobreak.
- Operação pela rede ou em bateria, validada com um teste de falta e retorno de energia.
- Histórico recente em gráficos e tabela, exportação CSV de medições e resumo de interrupções.
- Estado da comunicação e alertas no navegador enquanto o painel estiver aberto e as notificações estiverem autorizadas.

A indicação de bateria varia conforme as condições de operação e ainda não foi
calibrada como capacidade restante. Os percentuais de bateria e carga são
interpretações do protocolo. Watts, energia em Wh, autonomia e tempo de recarga
não estão disponíveis como medições validadas. Os gráficos usam as últimas 120
amostras. A tabela de interrupções mostra até 50 eventos recentes e o resumo
considera as janelas móveis das últimas 24 horas, 7 e 30 dias.

Uma interrupção é registrada quando uma leitura indica operação em bateria.
Ela pode ser causada por outras condições da rede além de queda total. Os
horários e a duração dependem do intervalo de coleta. Eventos ocorridos com o
monitor desligado não são capturados. Durações com lacunas de comunicação são
sinalizadas e excluídas dos totais do resumo.

## Usar o aplicativo macOS

Abra `Monitor do Nobreak.app` pelo Finder. Conecte o cabo USB ao nobreak e ao
Mac. A janela mostra o painel e inicia a coleta. Fechar a janela encerra o
aplicativo e a coleta. O aplicativo não é iniciado automaticamente ao entrar
no Mac.

O histórico fica em `~/Library/Application Support/SMS UPS Monitor/historico.sqlite3`.
Ele é preservado entre execuções. As notificações na janela do aplicativo usam
o recurso do WebKit e sua entrega ainda precisa ser validada. O aplicativo
compilado localmente não possui assinatura de desenvolvedor nem notarização.

Para gerar o `.app` a partir do código, instale Rust estável e as ferramentas
do Xcode, depois execute `./mac/build.sh`. O resultado fica em
`build/Monitor do Nobreak.app`. O script também gera o ícone a partir de
`mac/icone.png` usando as ferramentas `sips` e `iconutil` do macOS.

## Usar pelo terminal e navegador

Requisitos de compilação: Rust estável, Cargo e ferramentas de linha de comando
do Xcode. A versão testada utiliza macOS em Apple Silicon. Na pasta do projeto:

```sh
cargo run --locked -- probe
cargo run --locked -- read
cargo run --locked -- serve
```

`probe` identifica o conversor HID. `read` faz uma consulta de medidores;
`read --trace` mostra os relatórios recebidos para diagnóstico. `serve` inicia
a coleta e o painel em <http://127.0.0.1:8787/>. Encerre com Control+C.
O padrão é coletar a cada 10 segundos e criar `sms-ups-monitor.sqlite3` no
diretório de execução. Para escolher caminho, porta e intervalo:

```sh
cargo run --locked -- serve --db ./historico.sqlite3 --port 8787 --interval 10
```

No navegador, clique em **Ativar alertas** e autorize as notificações para receber
avisos enquanto a aba estiver aberta. O botão **Exportar histórico CSV** baixa
as medições disponíveis. A coluna `horario_unix_ms` representa milissegundos
desde 1º de janeiro de 1970 em UTC. Valores ausentes em leituras antigas são
deixados em branco.

## Como funciona

O macOS identifica o conversor Cypress como USB HID `04b4:5500`. O transporte
usa HIDAPI e configura a UART do conversor para 2400 baud, 8N1. O coletor
envia uma consulta de leitura do protocolo SMS monofásico e valida tamanho,
delimitadores e checksum da resposta antes de produzir uma medição.

- `src/transport.rs` implementa acesso HID, transmissão e timeout.
- `src/protocol.rs` interpreta e valida as respostas.
- `src/storage.rs` grava medições e transições em SQLite.
- `src/monitor.rs` executa a coleta e disponibiliza o painel HTTP local.
- `src/web/` contém a interface, e `mac/` contém o invólucro macOS.

O mesmo VID/PID pode identificar outros dispositivos que usam o conversor.
O projeto foi testado com o modelo informado acima. Suporte Linux e outros
modelos exigem validação. O código atual implementa somente a consulta de
medidores e não expõe comandos de controle do nobreak.

## Desenvolvimento e testes

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Os testes incluem interpretação de quadros reais capturados do equipamento,
checksum, timeout, preservação de dados antigos e cálculo de interrupções.
Testes unitários não substituem a validação em hardware. Os comandos de
compilação e testes não exigem que o nobreak esteja conectado.

## Licenças e referências

O código próprio usa a [licença MIT](LICENSE). Consulte
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para componentes de terceiros
e as obrigações de distribuição. Os protocolos e referências consultados
estão descritos em [docs/protocolo.md](docs/protocolo.md).
