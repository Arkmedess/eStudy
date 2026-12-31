import 'dart:io';

import 'package:estudy_phone/src/bridge/api.dart';
import 'package:estudy_phone/src/bridge/api/garden.dart';
import 'package:estudy_phone/src/bridge/frb_generated.dart';
import 'package:estudy_phone/src/shared/art.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart' show ExternalLibrary;
import 'package:flutter_test/flutter_test.dart';

/// O Dart falando com o núcleo de verdade, compilado para o computador:
///   cargo build -p estudy-bridge
void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  const now = 1798632000;
  final library = File('../../target/debug/libestudy_bridge.so').absolute;
  // No CI a falta dela é falha, não teste pulado.
  final mayMiss = !Platform.environment.containsKey('CI');
  final missing = library.existsSync() || !mayMiss
      ? null
      : 'compile antes: cargo build -p estudy-bridge';

  test('grava, relê e devolve erros tipados', () async {
    await RustLib.init(externalLibrary: ExternalLibrary.open(library.path));
    final root = await Directory.systemTemp.createTemp('estudy_phone');
    addTearDown(() => root.delete(recursive: true));

    final core = await Core.open(root: root.path, now: now);
    await core.addTask(title: 'Revisão de equações', inDays: 0, now: now);
    await core.addHabit(title: 'Correr', weeklyGoal: 3, colorIndex: 1, now: now);
    await core.startFocus(minutes: 25, now: now);
    core.dispose();

    final again = await Core.open(root: root.path, now: now + 1500);
    expect((await again.focus(now: now + 1500))!.remainingSeconds, 0);
    expect(await again.finishFocus(now: now + 1500), const FocusResult(minutes: 25, coins: 5));
    final day = await again.today(now: now + 1500);
    expect(day.tasks.single.title, 'Revisão de equações');
    expect(day.habits.single.days, hasLength(7));
    expect(day.focusMinutes, 25);
    await expectLater(
      again.addTask(title: ' ', now: now),
      throwsA(isA<Failure>().having((e) => e.kind, 'kind', FailureKind.invalid)),
    );
    // As cenas do núcleo de verdade precisam caber no que o Flutter sabe desenhar.
    final bed = await again.garden(width: 328, height: 243, dark: false, now: now + 1500);
    final pet = await again.pet(mood: PetMood.sit, seconds: 0);
    for (final svg in [
      bed.scene,
      pet!.svg,
      await again.plant(minutes: 25, dark: true, now: now),
      await again.landscape(width: 328, height: 148, dark: true) ?? '',
      (await again.petWearing(items: ['cometa'], mood: PetMood.sit, seconds: 0)).svg,
      await again.backdrop(item: 'fundo_aurora', width: 328, height: 104, dark: true) ?? '',
      await again.prizeArt(key: 'lanterna'),
    ]) {
      final info = await drawing(svg);
      expect(info.size.isEmpty, isFalse);
      info.picture.dispose();
    }
    again.dispose();
  }, skip: missing);
}
