import 'package:estudy_phone/src/app.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// Imagens de referência; refaça com `flutter test --update-goldens test/golden_test.dart`.
void main() {
  const sizes = [Size(360, 640), Size(412, 915)];
  const tabs = {
    'hoje': 'Hoje',
    'tarefas': 'Tarefas',
    'habitos': 'Hábitos',
    'foco': 'Foco',
    'foco-em-pausa': 'Foco',
  };

  for (final size in sizes) {
    for (final brightness in Brightness.values) {
      for (final MapEntry(key: name, value: tab) in tabs.entries) {
        final file = '${name}_${size.width.toInt()}x${size.height.toInt()}_${brightness.name}';
        testWidgets(file, (tester) async {
          tester.view
            ..physicalSize = size
            ..devicePixelRatio = 1;
          tester.platformDispatcher.platformBrightnessTestValue = brightness;
          addTearDown(tester.view.reset);
          addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
          final core = sampleCore();
          if (name == 'foco-em-pausa') {
            core.running = block(980, paused: true, title: 'Lista 3 de derivadas');
          }
          await tester.pumpWidget(
            StudyApp(open: (_) async => core, clock: () => DateTime(2026, 12, 30, 12)),
          );
          await tester.pumpAndSettle();
          await tester.tap(
            find.descendant(of: find.byType(NavigationBar), matching: find.text(tab)),
          );
          await tester.pumpAndSettle();
          await expectLater(find.byType(StudyApp), matchesGoldenFile('goldens/$file.png'));
        });
      }
    }
  }
}
