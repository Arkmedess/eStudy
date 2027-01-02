import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';

/// Tarefas abertas, com criação em uma linha.
class TasksScreen extends StatefulWidget {
  const TasksScreen({required this.study, super.key});

  final Study study;

  @override
  State<TasksScreen> createState() => _TasksScreenState();
}

class _TasksScreenState extends State<TasksScreen> {
  /// Daqui a quantos dias entra a próxima tarefa; nulo é sem dia.
  int? _inDays = 0;

  Study get _study => widget.study;

  Future<bool> _add(String title) => attempt(
    context,
    () => _study.change((core, now) => core.addTask(title: title, inDays: _inDays, now: now)),
  );

  Future<void> _setDone(TaskItem task, {required bool done}) =>
      _study.change((core, now) => core.setTaskDone(id: task.id, done: done, now: now));

  Future<void> _finish(TaskItem task) async {
    final messenger = ScaffoldMessenger.of(context);
    if (!await attempt(context, () => _setDone(task, done: true))) return;
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text('${task.title}: concluída', maxLines: 2, overflow: TextOverflow.ellipsis),
          // Com ação, o Flutter deixaria o aviso na tela até alguém fechar.
          persist: false,
          action: SnackBarAction(
            label: 'Desfazer',
            onPressed: () => _setDone(task, done: false).ignore(),
          ),
        ),
      );
  }

  @override
  Widget build(BuildContext context) => Loaded(
    study: _study,
    load: () => _study.core.openTasks(now: _study.now),
    builder: (context, tasks) => StudyPage(
      title: 'Tarefas',
      children: [
        QuickAdd(
          hint: 'Nova tarefa',
          onSubmit: _add,
          options: Choices<int?>(
            options: const {0: 'Hoje', 1: 'Amanhã', null: 'Sem dia'},
            selected: _inDays,
            onSelected: (days) => setState(() => _inDays = days),
          ),
        ),
        if (tasks.isEmpty)
          const Notice(
            glyph: Glyph.tasks,
            title: 'Tudo em dia',
            hint: 'Escreva acima o que você precisa fazer.',
          ),
        ..._group('Ficou para trás', tasks, (days) => days != null && days < 0),
        ..._group('Hoje', tasks, (days) => days == 0),
        ..._group('Próximos dias', tasks, (days) => days != null && days > 0),
        ..._group('Sem dia', tasks, (days) => days == null),
      ],
    ),
  );

  List<Widget> _group(String title, List<TaskItem> tasks, bool Function(int? days) belongs) {
    final items = tasks.where((task) => belongs(task.daysFromToday)).toList()
      ..sort((a, b) => (a.daysFromToday ?? 0).compareTo(b.daysFromToday ?? 0));
    if (items.isEmpty) return const [];
    return [
      Panel(
        title: title,
        children: [
          for (final task in items)
            CheckRow(
              key: ValueKey(task.id),
              title: task.title,
              done: task.done,
              detail: switch (task.daysFromToday) {
                null || 0 => null,
                final days => relativeDay(days, _study.clock()),
              },
              onChanged: (_) => _finish(task),
            ),
        ],
      ),
    ];
  }
}
