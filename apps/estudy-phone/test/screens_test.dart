import 'dart:async';

import 'package:estudy_phone/src/app.dart';
import 'package:estudy_phone/src/bridge/api.dart';
import 'package:estudy_phone/src/shared/dates.dart';
import 'package:estudy_phone/src/shared/study.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

const _storage = Failure(kind: FailureKind.storage, message: 'disco cheio');

/// Quarta-feira ao meio-dia; os testes adiantam.
DateTime _now = DateTime(2026, 12, 30, 12);

Future<void> _open(WidgetTester tester, FakeCore core, {String? tab}) async {
  _now = DateTime(2026, 12, 30, 12);
  tester.view
    ..physicalSize = const Size(360, 640)
    ..devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(StudyApp(open: (_) async => core, clock: () => _now));
  await tester.pumpAndSettle();
  if (tab != null) await _goTo(tester, tab);
}

Future<void> _goTo(WidgetTester tester, String tab) async {
  await tester.tap(find.descendant(of: find.byType(NavigationBar), matching: find.text(tab)));
  await tester.pumpAndSettle();
}

Future<void> _pass(WidgetTester tester, Duration time) async {
  _now = _now.add(time);
  await tester.pump(const Duration(seconds: 1));
  await tester.pumpAndSettle();
}

