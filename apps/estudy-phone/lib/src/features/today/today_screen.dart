import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/dates.dart';
import '../../shared/focus_target.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'today_habits.dart';
import 'today_hero.dart';

/// O dia: a paisagem com o pet, o próximo compromisso, as tarefas e os hábitos.
class TodayScreen extends StatelessWidget {
  const TodayScreen({
    required this.study,
    required this.onFocus,
    required this.onHabits,
    required this.onAgenda,
    super.key,
  });

  final Study study;

  /// Leva à aba Foco, já com o alvo.
  final ValueChanged<FocusTarget?> onFocus;
  final VoidCallback onHabits;
  final VoidCallback onAgenda;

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
        await study.core.today(now: study.now),
        await study.core.landscape(width: size.width, height: size.height, dark: dark),
      ),
      builder: (context, data) {
        final (day, scene) = data;
        return ListView(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s3, Space.s4, Space.s6),
          children: [
            TodayHero(
              study: study,
              scene: scene,
              size: size,
              coins: day.coins,
              subtitle: _subtitle(day),
            ),
            if (day.events.isNotEmpty) _agenda(context, day.events),
            _tasks(context, day),
            _habits(context, day.habits),
          ],
        );
      },
    );
  }

  String _subtitle(TodayView day) {
    final focus = day.focusMinutes == 0 ? '' : ' · ${duration(day.focusMinutes)} em foco';
    return '${weekday(study.clock())}$focus';
  }

  Widget _agenda(BuildContext context, List<EventItem> events) {
    final clock = study.clock();
    final minute = clock.hour * 60 + clock.minute;
    final ahead = events.where((event) => event.allDay || event.endMinute > minute).toList();
    if (ahead.isEmpty) {
      return Panel(
        title: 'Agenda',
        onOpen: onAgenda,
        children: const [PanelText('Nada mais por hoje.')],
      );
    }
    final c = StudyColors.of(context);
    return Panel(
      title: 'Agenda',
      onOpen: onAgenda,
      children: [
        for (final (index, event) in ahead.indexed)
          ItemRow(
            title: event.title,
            detail: _when(event, minute),
            leading: index == 0
                ? IconBadge(event.isDeadline ? Glyph.tasks : Glyph.calendar, tone: c.category(2))
                : const SizedBox(width: 38),
            // Aula não é alvo de foco: o relógio não teria o que contar nela.
            trailing: index == 0 && event.isDeadline
                ? FilledButton.tonal(
                    onPressed: () => onFocus(FocusTarget.task(event.id, event.title)),
                    child: const Text('Focar'),
                  )
                : null,
          ),
      ],
    );
  }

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
        TodayHabits(
          habits: habits,
          onChanged: (habit, {required done}) => attempt(
            context,
            () => study.change((core, now) => core.markHabit(id: habit.id, done: done, now: now)),
          ),
        ),
    ],
  );
}

String? _progress(int done, int total) => total == 0 ? null : '$done de $total';

String _when(EventItem event, int minute) {
  if (event.allDay) return event.isDeadline ? 'prazo hoje' : 'dia todo';
  final time = '${clockTime(event.startMinute)} às ${clockTime(event.endMinute)}';
  final wait = event.startMinute - minute;
  return switch (wait) {
    <= 0 => '$time · agora',
    <= 180 => '$time · em ${duration(wait)}',
    _ => time,
  };
}
