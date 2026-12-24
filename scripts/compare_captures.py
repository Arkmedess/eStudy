#!/usr/bin/env python3
"""Compara duas capturas do app e reprova se elas forem visivelmente diferentes."""

import struct
import sys
import zlib
from pathlib import Path

SIGNATURE = b"\x89PNG\r\n\x1a\n"
BYTES = 4
# Placas arredondam cores e bordas de um jeito um pouco diferente.
TOLERANCE = 24
MAX_DIFFERENT = 0.5


def _nearest(left: int, up: int, corner: int) -> int:
    """Previsão `Paeth` do formato PNG."""
    guess = left + up - corner
    return min((left, up, corner), key=lambda value: abs(guess - value))


def _row(kind: int, line: bytearray, above: bytearray) -> bytearray:
    """Desfaz o filtro de uma linha."""
    if kind == 2:
        return bytearray((value + up) & 255 for value, up in zip(line, above))
    if kind:
        for at in range(len(line)):
            left, corner = (line[at - BYTES], above[at - BYTES]) if at >= BYTES else (0, 0)
            up = above[at]
            base = {1: left, 3: (left + up) // 2}.get(kind)
            line[at] = (line[at] + (_nearest(left, up, corner) if base is None else base)) & 255
    return line


def pixels(data: bytes) -> tuple[tuple[int, int], bytes]:
    """Tamanho e cores (RGBA de 8 bits, como o app grava)."""
    if not data.startswith(SIGNATURE):
        raise ValueError("não é um PNG")
    at, packed, size = len(SIGNATURE), b"", (0, 0)
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at : at + 8])
        body = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            size = struct.unpack(">II", body[:8])
            if body[8:] != b"\x08\x06\x00\x00\x00":
                raise ValueError("esperava RGBA de 8 bits, sem entrelaçar")
        elif kind == b"IDAT":
            packed += body
        at += length + 12
    raw, stride = zlib.decompress(packed), size[0] * BYTES
    above, rows = bytearray(stride), []
    for start in range(0, len(raw), stride + 1):
        above = _row(raw[start], bytearray(raw[start + 1 : start + 1 + stride]), above)
        rows.append(bytes(above))
    return size, b"".join(rows)


def different(first: bytes, second: bytes) -> float:
    """Porcentagem de pixels diferentes entre dois PNGs."""
    (size, one), (other_size, two) = pixels(first), pixels(second)
    if size != other_size:
        return 100.0
    far = {at // BYTES for at, (a, b) in enumerate(zip(one, two)) if abs(a - b) > TOLERANCE}
    return 100 * len(far) / (size[0] * size[1])


def main(names: list[str]) -> int:
    """Compara os dois arquivos pedidos."""
    if len(names) != 2:
        print("Uso: compare_captures.py a.png b.png", file=sys.stderr)
        return 2
    share = different(*(Path(name).read_bytes() for name in names))
    print(f"{share:.2f}% dos pixels diferentes (teto: {MAX_DIFFERENT}%)")
    return int(share > MAX_DIFFERENT)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
