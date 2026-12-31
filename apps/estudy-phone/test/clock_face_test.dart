import 'package:estudy_phone/src/shared/clock_face.dart';
import 'package:estudy_phone/src/theme/app_theme.dart';
import 'package:estudy_phone/src/theme/palettes.dart';
import 'package:estudy_phone/src/theme/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

/// Refaça a grade com `flutter test --update-goldens test/clock_face_test.dart`.
void main() {
  final vivid = palettes['oliva']!.$1.vivid;

  Widget app(Widget child, {Brightness brightness = Brightness.light, bool calm = false}) =>
      MaterialApp(
        theme: studyTheme(brightness),
        themeAnimationDuration: Duration.zero,
        debugShowCheckedModeBanner: false,
        builder: (context, inner) => MediaQuery(
          data: MediaQuery.of(context).copyWith(disableAnimations: calm),
          child: inner!,
        ),
        home: Scaffold(body: Center(child: child)),
      );

  Widget dial(
    ClockFace face, {
    double progress = 0.4,
    bool still = false,
    String theme = 'oliva',
  }) => SizedBox.square(
    dimension: 240,
    child: ClockFaceView(face: face, progress: progress, color: vivid, theme: theme, still: still),
  );

  test('a chave gravada é o nome do mostrador', () {
    expect(ClockFace.values.length, 17);
    for (final face in ClockFace.values) {
      expect(ClockFace.fromKey(face.name), face);
    }
    expect(ClockFace.fromKey('outro'), isNull);
  });

  for (final brightness in Brightness.values) {
    testWidgets('todos pintam nas pontas (${brightness.name})', (tester) async {
      for (final face in ClockFace.values) {
        for (final progress in [0.0, 0.4, 1.0]) {
          await tester.pumpWidget(
            app(dial(face, progress: progress, still: true), brightness: brightness),
          );
          expect(tester.takeException(), isNull, reason: '${face.name} $progress');
        }
      }
    });
  }

  testWidgets('o anel pinta com o enfeite de cada tema', (tester) async {
    const themes = [
      'oliva', 'menta', 'cyber', 'amber', 'sakura', //
      'lavanda', 'barro', 'aquario', 'navegacao', 'fliperama',
    ];
    for (final theme in themes) {
      await tester.pumpWidget(app(dial(ClockFace.ring, theme: theme)));
      expect(tester.takeException(), isNull, reason: theme);
    }
  });

  testWidgets('os comuns não agendam quadros', (tester) async {
    for (final face in ClockFace.values.where((face) => !face.moves)) {
      await tester.pumpWidget(app(dial(face)));
      await tester.pumpAndSettle();
      expect(tester.binding.transientCallbackCount, 0, reason: face.name);
    }
  });

  testWidgets('os raros se mexem e param quando não devem animar', (tester) async {
    for (final face in ClockFace.values.where((face) => face.moves)) {
      await tester.pumpWidget(app(dial(face)));
      await tester.pump(const Duration(milliseconds: 100));
      expect(tester.binding.transientCallbackCount, 1, reason: face.name);

      final stopped = [
        app(dial(face), calm: true),
        app(dial(face, still: true)),
        app(TickerMode(enabled: false, child: dial(face))),
      ];
      for (final tree in stopped) {
        await tester.pumpWidget(tree);
        await tester.pumpAndSettle();
        expect(tester.binding.transientCallbackCount, 0, reason: face.name);
      }
    }
  });

  testWidgets('a brisa acaba sozinha e volta com o toque', (tester) async {
    await tester.pumpWidget(app(dial(ClockFace.koi)));
    await tester.pumpAndSettle();
    expect(tester.binding.transientCallbackCount, 0);
    await tester.tap(find.byType(ClockFaceView));
    await tester.pump(const Duration(milliseconds: 100));
    expect(tester.binding.transientCallbackCount, 1);
    await tester.pumpAndSettle();
  });

  testWidgets('grade dos mostradores', (tester) async {
    tester.view
      ..physicalSize = const Size(800, 1100)
      ..devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      app(
        Wrap(
          spacing: Space.s4,
          runSpacing: Space.s3,
          children: [
            for (final face in ClockFace.values)
              Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  SizedBox.square(
                    dimension: 180,
                    child: ClockFaceView(face: face, progress: 0.4, color: vivid, still: true),
                  ),
                  Text(face.name),
                ],
              ),
          ],
        ),
      ),
    );
    await expectLater(find.byType(Wrap), matchesGoldenFile('goldens/relogios.png'));
  });
}
