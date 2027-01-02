import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../bridge/api/garden.dart';
import '../../shared/art.dart';
import '../../shared/dates.dart';
import '../../shared/focus_target.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'home_habits.dart';
import 'home_hero.dart';
import 'next_step.dart';

/// O começo do app, na ordem da Início do computador: a paisagem com o pet, o próximo passo,
/// os hábitos, as tarefas, a agenda e, lado a lado, o foco e o Jardim.
class HomeScreen extends StatelessWidget {
  const HomeScreen({
    required this.study,
    required this.onFocus,
    required this.onHabits,
    required this.onAgenda,
    required this.onGarden,
    required this.focusing,
    super.key,
  });

  final Study study;

  /// Leva à aba Foco, já com o alvo.
  final ValueChanged<FocusTarget?> onFocus;
  final VoidCallback onHabits;
  final VoidCallback onAgenda;
  final VoidCallback onGarden;

  /// Há um bloco aberto na aba Foco.
  final bool focusing;

  /// Altura do Jardim em miniatura.
  static const _plot = 84.0;

  @override
  Widget build(BuildContext context) {
    final screen = MediaQuery.sizeOf(context);
    // Em tela curta a paisagem cede lugar às tarefas.
    final least = screen.height < 700 ? 116.0 : 148.0;
    // Com letra grande a saudação precisa de mais altura que o desenho.
    final height = MediaQuery.textScalerOf(context).scale(least).clamp(least, 250.0);
    final size = Size(screen.width - Space.s4 * 2, height);
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Loaded(
      study: study,
      load: () async => (
        await study.core.landscape(width: size.width, height: size.height, dark: dark),
        await study.core.garden(width: _plot * 2, height: _plot, dark: dark, now: study.now),
        await study.core.today(now: study.now),
      ),
      builder: (context, data) {
        final (scene, garden, day) = data;
        final step = NextStep.of(day, minute: _minute, focusing: focusing);
        return ListView(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s3, Space.s4, Space.s6),
          children: [
            HomeHero(
              study: study,
              scene: scene,
              size: size,
              coins: day.coins,
              subtitle: _subtitle(day),
            ),
            NextStepCard(
              step: step,
              onFocus: onFocus,
              onAgenda: onAgenda,
              onHabit: (habit) => _mark(context, habit, done: true),
            ),
            _habits(context, day.habits),
            _tasks(context, day),
            ..._agenda(context, day.events, step),
            TileGrid(
              least: 140,
              most: 2,
              children: [_focus(context, day, garden), _garden(context, garden)],
            ),
          ],
        );
      },
    );
  }

  String _subtitle(TodayView day) {
    final focus = day.focusMinutes == 0 ? '' : ' · ${duration(day.focusMinutes)} em foco';
    return '${weekday(study.clock())}$focus';
  }

  int get _minute => study.clock().hour * 60 + study.clock().minute;

  /// O resto do dia; o que já está no próximo passo não aparece duas vezes.
  List<Widget> _agenda(BuildContext context, List<EventItem> events, NextStep step) {
    final minute = _minute;
    final ahead = [
      for (final event in events)
        if (event.id != step.event?.id && (event.allDay || event.endMinute > minute)) event,
    ];
    if (ahead.isEmpty) return const [];
    final c = StudyColors.of(context);
    return [
      Panel(
        title: 'Agenda',
        onOpen: onAgenda,
        children: [
          for (final event in ahead)
            ItemRow(
              title: event.title,
              detail: eventTime(event, minute),
              leading: IconBadge(
                event.isDeadline ? Glyph.tasks : Glyph.calendar,
                tone: c.category(2),
              ),
              // Aula não é alvo de foco: o relógio não teria o que contar nela.
              trailing: event.isDeadline
                  ? FilledButton.tonal(
                      onPressed: () => onFocus(FocusTarget.task(event.id, event.title)),
                      child: const Text('Focar'),
                    )
                  : null,
            ),
        ],
      ),
    ];
  }

  Widget _focus(BuildContext context, TodayView day, GardenPage garden) => _Glance(
    title: 'Foco',
    detail: day.focusMinutes == 0 ? 'nada hoje ainda' : '${duration(day.focusMinutes)} hoje',
    onTap: () => onFocus(null),
    child: WeekBars(minutes: garden.week, today: garden.todayIndex),
  );

  Widget _garden(BuildContext context, GardenPage garden) => _Glance(
    title: 'Jardim',
    detail: switch (garden.weekPlants) {
      0 => 'nada plantado na semana',
      1 => '1 planta na semana',
      final plants => '$plants plantas na semana',
    },
    onTap: onGarden,
    child: SizedBox(
      height: _plot,
      child: LayoutBuilder(
        builder: (context, box) =>
            Art(garden.scene, size: Size(box.maxWidth, _plot), fit: BoxFit.cover),
      ),
    ),
  );

  Future<void> _mark(BuildContext context, HabitItem habit, {required bool done}) => attempt(
    context,
    () => study.change((core, now) => core.markHabit(id: habit.id, done: done, now: now)),
  );

  Widget _tasks(BuildContext context, TodayView day) {
    final done = day.tasks.where((task) => task.done).length;
    return Panel(
      title: 'Para hoje',
      trailing: _progress(done, day.tasks.length),
      children: [
        for (final task in day.overdue)
          _task(context, task, detail: relativeDay(task.daysFromToday ?? 0, study.clock())),
        for (final task in day.tasks) _task(context, task),
        Padding(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s2, Space.s4, 0),
          child: QuickAdd(
            hint: 'Lista 4 sexta',
            label: 'Nova tarefa',
            onSubmit: (title) => _add(context, title),
          ),
        ),
      ],
    );
  }

  /// Uma tarefa de outro dia não aparece nesta tela: sem o aviso, pareceria perdida.
  Future<bool> _add(BuildContext context, String title) async {
    int? days;
    final added = await attempt(
      context,
      () => study.change(
        (core, now) async => days = await core.addTask(title: title, inDays: 0, now: now),
      ),
    );
    if (added && context.mounted && (days ?? 0) != 0) {
      tell(context, 'Anotada para ${relativeDay(days!, study.clock())}.');
    }
    return added;
  }

  Widget _task(BuildContext context, TaskItem task, {String? detail}) => CheckRow(
    key: ValueKey(task.id),
    title: task.title,
    done: task.done,
    detail: detail,
    onChanged: (done) => attempt(
      context,
      () => study.change((core, now) => core.setTaskDone(id: task.id, done: done, now: now)),
    ),
  );

  Widget _habits(BuildContext context, List<HabitItem> habits) => Panel(
    title: 'Hábitos',
    trailing: _progress(habits.where((habit) => habit.doneToday).length, habits.length),
    onOpen: onHabits,
    children: [
      if (habits.isEmpty)
        const PanelText('Toque para criar o primeiro.')
      else
        HomeHabits(
          habits: habits,
          onChanged: (habit, {required done}) => _mark(context, habit, done: done),
        ),
    ],
  );
}

String? _progress(int done, int total) => total == 0 ? null : '$done de $total';

/// Um resumo que leva à tela dele: título, desenho e uma linha.
class _Glance extends StatelessWidget {
  const _Glance({
    required this.title,
    required this.detail,
    required this.onTap,
    required this.child,
  });

  final String title;
  final String detail;
  final VoidCallback onTap;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TapCard(
      onTap: onTap,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(Space.s4, Space.s3, Space.s4, Space.s1),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: text.titleSmall),
                Text(detail, style: text.bodySmall),
              ],
            ),
          ),
          const Spacer(),
          child,
        ],
      ),
    );
  }
}
