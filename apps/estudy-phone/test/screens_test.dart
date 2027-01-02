import 'dart:async';

import 'package:estudy_phone/src/app.dart';
import 'package:estudy_phone/src/bridge/api.dart';
import 'package:estudy_phone/src/bridge/api/shop.dart';
import 'package:estudy_phone/src/shared/dates.dart';
import 'package:estudy_phone/src/shared/journal.dart';
import 'package:estudy_phone/src/shared/study.dart';
import 'package:estudy_phone/src/theme/palettes.dart';
import 'package:estudy_phone/src/theme/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

const _storage = Failure(kind: FailureKind.storage, message: 'disco cheio');

/// Quarta-feira ao meio-dia; os testes adiantam.
DateTime _now = DateTime(2026, 12, 30, 12);

late FakeDevice _device;

Future<void> _open(
  WidgetTester tester,
  FakeCore core, {
  String? tab,
  Map<String, int> numbers = const {},
}) async {
  _now = DateTime(2026, 12, 30, 12);
  _device = FakeDevice()..numbers.addAll(numbers);
  tester.view
    ..physicalSize = const Size(360, 640)
    ..devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(StudyApp(open: (_) async => core, clock: () => _now, device: _device));
  await tester.pumpAndSettle();
  if (tab != null) await _goTo(tester, tab);
}

/// Vai a uma aba ou, se não for uma, à tela que a aba Mais abre.
Future<void> _goTo(WidgetTester tester, String name) async {
  final tab = find.descendant(of: find.byType(NavigationBar), matching: find.text(name));
  if (tab.evaluate().isNotEmpty) {
    await tester.tap(tab);
    await tester.pumpAndSettle();
    return;
  }
  await _goTo(tester, 'Mais');
  await _tap(tester, find.text(name == 'Perfil' ? 'Estudante' : name));
}

Future<void> _tap(WidgetTester tester, Finder target) async {
  if (target.evaluate().isEmpty) {
    final list = find.byType(Scrollable).hitTestable().first;
    await tester.scrollUntilVisible(target, 200, scrollable: list);
  }
  await tester.ensureVisible(target);
  await tester.pumpAndSettle();
  await tester.tap(target);
  await tester.pumpAndSettle();
}

Future<void> _leaveApp(WidgetTester tester) async {
  const away = [AppLifecycleState.inactive, AppLifecycleState.hidden, AppLifecycleState.paused];
  for (final state in [...away, ...away.reversed.skip(1), AppLifecycleState.resumed]) {
    tester.binding.handleAppLifecycleStateChanged(state);
  }
  await tester.pumpAndSettle();
}

