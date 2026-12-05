# Transport and protocol

The equipment is an SMS Manager Net4+ Expert 1400 VA (µSM1400BI Expert)
connected over USB to a Mac with Apple Silicon. When only the UPS USB cable was
disconnected and reconnected, the Cypress HID service `04b4:5500` disappeared
and returned. macOS exposes the USB collection on usage page `0xffa0`, usage
`1`, with 8-byte input and output reports and a 5-byte configuration report.
These reports have no numbered report ID. The USB identifier belongs to the
converter and may also appear in other equipment.

## Read query

The SMS single-phase protocol documentation identifies the binary `Q` query
as a request for measurements and status. The historical NET4+ report using the
same converter and the protocol references support choosing this query. The
program uses only this SMS protocol operation. The 2400 baud, 8N1 setting is
applied to the USB converter's UART before the query. It is not a UPS
configuration command.

The 8-byte Cypress transport reserves the first byte for control or status
signals and the payload length. The SMS layer receives only the concatenated
serial data. A valid measurement response contains 18 bytes, including
delimiters and checksum. Voltage, frequency, and temperature values are read in
tenths. Fields with uncertain meaning or scale are excluded from the interface.

## References

- [NUT single-phase protocol documentation](https://github.com/networkupstools/nut/blob/master/docs/sms-brazil-protocol.txt)
- [NET4+ 1400 VA report on the NUT mailing list](https://www.mail-archive.com/nut-upsdev%40lists.alioth.debian.org/msg03444.html)
- [Converter format in the Linux Cypress driver](https://github.com/torvalds/linux/blob/master/drivers/usb/serial/cypress_m8.c)
- [HIDAPI and its platform backends](https://github.com/libusb/hidapi)

## Hardware-verified reading

On December 4, 2026, the UPS returned the serial sequence below after a
measurement query:

```text
3d 00 00 04 d8 04 60 00 64 02 58 03 e8 01 22 09 ae 0d
```

The sum of the bytes through the checksum is zero modulo 256. The decoded values
were 124.0 V input, 112.0 V output, 60.0 Hz output, and 29.0 °C. This capture is
reused in an automated parser test.

## Battery and status field investigation

The response to the `Q` query includes a 16-bit integer in bytes 11 and 12 and
a status byte at position 15, counting from zero. The protocol XML calls the
first field `PorcentagemTensaoBateria`. The NUT driver divides it by 10 and
interprets the result as a battery percentage. This field should be treated as
an indication from the equipment, without assuming that it accurately measures
battery capacity or health.

NUT interprets bits 7 and 6 of the status byte as on-battery operation and low
battery. The other bits indicate additional states, including test, audible
alarm, operation, boost, and bypass. Each indication still needs to be checked
against the behavior of this particular unit.

On December 4, 2026, while mains power was present, captured frames contained
a raw battery field of `1000` and status bytes `0x29` and `0x09`. The scale
used by NUT would correspond to 100.0%. In both status bytes, the on-battery
and low-battery bits were clear. These records alone do not confirm the
accuracy of the percentage or the detection of a power failure.

- [NUT SMS single-phase driver](https://github.com/networkupstools/nut/blob/master/drivers/sms_ser.c)

### Controlled power test

The user disconnected the UPS mains input while keeping USB connected, then
restored power. On December 4, 2026, the following frames were captured, all
with valid checksums:

- Before the test, with mains power present at 17:58:42, the raw battery field
  was 1000 and the status was `0x09`. Bits `0x80` and `0x40` were clear.
- On battery at 17:58:44, the raw field was 1000 and the status was `0x89`.
  Bit `0x80` became set and the reported input voltage dropped to 0 V.
- After mains power returned at 17:59:10, the raw field was 700 and the status
  was `0x09`. The field then rose to 720 and 730, while bit `0x80` remained clear.

The test confirmed that bit `0x80` tracks the transition between mains and
battery operation on this unit. Bit `0x40` remained clear. There was no low
battery condition to verify its meaning. The change from 1000 to 700 and quick
recovery to 730 are consistent with an indication sensitive to voltage and load
conditions, but do not establish its calculation method or validate battery
state of charge, runtime, or health.

Representative frames:

```text
mains:     3d 00 00 04 c4 04 60 00 5a 02 58 03 e8 01 36 09 b8 0d
battery:   3d 00 00 00 00 04 92 00 5a 02 4e 03 e8 01 36 89 d8 0d
restored:  3d 00 00 04 c4 04 60 00 5a 02 58 02 bc 01 36 09 e5 0d
```
