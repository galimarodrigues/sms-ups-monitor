# Transporte e protocolo

O equipamento é um SMS Manager Net4+ Expert 1400 VA (µSM1400BI Expert) conectado
por USB a um Mac Apple Silicon. Ao retirar e recolocar apenas o cabo USB, o
serviço HID Cypress `04b4:5500` desapareceu e voltou. O macOS expõe a coleção
USB na página `0xffa0`, uso `1`, com relatórios de entrada e saída de 8 bytes
e relatório de configuração de 5 bytes. Esses relatórios não têm ID numérico.
O identificador USB pertence ao conversor e pode aparecer em outros equipamentos.

## Consulta de leitura

A documentação do protocolo SMS monofásico identifica a consulta binária
`Q` como leitura de medidores e estado. O relato histórico do NET4+ com o
mesmo conversor e as referências do protocolo fundamentam a escolha dessa
consulta. O programa utiliza somente essa operação do protocolo SMS. A
configuração de 2400 baud, 8N1 é aplicada à UART do conversor USB, antes
da consulta. Ela não corresponde a um comando de configuração do nobreak.

O transporte Cypress de 8 bytes reserva o primeiro byte aos sinais de
controle ou estado e ao comprimento da carga. A camada SMS recebe apenas
os dados seriais concatenados. Uma resposta válida de medidores contém
18 bytes, incluindo delimitadores e checksum. As grandezas de tensão,
frequência e temperatura são lidas em décimos. Campos com semântica ou
escala incerta ficam fora da interface.

## Referências

- [Documentação do protocolo monofásico no NUT](https://github.com/networkupstools/nut/blob/master/docs/sms-brazil-protocol.txt)
- [Relato com um NET4+ de 1400 VA na lista do NUT](https://www.mail-archive.com/nut-upsdev%40lists.alioth.debian.org/msg03444.html)
- [Formato do conversor no driver Cypress Linux](https://github.com/torvalds/linux/blob/master/drivers/usb/serial/cypress_m8.c)
- [HIDAPI e os backends por plataforma](https://github.com/libusb/hidapi)

## Leitura confirmada em hardware

Em 4 de dezembro de 2026, o nobreak devolveu a sequência serial abaixo
após a consulta de medidores:

```text
3d 00 00 04 d8 04 60 00 64 02 58 03 e8 01 22 09 ae 0d
```

A soma dos bytes até o checksum é zero módulo 256. A interpretação produziu
124,0 V na entrada, 112,0 V na saída, 60,0 Hz na saída e 29,0 °C. A captura
é reutilizada em um teste automatizado do parser.

## Investigação dos campos de bateria e estado

A resposta da consulta `Q` inclui um inteiro de 16 bits nos bytes 11 e 12
e um byte de estado na posição 15, contando a partir de zero. O XML do
protocolo chama o primeiro de `PorcentagemTensaoBateria`. O driver NUT
interpreta seu valor dividido por 10 como percentual de bateria. O campo
deve ser tratado como indicação do equipamento, sem presumir que represente
uma medição precisa da capacidade ou da saúde da bateria.

O NUT interpreta o byte de estado com os bits 7 e 6 indicando operação em
bateria e bateria baixa. Os demais bits indicam outros estados, incluindo
teste, alarme sonoro, funcionamento, boost e bypass. Cada indicação ainda
precisa ser confrontada com o comportamento deste exemplar.

Em 4 de dezembro de 2026, com alimentação presente, foram capturados quadros
com campo bruto de bateria `1000` e estados `0x29` e `0x09`. A escala
usada pelo NUT corresponderia a 100,0%. Os dois estados mantiveram os bits
de operação em bateria e bateria baixa em zero. Estes registros isolados
não confirmam a precisão do percentual nem a detecção da falta de energia.

- [Driver SMS monofásico do NUT](https://github.com/networkupstools/nut/blob/master/drivers/sms_ser.c)

### Teste controlado de alimentação

O usuário interrompeu a alimentação de entrada do nobreak mantendo o USB
conectado e depois restaurou a energia. Em 4 de dezembro de 2026 foram
capturados os seguintes quadros, todos com checksum válido:

- Antes, com rede presente às 17:58:42, campo de bateria bruto 1000 e
  estado `0x09`. Os bits `0x80` e `0x40` estavam desativados.
- Em bateria às 17:58:44, campo bruto 1000 e estado `0x89`. O bit
  `0x80` ficou ativo e a entrada reportada passou a 0 V.
- Após retorno da rede às 17:59:10, campo bruto 700 e estado `0x09`.
  Em seguida o campo subiu para 720 e 730, enquanto o bit `0x80` permaneceu
  desativado.

O teste confirmou neste exemplar que o bit `0x80` acompanha a transição
entre rede e operação em bateria. O bit `0x40` permaneceu desativado,
sem uma situação de bateria baixa para verificar sua semântica. A variação
de 1000 para 700 e recuperação rápida para 730 é compatível com uma
indicação sensível à tensão e às condições de carga, mas não permite
concluir o método de cálculo nem validar estado de carga, autonomia ou
saúde das baterias.

Quadros representativos:

```text
rede:     3d 00 00 04 c4 04 60 00 5a 02 58 03 e8 01 36 09 b8 0d
bateria:  3d 00 00 00 00 04 92 00 5a 02 4e 03 e8 01 36 89 d8 0d
retorno:  3d 00 00 04 c4 04 60 00 5a 02 58 02 bc 01 36 09 e5 0d
```