Future<void> _write(WidgetTester tester, String text) async {
  await tester.enterText(find.byType(TextField).first, text);
  await tester.testTextInput.receiveAction(TextInputAction.done);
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

  group('Início', () {
    testWidgets('mostra o dia e marca o hábito com um toque', (tester) async {
      final core = sampleCore();
      await _open(tester, core);
      expect(find.text('Boa tarde'), findsOneWidget);
      expect(find.text('30 de dezembro'), findsOneWidget);
      expect(find.text('quarta-feira · 1 h 15 em foco'), findsOneWidget);
      expect(find.bySemanticsLabel('425 moedas'), findsOneWidget);
      expect(find.text('12:30 às 14:10 · em 30 min'), findsOneWidget);
      expect(find.text('ontem'), findsOneWidget);

      // O compromisso da próxima hora é o próximo passo, e não se repete na agenda.
      expect(find.text('Próximo passo'), findsOneWidget);
      expect(find.text('Aula de Cálculo'), findsOneWidget);

      await _tap(tester, find.text('Correr'));
      expect(core.calls, contains('markHabit Correr true'));
      expect(core.calls.last, 'today');
    });

    testWidgets('dia vazio diz o que fazer', (tester) async {
      final core = FakeCore();
      await _open(tester, core);
      expect(find.text('Agenda'), findsNothing);
      expect(find.text('Dia livre'), findsOneWidget);
      expect(find.text('Toque para criar o primeiro.'), findsOneWidget);
      await _write(tester, 'Lista 4 sexta');
      expect(core.calls, contains('addTask Lista 4 sexta 0'));
      expect(find.textContaining('Anotada para'), findsNothing);
    });

    testWidgets('tarefa de outro dia avisa para quando ficou', (tester) async {
      await _open(tester, FakeCore());
      await _write(tester, 'Prova amanhã');
      expect(find.text('Anotada para amanhã.'), findsOneWidget);
    });

    testWidgets('a entrega leva ao foco, a aula não, e o pet recebe carinho', (tester) async {
      final core = sampleCore();
      await _open(tester, core);
      expect(find.text('Focar'), findsNothing);
      const delivery = EventItem(
        id: 'relatorio',
        title: 'Relatório',
        isDeadline: true,
        allDay: true,
        startMinute: 0,
        endMinute: 0,
      );
      core.day = const TodayView(
        events: [delivery],
        overdue: [],
        tasks: [],
        habits: [],
        focusMinutes: 0,
      );
      await _leaveApp(tester);
      await tester.tap(find.bySemanticsLabel('Fazer carinho no pet'));
      await tester.pumpAndSettle();
      expect(core.calls, contains('pet'));
      await _tap(tester, find.text('Focar'));
      expect(find.text('Começar'), findsOneWidget);
    });

    testWidgets('o próximo passo segue o dia', (tester) async {
      final core = sampleCore();
      core.day = TodayView(
        events: const [],
        overdue: core.day.overdue,
        tasks: core.day.tasks,
        habits: core.day.habits,
        focusMinutes: 0,
      );
      await _open(tester, core);
      expect(find.text('ficou para trás'), findsOneWidget);
      await _tap(tester, find.text('Focar'));
      expect(find.text(core.day.overdue.first.title), findsOneWidget);
      expect(find.text('Começar'), findsOneWidget);
      await _tap(tester, find.text('Começar'));
      await _goTo(tester, 'Início');
      expect(find.text('Você está em um bloco'), findsOneWidget);
      await tester.pumpWidget(const SizedBox());
    });

    testWidgets('sem compromisso nem tarefa, sugere o hábito, e o Jardim abre daqui', (
      tester,
    ) async {
      final core = sampleCore();
      core.day = TodayView(
        events: const [],
        overdue: const [],
        tasks: const [],
        habits: core.day.habits,
        focusMinutes: 0,
      );
      await _open(tester, core);
      await _tap(tester, find.text('Marcar'));
      expect(core.calls.any((call) => call.startsWith('markHabit')), isTrue);
      await _tap(tester, find.text('Jardim'));
      expect(find.text('38 plantas · 20 h 40 em foco · 4 dias seguidos'), findsOneWidget);
    });

    testWidgets('erro de leitura oferece tentar de novo', (tester) async {
      final core = sampleCore()..failure = _storage;
      await _open(tester, core);
      expect(find.text('O eStudy não conseguiu usar os seus dados.'), findsOneWidget);
      expect(find.textContaining('disco'), findsNothing);

      core.failure = null;
      await tester.tap(find.text('Tentar de novo'));
      await tester.pumpAndSettle();
      expect(find.text('Próximo passo'), findsOneWidget);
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
      await tester.tap(find.text('50 / 10'));
      await tester.pumpAndSettle();
      expect(find.text('50:00'), findsOneWidget);
      await tester.tap(find.text('Começar'));
      await tester.pump();
      await _pass(tester, const Duration(seconds: 65));
      expect(core.calls, contains('startFocus 50 null'));
      expect(_device.calls.last, 'countDown Em foco 12:50');
      expect(find.text('48:55'), findsOneWidget);

      await tester.tap(find.text('Pausar'));
      await tester.pumpAndSettle();
      expect(find.text('em pausa'), findsOneWidget);
      expect(_device.calls.last, 'stopCountDown');
      await _pass(tester, const Duration(minutes: 5));
      expect(find.text('50:00'), findsOneWidget);

      await tester.tap(find.text('Encerrar e guardar os minutos'));
      await tester.pumpAndSettle();
      expect(find.text('25 min registrados · 5 moedas'), findsOneWidget);

      await _tap(tester, find.text('Pausa de 10 min'));
      expect(find.text('10:00'), findsOneWidget);
      expect(_device.calls.last, startsWith('countDown Pausa'));
      await _pass(tester, const Duration(minutes: 10));
      expect(find.text('Começar'), findsOneWidget);
    });

    testWidgets('a pausa continua depois de fechar o app', (tester) async {
      final core = FakeCore();
      await _open(tester, core, tab: 'Foco');
      await _tap(tester, find.text('Começar'));
      await _tap(tester, find.text('Pausar'));
      await _tap(tester, find.text('Encerrar e guardar os minutos'));
      await _tap(tester, find.text('Pausa de 5 min'));
      final kept = {..._device.numbers};
      await tester.pumpWidget(const SizedBox());
      await _open(tester, core, numbers: kept, tab: 'Foco');
      expect(find.text('05:00'), findsOneWidget);
      expect(_device.calls.last, startsWith('countDown Pausa'));
    });

    testWidgets('diz quando o bloco foi curto demais e quando não vai tocar', (tester) async {
      final core = FakeCore()..result = null;
      await _open(tester, core, tab: 'Foco');
      _device.allowed = false;
      await _tap(tester, find.text('Começar'));
      expect(find.textContaining('o fim não vai tocar'), findsOneWidget);
      await _tap(tester, find.text('Pausar'));
      await _tap(tester, find.text('Encerrar e guardar os minutos'));
      expect(find.textContaining('nada foi registrado'), findsOneWidget);
    });

    testWidgets('grava sozinho o bloco que acabou com o app fechado', (tester) async {
      final core = sampleCore()..running = block(0);
      await _open(tester, core);
      expect(core.calls.where((call) => call == 'finishFocus'), hasLength(1));
      // A Início mostra os minutos novos.
      expect(core.calls.lastIndexOf('today'), greaterThan(core.calls.indexOf('finishFocus')));
    });

    testWidgets('o bloco que terminou com o app fechado oferece a pausa dele', (tester) async {
      final core = FakeCore()..running = block(0, planned: 15);
      await _open(tester, core, tab: 'Foco', numbers: {'rest_plan': 2});
      expect(find.text('Pausa de 3 min'), findsOneWidget);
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
      expect(find.text('Bloco concluído'), findsOneWidget);
      await _tap(tester, find.text('Fechar'));
      expect(find.text('Começar'), findsOneWidget);
    });

    testWidgets('leva a tarefa escolhida', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Foco');
      await tester.tap(find.text('Escolher tarefa ou matéria'));
      await tester.pumpAndSettle();
      await _tap(tester, find.text('Prova de Cálculo'));
      await tester.tap(find.text('Começar'));
      await tester.pump();
      expect(core.calls, contains('startFocus 25 Prova de Cálculo'));
      await tester.pumpWidget(const SizedBox());
    });
  });

  group('Estudos', () {
    testWidgets('mostra a resposta, guarda quanto lembrou e passa adiante', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Estudos');
      expect(find.textContaining('variação média'), findsNothing);
      await _tap(tester, find.text('Mostrar resposta'));
      expect(find.textContaining('variação média'), findsOneWidget);
      expect(find.text('5 dias'), findsOneWidget);
      await _tap(tester, find.text('Bom'));
      expect(core.calls, contains('rateCard valor-medio good'));
      expect(find.text('Mostrar resposta'), findsNothing);

      await _tap(tester, find.text('Integrais por partes'));
      await _tap(tester, find.text('Difícil'));
      expect(core.calls, contains('rateReview integrais hard'));
    });

    testWidgets('sem resposta vira assunto para rever', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Estudos');
      await _tap(tester, find.byTooltip('Novo cartão'));
      await _tap(tester, find.text('História').last);
      await tester.enterText(find.byType(TextField).first, 'Era Vargas');
      await _tap(tester, find.text('Guardar'));
      expect(core.calls, contains('addReview História Era Vargas 1'));
    });

    testWidgets('a matéria vai para o relógio', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Estudos');
      await _tap(tester, find.text('Matérias'));
      await _tap(tester, find.byTooltip('Focar em História'));
      expect(find.text('História'), findsOneWidget);
      await tester.tap(find.text('Começar'));
      await tester.pump();
      expect(core.calls, contains('startFocus 25 historia'));
      await tester.pumpWidget(const SizedBox());
    });
  });

  group('Som do foco', () {
    testWidgets('toca com o bloco, cala na pausa e volta com ele', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Foco');
      expect(_device.calls.where((call) => call.contains('Sound')), isEmpty);
      await _tap(tester, find.text('Sem som'));
      await _tap(tester, find.text('Chuva'));
      expect(core.calls, contains('chooseSound rain 60'));
      expect(_device.calls.last, 'playSound /rain.pcm 60');
      await tester.tapAt(const Offset(10, 10));
      await tester.pumpAndSettle();
      // Sem bloco correndo, o som era só para ouvir.
      expect(_device.calls.last, 'stopSound');

      _device.calls.clear();
      await tester.tap(find.text('Começar'));
      await tester.pump();
      await tester.pump();
      expect(_device.calls, contains('playSound /rain.pcm 60'));
      await tester.tap(find.text('Pausar'));
      await tester.pump();
      await tester.pump();
      expect(_device.calls.last, 'stopSound');
      await tester.pumpWidget(const SizedBox());
    });
  });

  group('Mais', () {
    testWidgets('jardim troca a semente do próximo bloco', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Jardim');
      expect(find.text('38 plantas · 20 h 40 em foco · 4 dias seguidos'), findsOneWidget);
      expect(find.text('8 de 10'), findsOneWidget);
      await _tap(tester, find.text('Girassol'));
      await _tap(tester, find.text('Plantar no próximo bloco'));
      expect(core.calls, contains('chooseSeed girassol'));
    });

    testWidgets('o herbário separa por raridade e diz como liberar o que falta', (tester) async {
      await _open(tester, sampleCore(), tab: 'Jardim');
      expect(find.text('20 de 100', skipOffstage: false), findsOneWidget);
      await _tap(tester, find.text('Árvore boreal'));
      expect(find.text('Árvore, lendária'), findsOneWidget);
      expect(find.text('Para liberar: 100 horas de foco'), findsOneWidget);
      expect(find.text('20 de 100'), findsNWidgets(2));
      expect(find.text('Plantar no próximo bloco'), findsNothing);
      await tester.tapAt(const Offset(10, 10));
      await tester.pumpAndSettle();
      double top(String name) => tester.getTopLeft(find.text(name, skipOffstage: false)).dy;
      expect(top('Comuns'), lessThan(top('Raras')));
      expect(top('Raras'), lessThan(top('Lendárias')));
    });

    testWidgets('agenda cria por frase, apaga na hora e desfaz', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Agenda');
      expect(find.text('Sexta, 1 de janeiro'), findsOneWidget);
      await _write(tester, 'Dentista sexta 15h');
      expect(core.calls, contains('addEvent Dentista sexta 15h'));
      await _tap(tester, find.byTooltip('Apagar Aula de Cálculo'));
      expect(core.calls, contains('deleteEvent aula'));
      expect(find.text('Aula de Cálculo foi apagado.'), findsOneWidget);
      await _tap(tester, find.text('Desfazer'));
      expect(core.calls, contains('undoDelete'));
    });

    testWidgets('um lançamento apagado por engano também volta', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Finanças');
      await _tap(tester, find.byTooltip('Apagar Padaria'));
      expect(core.calls, contains('deleteMoney padaria'));
      await _tap(tester, find.text('Desfazer'));
      expect(core.calls, contains('undoDelete'));
    });

    testWidgets('a loja faz o check-in, compra o que cabe e recusa o que não cabe', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Loja');
      await _tap(tester, find.text('Fazer'));
      expect(core.calls, contains('checkIn'));
      expect(find.text('Entraram 5 moedas.'), findsOneWidget);
      await _tap(tester, find.text('Noite boreal'));
      expect(find.text('Só aparece no computador: Ébano.'), findsOneWidget);
      final button = tester.widget<FilledButton>(
        find.ancestor(of: find.text('Faltam 2060 moedas'), matching: find.byType(FilledButton)),
      );
      expect(button.onPressed, isNull);
      await tester.tapAt(const Offset(10, 10));
      await tester.pumpAndSettle();
      await _tap(tester, find.text('Temas'));
      expect(find.text('Noite boreal'), findsNothing);
      expect(find.text('2 de 3'), findsOneWidget);
      await _tap(tester, find.text('Lavanda'));
      await _tap(tester, find.text('Comprar por 200 moedas'));
      expect(core.calls, contains('buy tema_lavanda'));
      expect(find.text('Comprar por 200 moedas'), findsNothing);
    });

    testWidgets('quem escondeu a loja no computador não a vê aqui', (tester) async {
      final core = sampleCore()
        ..appearance = const LookView(theme: 'sakura', clock: 'koi', shopHidden: true);
      await _open(tester, core, tab: 'Mais');
      expect(find.text('Jardim'), findsOneWidget);
      expect(find.text('Loja'), findsNothing);
      final colors = StudyColors.of(tester.element(find.text('Jardim')));
      expect(colors.accent, palettes['sakura']!.$1.accent);
    });

    testWidgets('o perfil troca o nome da pessoa', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Perfil');
      expect(find.text('com Mochi'), findsOneWidget);
      expect(find.text('20 h 40'), findsOneWidget);
      await _tap(tester, find.byTooltip('Trocar o nome'));
      await _write(tester, 'Ana');
      expect(core.calls, contains('rename Ana'));
      expect(find.text('Seu nome'), findsNothing);
    });

    testWidgets('o perfil conta o que falta e usa um item ganho', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Perfil');
      expect(find.text('2 de 6 medalhas'), findsOneWidget);
      await _tap(tester, find.text('Cem horas'));
      expect(find.text('34 de 100'), findsOneWidget);
      await tester.tapAt(const Offset(10, 10));
      await tester.pumpAndSettle();
      await _tap(tester, find.text('Usar'));
      expect(core.calls, contains('togglePrize lanterna'));
    });

    testWidgets('uma medalha nova é avisada em qualquer tela', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Tarefas');
      core.fresh = ['Primeira tarefa'];
      await _write(tester, 'Lista 4');
      expect(find.text('Medalha nova: Primeira tarefa'), findsOneWidget);
      await _tap(tester, find.text('Ver'));
      expect(find.text('com Mochi'), findsOneWidget);
    });

    testWidgets('o registro sai com o nome das telas e sem o texto de ninguém', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Nuvem e cópias');
      await _tap(tester, find.text('Registro do app'));
      expect(_device.calls, contains('saveOutside /registro.txt estudy-registro.txt'));
      expect(core.journal, ['tela Mais', 'tela Nuvem e cópias']);
      Journal.failure(StateError('segredo'), StackTrace.current);
      expect(core.journal.last, 'falha StateError');
    });

    testWidgets('leitura guarda a página', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Leitura');
      await _tap(tester, find.text('Dom Casmurro'));
      await tester.enterText(find.byType(TextField), '130');
      await _tap(tester, find.text('Guardar'));
      expect(core.calls, contains('stopAt dom 130'));
    });

    testWidgets('finanças lança por frase', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Finanças');
      expect(find.text(r'R$ 1.056,50'), findsOneWidget);
      await _write(tester, 'mercado 35,50');
      expect(core.calls, contains('addMoney mercado 35,50'));
    });

    testWidgets('voltar da anotação guarda, com as etiquetas', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Anotações');
      await _tap(tester, find.text('Limites laterais'));
      await tester.enterText(find.byType(TextField).last, 'Outro texto');
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(core.calls, contains('saveNote limites Limites laterais|Outro texto|cálculo'));
      expect(find.text('Ideias para a feira'), findsOneWidget);
    });

    testWidgets('sair do app no meio guarda a anotação, uma vez', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Anotações');
      await _tap(tester, find.byTooltip('Nova anotação'));
      await tester.enterText(find.byType(TextField).last, 'Resumo');
      await _leaveApp(tester);
      expect(core.calls, contains('saveNote null Resumo|Resumo|'));
      await tester.enterText(find.byType(TextField).last, 'Resumo inteiro');
      await _tap(tester, find.byTooltip('Guardar e voltar'));
      expect(core.calls, contains('saveNote nova Resumo inteiro|Resumo inteiro|'));
    });

    testWidgets('anotação que não gravou continua aberta', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Anotações');
      await _tap(tester, find.byTooltip('Nova anotação'));
      await tester.enterText(find.byType(TextField).last, 'Só o texto');
      core.failure = _storage;
      await _tap(tester, find.byTooltip('Guardar e voltar'));
      expect(find.text('Só o texto'), findsOneWidget);
      core.failure = null;
      await _tap(tester, find.byTooltip('Guardar e voltar'));
      expect(core.calls, contains('saveNote null Só o texto|Só o texto|'));
    });

    testWidgets('cópias saem, entram e voltam', (tester) async {
      final core = sampleCore();
      await _open(tester, core, tab: 'Nuvem e cópias');
      await _tap(tester, find.text('Guardar fora do celular'));
      expect(_device.calls, contains('saveOutside /copia.db estudy-2026-12-30.db'));
      _device.picked = '/escolhida.db';
      await _tap(tester, find.text('Trazer uma cópia'));
      await _tap(tester, find.widgetWithText(FilledButton, 'Restaurar'));
      expect(core.calls, contains('restore /escolhida.db'));
    });
  });

  testWidgets('voltar em outra aba leva à Início', (tester) async {
    await _open(tester, sampleCore(), tab: 'Tarefas');
    await tester.binding.handlePopRoute();
    await tester.pumpAndSettle();
    expect(find.text('Boa tarde'), findsOneWidget);
  });

  testWidgets('na virada do dia a tela passa para o dia novo', (tester) async {
    final core = sampleCore();
    await _open(tester, core);
    _now = DateTime(2026, 12, 30, 23, 59, 50);
    await _leaveApp(tester);
    core.calls.clear();
    _now = DateTime(2026, 12, 31);
    await tester.pump(const Duration(seconds: 10));
    expect(core.calls, contains('today'));
  });

  testWidgets('aba escondida espera para reler', (tester) async {
    final core = sampleCore();
    await _open(tester, core, tab: 'Tarefas');
    core.calls.clear();
    await _tap(tester, find.text('Lista 3 de derivadas'));
    expect(core.calls, isNot(contains('today')));
    await _goTo(tester, 'Início');
    expect(core.calls.last, 'today');
  });

  testWidgets('banco que não abre explica e tenta de novo', (tester) async {
    var tries = 0;
    await tester.pumpWidget(
      StudyApp(
        open: (_) async => ++tries == 1 ? throw _storage : sampleCore(),
        clock: () => _now,
        device: FakeDevice(),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Tentar de novo'));
    await tester.pumpAndSettle();
    expect(find.text('Próximo passo'), findsOneWidget);
  });

  testWidgets('enquanto abre, avisa que está carregando', (tester) async {
    await tester.pumpWidget(StudyApp(open: (_) => Completer<Core>().future, clock: () => _now));
    expect(find.text('Carregando…'), findsOneWidget);
  });

  const screens = [
    ...['Início', 'Tarefas', 'Foco', 'Estudos', 'Mais'],
    ...[
      'Perfil',
      'Jardim',
      'Loja',
      'Agenda',
      'Leitura',
      'Finanças',
      'Anotações',
      'Hábitos',
      'Nuvem e cópias',
    ],
  ];
  for (final tab in screens) {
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
      await _open(tester, sampleCore());
      tester.view.physicalSize = const Size(320, 568);
      await tester.pumpAndSettle();
      await _goTo(tester, tab);
      expect(tester.takeException(), isNull);
    });
  }
}
