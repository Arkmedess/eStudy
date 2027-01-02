import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/dates.dart';
import '../../shared/focus_target.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// A única coisa que a Início sugere agora.
///
/// Na ordem: o bloco aberto, o compromisso da próxima hora, a tarefa mais atrasada, a de hoje,
/// o que mais houver no dia, um hábito por marcar e, sem nada disso, um bloco de foco.
@immutable
class NextStep {
  const NextStep._(this.title, this.detail, this.glyph, {this.event, this.task, this.habit});

  factory NextStep.of(TodayView day, {required int minute, required bool focusing}) {
    if (focusing) return const NextStep._('Você está em um bloco', 'em andamento', Glyph.timer);
    final ahead = day.events.where((event) => event.allDay || event.endMinute > minute);
    final soon = ahead.where((event) => !event.allDay && event.startMinute - minute <= 60);
    if (soon.firstOrNull case final event?) return NextStep._event(event, minute);
    final late = day.overdue.where((task) => !task.done).firstOrNull;
    if (late != null) return NextStep._(late.title, 'ficou para trás', Glyph.tasks, task: late);
    final open = day.tasks.where((task) => !task.done).firstOrNull;
    if (open != null) return NextStep._(open.title, 'tarefa de hoje', Glyph.tasks, task: open);
    if (ahead.firstOrNull case final event?) return NextStep._event(event, minute);
    final habit = day.habits.where((habit) => !habit.doneToday).firstOrNull;
    if (habit != null) {
      return NextStep._(habit.title, 'hábito de hoje', Glyph.habits, habit: habit);
    }
    return const NextStep._('Dia livre', 'que tal um bloco de foco?', Glyph.garden);
  }

  factory NextStep._event(EventItem event, int minute) => NextStep._(
    event.title,
    eventTime(event, minute),
    event.isDeadline ? Glyph.tasks : Glyph.calendar,
    event: event,
  );

  final String title;
  final String detail;
  final Glyph glyph;
  final EventItem? event;
  final TaskItem? task;
  final HabitItem? habit;
}

/// O próximo passo com um botão só.
class NextStepCard extends StatelessWidget {
  const NextStepCard({
    required this.step,
    required this.onFocus,
    required this.onAgenda,
    required this.onHabit,
    super.key,
  });

  final NextStep step;
  final ValueChanged<FocusTarget?> onFocus;
  final VoidCallback onAgenda;
  final ValueChanged<HabitItem> onHabit;

  (String, VoidCallback) get _action => switch (step) {
    NextStep(:final task?) => ('Focar', () => onFocus(FocusTarget.task(task.id, task.title))),
    NextStep(:final habit?) => ('Marcar', () => onHabit(habit)),
    NextStep(event: final event?) when event.isDeadline => (
      'Focar',
      () => onFocus(FocusTarget.task(event.id, event.title)),
    ),
    NextStep(event: _?) => ('Agenda', onAgenda),
    _ => ('Ir ao foco', () => onFocus(null)),
  };

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final (label, action) = _action;
    final button = FilledButton(onPressed: action, child: Text(label));
    final large = MediaQuery.textScalerOf(context).scale(1) > 1.5;
    return Padding(
      padding: const EdgeInsets.only(bottom: Space.s3),
      child: Material(
        color: c.accentSubtle,
        borderRadius: BorderRadius.circular(c.cardRadius),
        child: Padding(
          padding: const EdgeInsets.all(Space.s4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  if (!large) ...[
                    StudyIcon(step.glyph, color: c.accent),
                    const SizedBox(width: Space.s3),
                  ],
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Semantics(
                          header: true,
                          child: Text(
                            'Próximo passo',
                            style: text.labelSmall!.copyWith(color: c.text),
                          ),
                        ),
                        Text(
                          step.title,
                          style: text.titleMedium,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                        ),
                        Text(step.detail, style: text.bodySmall!.copyWith(color: c.text)),
                      ],
                    ),
                  ),
                  if (!large) ...[const SizedBox(width: Space.s3), button],
                ],
              ),
              if (large) ...[const SizedBox(height: Space.s2), button],
            ],
          ),
        ),
      ),
    );
  }
}

/// Quando é um compromisso de hoje, contado a partir de `minute`.
String eventTime(EventItem event, int minute) {
  if (event.allDay) return event.isDeadline ? 'prazo hoje' : 'dia todo';
  final time = '${clockTime(event.startMinute)} às ${clockTime(event.endMinute)}';
  final wait = event.startMinute - minute;
  return switch (wait) {
    <= 0 => '$time · agora',
    <= 180 => '$time · em ${duration(wait)}',
    _ => time,
  };
}