void main() {
  test('a hora vai para o núcleo como está no relógio, sem fuso', () {
    expect(wallSeconds(DateTime(2026, 12, 30, 12)), 1798632000);
  });

  test('os dias são contados pelo calendário', () {
    final today = DateTime(2026, 12, 30);
    expect(relativeDay(-3, today), 'há 3 dias');
    expect(relativeDay(1, today), 'amanhã');
    expect(relativeDay(2, today), 'sexta');
    expect(relativeDay(12, today), '11 de janeiro');
    expect(clockTime(545), '09:05');
  });

  group('Hoje', () {
    testWidgets('mostra o dia e marca o hábito com um toque', (tester) async {
      final core = sampleCore();
      await _open(tester, core);
      expect(find.text('30 de dezembro'), findsOneWidget);
      expect(find.text('quarta-feira · 75 min em foco'), findsOneWidget);
      expect(find.text('08:00 às 09:40'), findsOneWidget);
      expect(find.text('ontem'), findsOneWidget);

      await tester.ensureVisible(find.text('Correr'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Correr'));
      await tester.pumpAndSettle();
      expect(core.calls, contains('markHabit Correr true'));
      expect(core.calls.last, 'today');
    });

    testWidgets('dia vazio diz o que fazer', (tester) async {
      await _open(tester, FakeCore());
      expect(find.text('Nada marcado para hoje.'), findsOneWidget);
      expect(find.text('Crie o primeiro na aba Hábitos.'), findsOneWidget);
    });

    testWidgets('erro de leitura oferece tentar de novo', (tester) async {
      final core = sampleCore()..failure = _storage;
      await _open(tester, core);
      expect(find.text('O eStudy não conseguiu usar os seus dados.'), findsOneWidget);
      expect(find.textContaining('disco'), findsNothing);

      core.failure = null;
      await tester.tap(find.text('Tentar de novo'));
      await tester.pumpAndSettle();
      expect(find.text('Agenda'), findsOneWidget);
    });

    testWidgets('relê quando o app volta ao primeiro plano', (tester) async {
      final core = sampleCore();
      await _open(tester, core);
      core.calls.clear();
      tester.binding
        ..handleAppLifecycleStateChanged(AppLifecycleState.inactive)
        ..handleAppLifecycleStateChanged(AppLifecycleState.resumed);
      await tester.pumpAndSettle();
      expect(core.calls, containsAll(['today', 'focus']));
    });
  });

  group('Tarefas', () {
    testWidgets('cria no dia escolhido e continua no campo', (tester) async {
      final core = FakeCore();
      await _open(tester, core, tab: 'Tarefas');
      expect(find.text('Tudo em dia'), findsOneWidget);

      await tester.tap(find.byType(TextField));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Amanhã'));
      await tester.enterText(find.byType(TextField), 'Lista 4');
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pumpAndSettle();

      expect(core.calls, contains('addTask Lista 4 1'));
      expect(find.text('Próximos dias'), findsOneWidget);
      final field = tester.widget<TextField>(find.byType(TextField));
      expect(field.controller!.text, isEmpty);
      expect(field.focusNode!.hasFocus, isTrue);
    });

    testWidgets('gravação recusada mantém o texto e explica', (tester) async {
      final core = FakeCore();
      await _open(tester, core, tab: 'Tarefas');
      await tester.enterText(find.byType(TextField), 'Lista 4');
      await tester.pump();
      core.failure = const Failure(kind: FailureKind.invalid, message: 'título: longo demais');
      await tester.tap(find.byTooltip('Adicionar'));
      await tester.pumpAndSettle();
      expect(find.text('Título: longo demais'), findsOneWidget);
      expect(find.text('Lista 4'), findsOneWidget);
    });

    testWidgets('concluir tira da lista e dá para desfazer', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Tarefas');
      await tester.tap(find.text('Lista 3 de derivadas'));
      await tester.pumpAndSettle();
      expect(find.text('Lista 3 de derivadas'), findsNothing);
      await tester.tap(find.text('Desfazer'));
      await tester.pumpAndSettle();
      expect(core.calls, contains('setTaskDone Lista 3 de derivadas false'));
    });
  });

  testWidgets('Hábitos cria com a meta escolhida', (tester) async {
    final core = sampleCore();
    await _open(tester, core, tab: 'Hábitos');
    expect(find.text('1 de 3'), findsOneWidget);
    await tester.tap(find.byType(TextField));
    await tester.pumpAndSettle();
    await tester.tap(find.text('3 vezes'));
    await tester.enterText(find.byType(TextField), 'Nadar');
    await tester.tap(find.byTooltip('Adicionar'));
    await tester.pumpAndSettle();
    expect(core.calls, contains('addHabit Nadar 3 3'));
  });

  group('Foco', () {
    testWidgets('começa, conta, pausa e guarda ao terminar', (tester) async {
      final core = FakeCore();
      await _open(tester, core, tab: 'Foco');
      await tester.tap(find.text('50 min'));
      await tester.pumpAndSettle();
      expect(find.text('50:00'), findsOneWidget);
      await tester.tap(find.text('Começar'));
      await tester.pump();
      await _pass(tester, const Duration(seconds: 65));
      expect(core.calls, contains('startFocus 50 null'));
      expect(find.text('48:55'), findsOneWidget);

      await tester.tap(find.text('Pausar'));
      await tester.pumpAndSettle();
      expect(find.text('em pausa'), findsOneWidget);
      await _pass(tester, const Duration(minutes: 5));
      expect(find.text('50:00'), findsOneWidget);

      await tester.tap(find.text('Encerrar e guardar os minutos'));
      await tester.pumpAndSettle();
      expect(find.text('25 min registrados · 5 moedas'), findsOneWidget);
    });

    testWidgets('grava sozinho o bloco que acabou com o app fechado', (tester) async {
      final core = sampleCore()..running = block(0);
      await _open(tester, core);
      expect(core.calls.where((call) => call == 'finishFocus'), hasLength(1));
      // Hoje mostra os minutos novos.
      expect(core.calls.lastIndexOf('today'), greaterThan(core.calls.indexOf('finishFocus')));
    });

    testWidgets('chegar a zero grava uma vez só', (tester) async {
      final core = FakeCore();
      await _open(tester, core, tab: 'Foco');
      await tester.tap(find.text('Começar'));
      await tester.pump();
      core.running = block(0);
      await _pass(tester, const Duration(minutes: 25));
      await _pass(tester, const Duration(seconds: 5));
      expect(core.calls.where((call) => call == 'finishFocus'), hasLength(1));
      expect(find.text('Começar'), findsOneWidget);
    });

    testWidgets('leva a tarefa escolhida', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Foco');
      await tester.tap(find.text('Escolher tarefa'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Prova de Cálculo'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Começar'));
      await tester.pump();
      expect(core.calls, contains('startFocus 25 Prova de Cálculo'));
      await tester.pumpWidget(const SizedBox());
    });
  });

  testWidgets('banco que não abre explica e tenta de novo', (tester) async {
    var tries = 0;
    await tester.pumpWidget(
      StudyApp(open: (_) async => ++tries == 1 ? throw _storage : sampleCore(), clock: () => _now),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Tentar de novo'));
    await tester.pumpAndSettle();
    expect(find.text('Agenda'), findsOneWidget);
  });

  testWidgets('enquanto abre, avisa que está carregando', (tester) async {
    await tester.pumpWidget(StudyApp(open: (_) => Completer<Core>().future, clock: () => _now));
    expect(find.text('Carregando…'), findsOneWidget);
  });

  for (final tab in ['Hoje', 'Tarefas', 'Hábitos', 'Foco']) {
    testWidgets('$tab cumpre toque de 48dp e nomes', (tester) async {
      final semantics = tester.ensureSemantics();
      await _open(tester, sampleCore(), tab: tab);
      await expectLater(tester, meetsGuideline(androidTapTargetGuideline));
      await expectLater(tester, meetsGuideline(labeledTapTargetGuideline));
      semantics.dispose();
    });

    testWidgets('$tab cabe em 320dp com a letra no dobro', (tester) async {
      tester.platformDispatcher.textScaleFactorTestValue = 2;
      addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
      await _open(tester, sampleCore(), tab: tab);
      tester.view.physicalSize = const Size(320, 568);
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    });
  }
}
