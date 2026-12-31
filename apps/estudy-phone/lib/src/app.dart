import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'bridge/api.dart';
import 'features/agenda/agenda_screen.dart';
import 'features/cloud/cloud_controller.dart';
import 'features/cloud/cloud_screen.dart';
import 'features/focus/focus_controller.dart';
import 'features/focus/focus_screen.dart';
import 'features/garden/garden_screen.dart';
import 'features/habits/habits_screen.dart';
import 'features/money/money_screen.dart';
import 'features/more/more_screen.dart';
import 'features/notes/notes_screen.dart';
import 'features/shelf/shelf_screen.dart';
import 'features/studies/studies_screen.dart';
import 'features/tasks/tasks_screen.dart';
import 'features/today/today_screen.dart';
import 'shared/device.dart';
import 'shared/focus_target.dart';
import 'shared/loaded.dart';
import 'shared/panel.dart';
import 'shared/pt_localizations.dart';
import 'shared/study.dart';
import 'theme/app_theme.dart';
import 'theme/icons.dart';

/// Abre o núcleo e mostra o app; se o banco não abrir, explica e deixa tentar de novo.
class StudyApp extends StatefulWidget {
  const StudyApp({
    required this.open,
    this.clock = DateTime.now,
    this.device = const Device(),
    super.key,
  });

  final Future<Core> Function(int now) open;
  final Clock clock;
  final Device device;

  @override
  State<StudyApp> createState() => _StudyAppState();
}

class _StudyAppState extends State<StudyApp> {
  Study? _study;
  Object? _error;

  @override
  void initState() {
    super.initState();
    unawaited(_open());
  }

  @override
  void dispose() {
    _study?.dispose();
    super.dispose();
  }

  Future<void> _open() async {
    try {
      final core = await widget.open(wallSeconds(widget.clock()));
      if (!mounted) return core.dispose();
      setState(() {
        _study = Study(core, clock: widget.clock, device: widget.device);
        _error = null;
      });
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'eStudy',
    debugShowCheckedModeBanner: false,
    theme: studyTheme(Brightness.light),
    darkTheme: studyTheme(Brightness.dark),
    locale: const Locale('pt', 'BR'),
    supportedLocales: const [Locale('pt', 'BR')],
    localizationsDelegates: PtLocalizations.delegates,
    builder: (context, child) => AnnotatedRegion(value: _systemBars(context), child: child!),
    home: switch ((_study, _error)) {
      (final study?, _) => Shell(study: study),
      (null, final error?) => Scaffold(
        body: ProblemMessage(error: error, onRetry: _open),
      ),
      _ => const Scaffold(body: LoadingMessage()),
    },
  );
}

/// Sem barra no topo, ninguém diria ao Android a cor dos ícones de hora e bateria.
SystemUiOverlayStyle _systemBars(BuildContext context) {
  final light = Theme.of(context).brightness == Brightness.light;
  final style = light ? SystemUiOverlayStyle.dark : SystemUiOverlayStyle.light;
  return style.copyWith(
    statusBarColor: Colors.transparent,
    systemNavigationBarColor: Colors.transparent,
    systemNavigationBarContrastEnforced: false,
    systemNavigationBarIconBrightness: light ? Brightness.dark : Brightness.light,
  );
}

/// As cinco abas e o que vive enquanto o app está aberto.
class Shell extends StatefulWidget {
  const Shell({required this.study, super.key});

  final Study study;

  @override
  State<Shell> createState() => _ShellState();
}

class _ShellState extends State<Shell> with WidgetsBindingObserver {
  static const _focusTab = 2;

  static const _tabs = [
    (Glyph.sun, 'Hoje'),
    (Glyph.tasks, 'Tarefas'),
    (Glyph.timer, 'Foco'),
    (Glyph.study, 'Estudos'),
    (Glyph.more, 'Mais'),
  ];

  int _tab = 0;

