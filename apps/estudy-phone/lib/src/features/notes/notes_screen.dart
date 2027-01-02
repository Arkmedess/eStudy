import 'package:material_ui/material_ui.dart';

import '../../bridge/api/library.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import 'note_editor.dart';

/// Anotações do segundo cérebro.
class NotesScreen extends StatelessWidget {
  const NotesScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: study.core.notes,
    builder: (context, notes) => StudyPage(
      title: 'Anotações',
      action: IconButton(
        tooltip: 'Nova anotação',
        onPressed: () => openPage(context, 'Nota', NoteEditor(study: study)),
        icon: const StudyIcon(Glyph.plus),
      ),
      children: [
        if (notes.isEmpty)
          const Notice(
            glyph: Glyph.pencil,
            title: 'Nada anotado ainda',
            hint: 'Toque em + para guardar uma ideia.',
          )
        else
          Panel(children: [for (final note in notes) _row(context, note)]),
      ],
    ),
  );

  Widget _row(BuildContext context, NoteItem note) => ItemRow(
    key: ValueKey(note.id),
    title: note.title,
    detail: [
      if (note.pinned) 'presa',
      ...note.tags.map((tag) => '#$tag'),
      if (note.tags.isEmpty) note.body.split('\n').first,
    ].join(' '),
    onTap: () => openPage(context, 'Nota', NoteEditor(study: study, note: note)),
  );
}
