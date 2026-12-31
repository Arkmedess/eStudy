import 'dart:io';

import 'package:estudy_phone/src/bridge/api.dart';
import 'package:estudy_phone/src/bridge/frb_generated.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart' show ExternalLibrary;
import 'package:flutter_test/flutter_test.dart';

/// O Dart falando com o núcleo de verdade, compilado para o computador:
///   cargo build -p estudy-bridge
void main() {
  const now = 1798632000;
  final library = File('../../target/debug/libestudy_bridge.so').absolute;
  final missing = library.existsSync() ? null : 'compile antes: cargo build -p estudy-bridge';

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
    again.dispose();
  }, skip: missing);
}
