import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'bridge/api.dart';
import 'features/focus/focus_controller.dart';
import 'features/focus/focus_screen.dart';
import 'features/habits/habits_screen.dart';
import 'features/tasks/tasks_screen.dart';
import 'features/today/today_screen.dart';
import 'shared/loaded.dart';
import 'shared/pt_localizations.dart';
import 'shared/study.dart';
import 'theme/app_theme.dart';
import 'theme/icons.dart';
import 'theme/tokens.dart';

/// Abre o núcleo e mostra o app; se o banco não abrir, explica e deixa tentar de novo.
class StudyApp extends StatefulWidget {
  const StudyApp({required this.open, this.clock = DateTime.now, super.key});

  final Future<Core> Function(int now) open;
  final Clock clock;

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
        _study = Study(core, clock: widget.clock);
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
    systemNavigationBarColor: StudyColors.of(context).panel,
    systemNavigationBarIconBrightness: light ? Brightness.dark : Brightness.light,
  );
}

/// As quatro telas e a barra de baixo.
class Shell extends StatefulWidget {
  const Shell({required this.study, this.initialTab = 0, super.key});

  final Study study;
  final int initialTab;

  @override
  State<Shell> createState() => _ShellState();
}

class _ShellState extends State<Shell> with WidgetsBindingObserver {
  late int _tab = widget.initialTab;
  late final _focus = FocusController(widget.study);

  static const _tabs = [
    (Glyph.sun, 'Hoje'),
    (Glyph.tasks, 'Tarefas'),
    (Glyph.habits, 'Hábitos'),
    (Glyph.timer, 'Foco'),
  ];

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    // Cria já: um bloco que terminou com o app fechado precisa ser gravado em qualquer aba.
    _focus;
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    // Pode ter virado o dia enquanto o app estava atrás.
    if (state == AppLifecycleState.resumed) widget.study.refresh();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _focus.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    body: SafeArea(
      bottom: false,
      child: switch (_tab) {
        0 => TodayScreen(study: widget.study),
        1 => TasksScreen(study: widget.study),
        2 => HabitsScreen(study: widget.study),
        _ => FocusScreen(study: widget.study, controller: _focus),
      },
    ),
    bottomNavigationBar: NavigationBar(
      selectedIndex: _tab,
      onDestinationSelected: (tab) => setState(() => _tab = tab),
      destinations: [
        for (final (glyph, label) in _tabs)
          NavigationDestination(icon: StudyIcon(glyph), label: label, tooltip: ''),
      ],
    ),
  );
}
