import unittest

from check_no_samples import found_in, sample_texts

SOURCES = {
    "crates/a/state/samples.rs": 'x("Lista 3 de cálculo"); y("Início da semana"); z("curto");',
    "crates/a/view.rs": 'text("Início da semana")',
}


class CheckNoSamplesTest(unittest.TestCase):
    def test_only_texts_exclusive_to_samples_count(self):
        self.assertEqual(sample_texts(SOURCES), {"Lista 3 de cálculo"})

    def test_finds_the_text_inside_the_program(self):
        texts = sample_texts(SOURCES)
        self.assertEqual(found_in("..Lista 3 de cálculo..".encode(), texts), ["Lista 3 de cálculo"])
        self.assertEqual(found_in(b"\x00Hoje\x00", texts), [])


if __name__ == "__main__":
    unittest.main()