  /// Abas já abertas: ficam montadas, e voltar a elas não recarrega nem perde a rolagem.
  final _opened = {0};

  late final FocusController _focus;
  late final CloudController _cloud;

  Study get _study => widget.study;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    // Já aqui: um bloco que terminou com o app fechado precisa ser gravado em qualquer aba.
    _focus = FocusController(_study);
    _cloud = CloudController(_study);
    _waitMidnight();
  }

  Timer? _midnight;

  /// Com o app aberto na virada, a tela Hoje passa para o dia novo.
  void _waitMidnight() {
    final now = _study.clock();
    _midnight?.cancel();
    _midnight = Timer(DateTime(now.year, now.month, now.day + 1).difference(now), () {
      _study.refresh();
      _waitMidnight();
    });
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    // Pode ter virado o dia enquanto o app estava atrás.
    if (state == AppLifecycleState.resumed) {
      _study.refresh();
      _waitMidnight();
    }
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _midnight?.cancel();
    _focus.dispose();
    _cloud.dispose();
    super.dispose();
  }

  void _show(int tab) => setState(() {
    _tab = tab;
    _opened.add(tab);
  });

  /// Leva um alvo para a aba Foco; com um bloco correndo, só mostra o relógio.
  void _focusOn(FocusTarget? target) {
    if (_focus.block == null) _focus.aim(target);
    _show(_focusTab);
  }

  Widget _screen(int tab) => switch (tab) {
    0 => TodayScreen(
      study: _study,
      onFocus: _focusOn,
      onHabits: () => openPage(context, HabitsScreen(study: _study)),
      onAgenda: () => openPage(context, AgendaScreen(study: _study)),
    ),
    1 => TasksScreen(study: _study),
    _focusTab => FocusScreen(study: _study, controller: _focus),
    3 => StudiesScreen(study: _study, onFocus: _focusOn),
    _ => _more(),
  };

  Widget _more() => MoreScreen(
    tiles: [
      MoreEntry('Jardim', 'cresce com o foco', Glyph.garden, 0, (_) => GardenScreen(study: _study)),
      MoreEntry(
        'Agenda',
        'próximos 30 dias',
        Glyph.calendar,
        2,
        (_) => AgendaScreen(study: _study),
      ),
      MoreEntry('Leitura', 'onde você parou', Glyph.book, 3, (_) => ShelfScreen(study: _study)),
      MoreEntry('Finanças', 'o mês em dinheiro', Glyph.money, 5, (_) => MoneyScreen(study: _study)),
      MoreEntry(
        'Anotações',
        'ideias e resumos',
        Glyph.pencil,
        4,
        (_) => NotesScreen(study: _study),
      ),
      MoreEntry('Hábitos', 'a semana inteira', Glyph.habits, 1, (_) => HabitsScreen(study: _study)),
    ],
    rows: [
      MoreEntry(
        'Nuvem e cópias',
        'computador, Drive e cópias',
        Glyph.cloud,
        2,
        (_) => CloudScreen(study: _study, controller: _cloud),
      ),
    ],
  );

  @override
  Widget build(BuildContext context) => PopScope(
    // Voltar em outra aba leva a Hoje, e só dali sai do app.
    canPop: _tab == 0,
    onPopInvokedWithResult: (popped, _) {
      if (!popped) _show(0);
    },
    child: Scaffold(
      body: SafeArea(
        bottom: false,
        child: IndexedStack(
          index: _tab,
          sizing: StackFit.expand,
          children: [
            for (var tab = 0; tab < _tabs.length; tab++)
              // Aba escondida não anima nem lê o banco.
              TickerMode(
                enabled: tab == _tab,
                child: _opened.contains(tab) ? _screen(tab) : const SizedBox(),
              ),
          ],
        ),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: _show,
        destinations: [
          for (final (glyph, label) in _tabs)
            NavigationDestination(icon: StudyIcon(glyph), label: label, tooltip: ''),
        ],
      ),
    ),
  );
}
