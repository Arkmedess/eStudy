import 'dart:math';

import 'package:estudy_phone/src/features/focus/focus_dial.dart';
import 'package:estudy_phone/src/shared/clock_face.dart';
import 'package:estudy_phone/src/theme/app_theme.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const _side = 240.0;

/// Refaça a grade com `flutter test --update-goldens test/focus_dial_test.dart`.
void main() {
  Widget dial(ClockFace face, {int left = 1500, String? note}) => SizedBox.square(
    dimension: _side,
    child: FocusDial(
      face: face,
      theme: 'oliva',
      totalSeconds: 3000,
      leftSeconds: left,
      paused: note != null,
      note: note,
      plant: (size) => SizedBox.square(
        key: const Key('planta'),
        dimension: size,
        child: const Placeholder(strokeWidth: 1),
      ),
    ),
  );

  Widget app(Widget child, [Brightness brightness = Brightness.light]) => MaterialApp(
    theme: studyTheme(brightness),
    debugShowCheckedModeBanner: false,
    builder: (context, inner) =>
        MediaQuery(data: MediaQuery.of(context).copyWith(disableAnimations: true), child: inner!),
    home: Scaffold(body: Center(child: child)),
  );

  /// Até onde vai o canto mais distante de `box`, medido do centro do mostrador.
  double reach(WidgetTester tester, Rect box) {
    final center = tester.getCenter(find.byType(FocusDial));
    return [
      box.topLeft,
      box.topRight,
      box.bottomLeft,
      box.bottomRight,
    ].map((corner) => (corner - center).distance).reduce(max);
  }

  for (final face in ClockFace.values) {
    testWidgets('${face.name}: o tempo fica no centro, cabe no miolo e não dança', (tester) async {
      await tester.pumpWidget(app(dial(face)));
      final center = tester.getCenter(find.byType(FocusDial));
      final time = tester.getRect(find.text('25:00'));
      final radius = _side / 2 * face.core;
      expect((time.center.dx - center.dx).abs(), lessThan(0.5));
      expect((time.center.dy - center.dy).abs(), lessThan(time.height * 0.1));
      // Largura e altura dos algarismos, sem a folga da caixa da letra.
      final digits = Rect.fromCenter(center: center, width: time.width, height: time.height * 0.73);
      expect(reach(tester, digits), lessThan(radius * 0.95));
      final plant = tester.getRect(find.byKey(const Key('planta')));
      expect(plant.bottom, lessThanOrEqualTo(digits.top));
      expect(reach(tester, plant), lessThan(radius * 1.04));

      for (final (left, text) in [(671, '11:11'), (2888, '48:08'), (59, '00:59')]) {
        await tester.pumpWidget(app(dial(face, left: left, note: 'em pausa')));
        expect(tester.getRect(find.text(text)), rectMoreOrLessEquals(time));
      }
      final note = tester.getRect(find.text('em pausa'));
      expect(note.top, greaterThanOrEqualTo(digits.bottom));
      expect(reach(tester, note), lessThan(radius * 1.04));
    });
  }

  for (final brightness in Brightness.values) {
    testWidgets('os dezessete com o tempo (${brightness.name})', (tester) async {
      tester.view
        ..physicalSize = const Size(1000, 1250)
        ..devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await tester.pumpWidget(
        app(
          Wrap(
            spacing: 10,
            runSpacing: 10,
            children: [
              for (final face in ClockFace.values)
                dial(face, left: 1688, note: face.index.isEven ? 'em pausa' : null),
            ],
          ),
          brightness,
        ),
      );
      await expectLater(
        find.byType(Wrap),
        matchesGoldenFile('goldens/foco-relogios_${brightness.name}.png'),
      );
    });
  }
}
