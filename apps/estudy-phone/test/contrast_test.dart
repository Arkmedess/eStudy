import 'package:estudy_phone/src/theme/palettes.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

double _contrast(Color front, Color back) {
  final a = Color.alphaBlend(front, back).computeLuminance();
  final b = back.computeLuminance();
  return a > b ? (a + 0.05) / (b + 0.05) : (b + 0.05) / (a + 0.05);
}

/// Contas com as próprias cores: a diretriz do Flutter fotografa em 1x e erra em letra fina.
void main() {
  final all = [
    for (final MapEntry(:key, value: (light, dark)) in palettes.entries) ...[
      ('$key claro', light),
      ('$key escuro', dark),
    ],
  ];
  for (final (name, c) in all) {
    test('texto do tema $name tem contraste de 4,5', () {
      final pairs = [
        for (final back in [c.bg, c.card, c.panel])
          for (final front in [c.text, c.muted, c.accent]) (front, back),
        (c.onAccent, c.accent),
        (c.bg, c.text),
        for (final tone in c.categories) ...[(tone.solid, c.card), (tone.solid, tone.chip)],
      ];
      for (final (front, back) in pairs) {
        expect(_contrast(front, back), greaterThanOrEqualTo(4.5), reason: '$front em $back');
      }
    });
  }
}
