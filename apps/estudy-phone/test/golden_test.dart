import 'package:estudy_phone/src/app.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// Imagens de referência; refaça com `flutter test --update-goldens test/golden_test.dart`.
void main() {
  const sizes = [Size(360, 640), Size(412, 915)];
  // Nome da imagem, aba e tela aberta a partir de Mais.
  const screens = [
    ('inicio', 'Início', null),
    ('tarefas', 'Tarefas', null),
    ('foco', 'Foco', null),
    ('foco-em-pausa', 'Foco', null),
    ('foco-terminado', 'Foco', null),
    ('estudos', 'Estudos', null),
    ('mais', 'Mais', null),
    ('jardim', 'Mais', 'Jardim'),
    ('herbario', 'Mais', 'Jardim'),
    ('agenda', 'Mais', 'Agenda'),
    ('leitura', 'Mais', 'Leitura'),
    ('financas', 'Mais', 'Finanças'),
    ('anotacoes', 'Mais', 'Anotações'),
    ('habitos', 'Mais', 'Hábitos'),
    ('perfil', 'Mais', 'Estudante'),
    ('loja', 'Mais', 'Loja'),
    ('loja-pets', 'Mais', 'Loja'),
    ('nuvem', 'Mais', 'Nuvem e cópias'),
  ];

  for (final size in sizes) {
    for (final brightness in Brightness.values) {
      for (final (name, tab, inner) in screens) {
        final file = '${name}_${size.width.toInt()}x${size.height.toInt()}_${brightness.name}';
        testWidgets(file, (tester) async {
          tester.view
            ..physicalSize = size
            ..devicePixelRatio = 1;
          tester.platformDispatcher.platformBrightnessTestValue = brightness;
          addTearDown(tester.view.reset);
          addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
          final core = sampleCore(dark: brightness == Brightness.dark);
          if (name == 'foco-em-pausa') {
            core.running = block(980, paused: true, title: 'Lista 3 de derivadas');
          }
          if (name == 'foco-terminado') core.running = block(0);
          await tester.pumpWidget(
            StudyApp(
              open: (_) async => core,
              clock: () => DateTime(2026, 12, 30, 12),
              device: FakeDevice(),
            ),
          );
          await tester.pumpAndSettle();
          await tester.tap(
            find.descendant(of: find.byType(NavigationBar), matching: find.text(tab)),
          );
          await tester.pumpAndSettle();
          if (inner != null) {
            await tester.scrollUntilVisible(
              find.text(inner),
              200,
              scrollable: find.byType(Scrollable).hitTestable().first,
            );
            await tester.ensureVisible(find.text(inner));
            await tester.pumpAndSettle();
            await tester.tap(find.text(inner));
            await tester.pumpAndSettle();
          }
          if (name == 'herbario') {
            await tester.scrollUntilVisible(
              find.text('Lendárias'),
              200,
              scrollable: find.byType(Scrollable).hitTestable().first,
            );
            await tester.pumpAndSettle();
          }
          if (name == 'loja-pets') {
            await tester.tap(find.text('Pets'));
            await tester.pumpAndSettle();
          }
          await expectLater(find.byType(StudyApp), matchesGoldenFile('goldens/$file.png'));
        });
      }
    }
  }
}
