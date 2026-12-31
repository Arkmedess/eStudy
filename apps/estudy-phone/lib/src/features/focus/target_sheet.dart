import 'package:material_ui/material_ui.dart';

import '../../shared/focus_target.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Resposta da folha: um alvo, ou nenhum para bloco livre.
class TargetChoice {
  const TargetChoice(this.target);

  final FocusTarget? target;
}

/// Tarefas abertas e matérias, para dizer no que o bloco vai.
class TargetSheet extends StatelessWidget {
  const TargetSheet({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () async => (
      await study.core.openTasks(now: study.now),
      (await study.core.studies(now: study.now)).subjects,
    ),
    builder: (context, data) {
      final (tasks, subjects) = data;
      final c = StudyColors.of(context);
      return ListView(
        shrinkWrap: true,
        padding: const EdgeInsets.symmetric(vertical: Space.s3),
        children: [
          ItemRow(
            title: 'Bloco livre',
            onTap: () => Navigator.pop(context, const TargetChoice(null)),
          ),
          for (final subject in subjects)
            ItemRow(
              title: subject.name,
              leading: IconBadge(Glyph.study, tone: c.category(subject.colorIndex), size: 32),
              onTap: () => Navigator.pop(
                context,
                TargetChoice(FocusTarget.subject(subject.id, subject.name)),
              ),
            ),
          for (final task in tasks)
            ItemRow(
              title: task.title,
              leading: IconBadge(Glyph.tasks, tone: c.category(0), size: 32),
              onTap: () =>
                  Navigator.pop(context, TargetChoice(FocusTarget.task(task.id, task.title))),
            ),
        ],
      );
    },
  );
}
