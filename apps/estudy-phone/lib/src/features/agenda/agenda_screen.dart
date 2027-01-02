import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Os próximos trinta dias, com criação por frase.
class AgendaScreen extends StatelessWidget {
  const AgendaScreen({required this.study, super.key});

  final Study study;

  static const _days = 30;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.agenda(days: _days, now: study.now),
    builder: (context, days) => StudyPage(
      title: 'Agenda',
      children: [
        QuickAdd(
          hint: 'Dentista sexta 15h',
          label: 'Novo compromisso',
          onSubmit: (line) => attempt(
            context,
            () => study.change((core, now) => core.addEvent(line: line, now: now)),
          ),
        ),
        if (days.isEmpty)
          const Notice(
            glyph: Glyph.calendar,
            title: 'Trinta dias livres',
            hint: 'Escreva acima o próximo compromisso.',
          ),
        for (final day in days)
          Panel(
            title: _title(day.daysFromToday),
            children: [for (final event in day.events) _event(context, event)],
          ),
      ],
    ),
  );

  String _title(int days) {
    final today = study.clock();
    final date = DateTime(today.year, today.month, today.day + days);
    final name = days < 7 ? relativeDay(days, today) : weekday(date);
    final capital = name[0].toUpperCase() + name.substring(1);
    return '$capital, ${dayAndMonth(date)}';
  }

  Widget _event(BuildContext context, EventItem event) {
    final c = StudyColors.of(context);
    return ItemRow(
      title: event.title,
      detail: switch (event) {
        EventItem(isDeadline: true) => 'prazo',
        EventItem(allDay: true) => 'dia todo',
        _ => '${clockTime(event.startMinute)} às ${clockTime(event.endMinute)}',
      },
      leading: IconBadge(
        event.isDeadline ? Glyph.tasks : Glyph.calendar,
        tone: c.category(event.isDeadline ? 1 : 2),
      ),
      trailing: event.isDeadline
          ? null
          : IconButton(
              tooltip: 'Apagar ${event.title}',
              onPressed: () => deleteWithUndo(
                context,
                study,
                said: '${event.title} foi apagado.',
                delete: (core, now) => core.deleteEvent(id: event.id, now: now),
              ),
              icon: StudyIcon(Glyph.trash, size: 18, color: c.muted),
            ),
    );
  }
}
