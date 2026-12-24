"""Testes da comparação de capturas."""

import struct
import unittest
import zlib

import compare_captures as captures


def png(width: int, rows: list[bytes]) -> bytes:
    """PNG mínimo; cada linha já vem com o byte do filtro."""

    def chunk(kind: bytes, body: bytes) -> bytes:
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    header = struct.pack(">II", width, len(rows)) + b"\x08\x06\x00\x00\x00"
    body = zlib.compress(b"".join(rows))
    return captures.SIGNATURE + chunk(b"IHDR", header) + chunk(b"IDAT", body) + chunk(b"IEND", b"")


class CompareCapturesTest(unittest.TestCase):
    """A comparação tolera arredondamento e reprova o que some da tela."""

    def test_every_png_filter_gives_the_same_image(self) -> None:
        plain = png(2, [b"\0" + bytes([10] * 4 + [30] * 4)] * 2)
        first = b"\1" + bytes([10] * 4 + [20] * 4)
        for second in (
            b"\1" + bytes([10] * 4 + [20] * 4),
            b"\2" + bytes(8),
            b"\3" + bytes([5] * 4 + [10] * 4),
            b"\4" + bytes(8),
        ):
            with self.subTest(filtro=second[0]):
                self.assertEqual(captures.pixels(png(2, [first, second])), captures.pixels(plain))

    def test_rounding_passes_and_missing_card_is_reported(self) -> None:
        line = lambda value: b"\0" + bytes([value] * 8)  # noqa: E731
        card = png(2, [line(200), line(200)])
        self.assertEqual(captures.different(card, png(2, [line(203), line(200)])), 0)
        self.assertEqual(captures.different(card, png(2, [line(100), line(200)])), 50)
        self.assertEqual(captures.different(card, png(2, [line(200)])), 100)


if __name__ == "__main__":
    unittest.main()
