import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// O dia: compromissos, tarefas e hábitos com um toque.
class TodayScreen extends StatelessWidget {
  const TodayScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.today(now: study.now),
    builder: (context, day) {
      final date = study.clock();
      final focus = day.focusMinutes == 0 ? '' : ' · ${day.focusMinutes} min em foco';
      return StudyPage(
        title: dayAndMonth(date),
        subtitle: '${weekday(date)}$focus',
        children: [
          if (day.events.isNotEmpty)
            Panel(title: 'Agenda', children: [for (final event in day.events) _EventRow(event)]),
          if (day.overdue.isNotEmpty)
            Panel(
              title: 'Ficou para trás',
              children: [
                for (final task in day.overdue)
                  _task(
                    context,
                    task,
                    detail: switch (task.daysFromToday) {
                      final days? => relativeDay(days, date),
                      null => null,
                    },
                  ),
              ],
            ),
          Panel(
            title: 'Tarefas',
            trailing: _progress(day.tasks.where((t) => t.done).length, day.tasks.length),
            children: [
              if (day.tasks.isEmpty) const PanelText('Nada marcado para hoje.'),
              for (final task in day.tasks) _task(context, task),
            ],
          ),
          Panel(
            title: 'Hábitos',
            trailing: _progress(day.habits.where((h) => h.doneToday).length, day.habits.length),
            children: [
              if (day.habits.isEmpty) const PanelText('Crie o primeiro na aba Hábitos.'),
              for (final habit in day.habits)
                CheckRow(
                  key: ValueKey(habit.id),
                  title: habit.title,
                  done: habit.doneToday,
                  strike: false,
                  tone: StudyColors.of(context).category(habit.colorIndex),
                  onChanged: (done) => attempt(
                    context,
                    () => study.change(
                      (core, now) => core.markHabit(id: habit.id, done: done, now: now),
                    ),
                  ),
                ),
            ],
          ),
        ],
      );
    },
  );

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
}

String? _progress(int done, int total) => total == 0 ? null : '$done de $total';

class _EventRow extends StatelessWidget {
  const _EventRow(this.event);

  final EventItem event;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final time = event.allDay
        ? 'dia todo'
        : '${clockTime(event.startMinute)} às ${clockTime(event.endMinute)}';
    return MergeSemantics(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: 6),
        child: Row(
          children: [
            Expanded(child: Text(event.title, style: text.bodyLarge)),
            const SizedBox(width: Space.s2),
            Text(time, style: text.bodySmall),
          ],
        ),
      ),
    );
  }
}
