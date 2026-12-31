import 'package:material_ui/material_ui.dart';

import '../../bridge/api/library.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Escreve uma anotação; voltar já guarda.
class NoteEditor extends StatefulWidget {
  const NoteEditor({required this.study, this.note, super.key});

  final Study study;
  final NoteItem? note;

  @override
  State<NoteEditor> createState() => _NoteEditorState();
}

class _NoteEditorState extends State<NoteEditor> {
  late final _title = TextEditingController(text: widget.note?.title);
  late final _body = TextEditingController(text: widget.note?.body);
  bool _leaving = false;

  bool get _changed =>
      _title.text != (widget.note?.title ?? '') || _body.text != (widget.note?.body ?? '');

  @override
  void dispose() {
    _title.dispose();
    _body.dispose();
    super.dispose();
  }

  /// Sem título, a primeira linha do texto serve.
  String get _name {
    final title = _title.text.trim();
    if (title.isNotEmpty) return title;
    final line = _body.text.trim().split('\n').first;
    return line.length > 60 ? line.substring(0, 60) : line;
  }

  Future<void> _leave() async {
    if (_leaving) return;
    _leaving = true;
    final empty = _name.isEmpty;
    final saved =
        !_changed ||
        empty ||
        await attempt(
          context,
          () => widget.study.change(
            (core, now) => core.saveNote(
              id: widget.note?.id,
              title: _name,
              body: _body.text,
              tags: widget.note?.tags ?? const [],
              now: now,
            ),
          ),
        );
    _leaving = false;
    if (saved && mounted) Navigator.pop(context);
  }

  Future<void> _delete(NoteItem note) async {
    final sure = await confirm(
      context,
      title: 'Apagar esta anotação?',
      hint: note.title,
      action: 'Apagar',
    );
    if (!sure || !mounted) return;
    final gone = await attempt(
      context,
      () => widget.study.change((core, now) => core.deleteNote(id: note.id, now: now)),
    );
    if (gone && mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    const bare = InputDecoration(
      filled: false,
      border: InputBorder.none,
      enabledBorder: InputBorder.none,
      focusedBorder: InputBorder.none,
      contentPadding: EdgeInsets.symmetric(vertical: Space.s2),
    );
    return PopScope(
      canPop: false,
      onPopInvokedWithResult: (popped, _) {
        if (!popped) _leave().ignore();
      },
      child: Padding(
        padding: const EdgeInsets.all(Space.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                IconButton(
                  tooltip: 'Guardar e voltar',
                  onPressed: _leave,
                  icon: const StudyIcon(Glyph.back),
                ),
                const Spacer(),
                if (widget.note case final note?)
                  IconButton(
                    tooltip: 'Apagar',
                    onPressed: () => _delete(note),
                    icon: StudyIcon(Glyph.trash, size: 20, color: StudyColors.of(context).muted),
                  ),
              ],
            ),
            TextField(
              controller: _title,
              autofocus: widget.note == null,
              textCapitalization: TextCapitalization.sentences,
              textInputAction: TextInputAction.next,
              style: text.headlineMedium,
              decoration: bare.copyWith(hintText: 'Título', hintStyle: text.headlineMedium),
            ),
            Expanded(
              child: TextField(
                controller: _body,
                textCapitalization: TextCapitalization.sentences,
                maxLines: null,
                expands: true,
                textAlignVertical: TextAlignVertical.top,
                style: text.bodyLarge,
                decoration: bare.copyWith(hintText: 'Escreva aqui'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
